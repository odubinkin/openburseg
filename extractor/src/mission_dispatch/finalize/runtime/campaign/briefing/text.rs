//! Native 01FBB6 sentence wrapping and 01F9D6 text progression.
//! The host observes the logical current sentence; no glyph rendering.
use super::*;

/// The wrapped text used by the text module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedText {
    /// The byte sequence to read, copy, or interpret.
    pub bytes: Vec<u8>,
    /// The phrases stored for this wrapped text.
    pub phrases: Vec<Vec<u8>>,
}

/// Check the delimiter condition for the text.
///
/// - `b` The second operand.
///
/// Returns whether the delimiter test or action succeeded.
fn delimiter(b: u8) -> bool {
    matches!(b, b'.' | b'!' | b'?' | b'\r' | 0)
}

/// 01FBB6 writes a CR at a word wrap, without counting it as a
/// sentence; punctuation/explicit CR terminates a counted phrase.
/// The stock resource domain ends at punctuation then a NUL.
///
/// - `rom` The cartridge image from which to read.
/// - `source` The source record or origin of the operation.
/// - `width` The width of the requested area.
///
/// Returns the resulting `WrappedText`, or an error if the operation cannot complete.
pub fn original_wrap_text(rom: &Cartridge, source: u32, width: u16) -> Result<WrappedText, Error> {
    guard(
        rom,
        0x1fbb6,
        0x1fc46,
        "d2b54a1a27055e01f85d2d0f9ec74607b56228336d202e52f2d38156e994c263",
    )?;
    if width == 0 || width > 80 {
        return Err(Error::Invalid("invalid text wrap width"));
    }
    let source = source as usize;
    let mut input = Vec::new();
    for i in 0..4096 {
        let b = rom.byte(source + i)?;
        if b == 0 {
            break;
        }
        if !(b.is_ascii_graphic() || matches!(b, b' ' | b'\r' | b'\n')) {
            return Err(Error::Invalid("invalid stock briefing text byte"));
        }
        input.push(b);
    }
    if input.is_empty() || input.len() >= 4096 || !delimiter(*input.last().unwrap()) {
        return Err(Error::Invalid(
            "unterminated source text or unsupported final delimiter",
        ));
    }
    let mut output = Vec::new();
    let mut phrases = Vec::new();
    let mut i = 0;
    let mut phrase_start = 0;
    while i < input.len() {
        let chunk_start = i;
        let chunk_out = output.len();
        let mut count = 0u16;
        while i < input.len() && !delimiter(input[i]) && count < width {
            output.push(input[i]);
            i += 1;
            count += 1;
            if i < input.len() && matches!(input[i], b'\n' | b'\r') {
                count = 0;
            }
        }
        if count >= width {
            // Source 01FC06 backtracks both pointers to the space.
            while input.get(i) != Some(&b' ') {
                if i == chunk_start || output.len() == chunk_out {
                    return Err(Error::Invalid("briefing wrap has no preceding space"));
                }
                i -= 1;
                output.pop();
            }
            i += 1;
            output.push(b'\r');
        }
        if i < input.len() && delimiter(input[i]) {
            output.push(input[i]);
            i += 1;
            phrases.push(output[phrase_start..].to_vec());
            output.push(0);
            phrase_start = output.len();
        }
    }
    if phrase_start != output.len() || phrases.is_empty() || output.len() >= 4096 {
        return Err(Error::Invalid("source briefing phrase boundary mismatch"));
    }
    Ok(WrappedText {
        bytes: output,
        phrases,
    })
}
