//! Differential animation data, decoded from extracted files.
use crate::assets::{AssetError, Result};
/// Width used by frames.
pub const WIDTH: usize = 40;
/// Height used by frames.
pub const HEIGHT: usize = 28;
/// Stride used by frames.
pub const STRIDE: usize = 64;
/// Frame words used by frames.
pub const FRAME_WORDS: usize = HEIGHT * STRIDE;
/// The change used by the frames module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    /// The changes stored for this change.
    pub changes: Vec<(u16, u16)>,
}
/// The stream used by the frames module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream {
    /// The frames to process.
    pub frames: Vec<Delta>,
}
impl Stream {
    /// Decode the stream.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the stream on success, or the error that prevented it from being created.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut p = 0;
        let mut frames = Vec::new();
        loop {
            let hdr = bytes
                .get(p..p + 2)
                .ok_or_else(|| AssetError::invalid("truncated frame header"))?;
            let size = u16::from_be_bytes([hdr[0], hdr[1]]);
            p += 2;
            if size == 0xffff {
                if p != bytes.len() {
                    return Err(AssetError::invalid("trailing frame stream data"));
                }
                return Ok(Self { frames });
            }
            if size == 0 || size > 0xfffc {
                return Err(AssetError::invalid("invalid frame size"));
            }
            let end = p + usize::from(size);
            let data = bytes
                .get(p..end)
                .ok_or_else(|| AssetError::invalid("truncated frame body"))?;
            p = end;
            frames.push(Delta::decode(data)?);
        }
    }
}
impl Delta {
    /// Decode the change.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the change on success, or the error that prevented it from being created.
    fn decode(data: &[u8]) -> Result<Self> {
        let mut p = 0usize;
        let mut cell = 0usize;
        let mut changes = Vec::new();
        let take_word = |p: &mut usize| -> Result<u16> {
            let w = data
                .get(*p..*p + 2)
                .ok_or_else(|| AssetError::invalid("truncated frame word"))?;
            *p += 2;
            Ok(u16::from_be_bytes([w[0], w[1]]))
        };
        while p < data.len() {
            let code = data[p];
            p += 1;
            if code == 0x80 {
                let skip = *data
                    .get(p)
                    .ok_or_else(|| AssetError::invalid("truncated frame skip"))?;
                p += 1;
                cell += usize::from(skip);
                if cell > WIDTH * HEIGHT {
                    return Err(AssetError::invalid("frame skip outside plane"));
                }
                continue;
            }
            let count = usize::from(code & 127);
            if count == 0 || cell + count > WIDTH * HEIGHT {
                return Err(AssetError::invalid("frame run outside plane"));
            }
            let repeat = if code < 128 {
                Some(take_word(&mut p)?)
            } else {
                None
            };
            for _ in 0..count {
                let value = match repeat {
                    Some(v) => v,
                    None => take_word(&mut p)?,
                };
                changes.push(((cell / WIDTH * STRIDE + cell % WIDTH) as u16, value));
                cell += 1;
            }
        }
        Ok(Self { changes })
    }
    /// Apply the apply operation to the change.
    ///
    /// - `frame` The frame to render, decode, or advance.
    pub(crate) fn apply(&self, frame: &mut [u16; FRAME_WORDS]) {
        for &(i, v) in &self.changes {
            frame[usize::from(i)] = v;
        }
    }
}

/// A resource-load operation can replace the initial cells of each logical
/// frame before its next differential update. Extracted independently of
/// the graphics bank, this is a bounded map patch, not machine memory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameSeed {
    /// The planes stored for this frame seed.
    planes: [Vec<u16>; 2],
}
impl FrameSeed {
    /// Decode the frame seed.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the frame seed on success, or the error that prevented it from being created.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut rest = bytes;
        let mut planes = [Vec::new(), Vec::new()];
        for plane in &mut planes {
            let count = rest
                .get(..2)
                .ok_or_else(|| AssetError::invalid("missing frame seed count"))?;
            let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
            if count > FRAME_WORDS {
                return Err(AssetError::invalid("frame seed exceeds plane"));
            }
            rest = &rest[2..];
            let words = rest
                .get(..count * 2)
                .ok_or_else(|| AssetError::invalid("truncated frame seed"))?;
            *plane = words
                .chunks_exact(2)
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect();
            rest = &rest[count * 2..];
        }
        if !rest.is_empty() {
            return Err(AssetError::invalid("trailing frame seed data"));
        }
        Ok(Self { planes })
    }

    /// Apply the apply operation to the frame seed.
    ///
    /// - `scratch` The scratch to update.
    pub(crate) fn apply(&self, scratch: &mut [[u16; FRAME_WORDS]; 2]) {
        for (dst, src) in scratch.iter_mut().zip(&self.planes) {
            dst[..src.len()].copy_from_slice(src);
        }
    }
}
