//! Decode music and sound-effect sequences from the local asset pack.
use super::{invalid, Instrument};
use crate::assets::Result;

/// A score token retains the source's six-bit timing digit or control operands.
/// Timing accumulation, channel allocation and synthesis are separate from decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// Begin a pitched note selected by its source key index.
    Note(u8),
    /// Accumulate one timing digit for the next note, rest, or control event.
    Timing {
        /// High bits selecting the timing digit's group.
        group: u8,
        /// Low six bits of the encoded timing digit.
        digit: u8,
    },
    /// Terminate the track.
    End,
    /// Select the instrument table entry for subsequent notes.
    Instrument(u8),
    /// Select the pitch envelope index for subsequent notes.
    PitchEnvelope(u8),
    /// Advance through a silent event.
    Rest,
    /// Begin a loop with the encoded repeat count.
    LoopStart(u8),
    /// Complete one iteration of the innermost loop.
    LoopEnd,
    /// Execute a control operation that is neither a note nor a timing digit.
    Control {
        /// The operation code to interpret.
        opcode: u8,
        /// Operands copied from the stream with unused bytes zero-filled.
        args: [u8; 4],
        /// Number of meaningful operands in the operand buffer.
        len: u8,
    },
}

/// An encoded score track and its validated token sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// Encoded track bytes retained from the input stream.
    bytes: std::sync::Arc<[u8]>,
    /// Decoded tokens in playback order.
    tokens: std::sync::Arc<[Token]>,
}
impl Track {
    /// Decode the score stream and validate control operands, loop nesting, and the terminator.
    ///
    /// - `bytes` Complete byte stream for one track from the audio bank.
    ///
    /// Returns a track retaining its bytes and tokens, or an error for invalid score data.
    pub fn decode(bytes: Vec<u8>) -> Result<Self> {
        if bytes.is_empty() || bytes.len() > 65535 {
            return Err(invalid("track length"));
        }
        // Operand lengths of controls observed in the 143 stock tracks.
        // In particular, 6F/71 (branch commands) do not occur; reject all
        // unverified controls rather than silently accepting a new format.
        let mut pos = 0;
        let mut tokens = Vec::new();
        let mut loops = 0;
        while pos < bytes.len() {
            let op = bytes[pos];
            pos += 1;
            let token = match op {
                0..=0x5f => Token::Note(op),
                0x80..=0xff => Token::Timing {
                    group: op >> 6,
                    digit: op & 63,
                },
                0x60..=0x72 => {
                    let len = match op {
                        0x60 | 0x63 | 0x65 | 0x6d => 0,
                        0x61 | 0x62 | 0x64 | 0x66 | 0x68 | 0x6a | 0x6e => 1,
                        0x6c | 0x72 => 2,
                        _ => return Err(invalid("unverified score control")),
                    };
                    let operands = bytes
                        .get(pos..pos + len)
                        .ok_or_else(|| invalid("truncated score control"))?;
                    pos += len;
                    match op {
                        0x60 => {
                            if pos != bytes.len() || loops != 0 {
                                return Err(invalid("score end or unclosed loop"));
                            }
                            Token::End
                        }
                        0x61 => Token::Instrument(operands[0]),
                        0x62 => Token::PitchEnvelope(operands[0]),
                        0x63 => Token::Rest,
                        0x64 => {
                            loops += 1;
                            if loops > 3 || operands[0] == 0 {
                                return Err(invalid("score loop start"));
                            }
                            Token::LoopStart(operands[0])
                        }
                        0x65 => {
                            if loops == 0 {
                                return Err(invalid("score loop end"));
                            }
                            loops -= 1;
                            Token::LoopEnd
                        }
                        _ => {
                            let mut args = [0; 4];
                            args[..len].copy_from_slice(operands);
                            if op == 0x72 && !matches!(args[0], 4 | 5) {
                                return Err(invalid("score extended control"));
                            }
                            Token::Control {
                                opcode: op,
                                args,
                                len: len as u8,
                            }
                        }
                    }
                }
                _ => return Err(invalid("unknown score opcode")),
            };
            tokens.push(token);
        }
        if tokens.last() != Some(&Token::End) {
            return Err(invalid("missing score terminator"));
        }
        Ok(Self {
            bytes: bytes.into(),
            tokens: tokens.into(),
        })
    }
    /// Obtain the bytes for the track.
    ///
    /// Returns the bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Obtain the tokens for the track.
    ///
    /// Returns the tokens.
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// Obtain the validate for the track.
    ///
    /// - `instruments` The instruments used by this operation.
    /// - `envelopes` The envelopes used by this operation.
    /// - `samples` Audio samples in playback order.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn validate(
        &self,
        instruments: &[Instrument],
        envelopes: usize,
        samples: &[Option<super::PcmSample>],
    ) -> Result<()> {
        let mut instrument = None;
        for token in self.tokens.iter() {
            match *token {
                Token::Instrument(id) => {
                    let entry = instruments
                        .get(usize::from(id))
                        .ok_or_else(|| invalid("score instrument ID"))?;
                    if *entry == Instrument::Unused {
                        return Err(invalid("score unused instrument"));
                    }
                    instrument = Some(entry);
                }
                Token::PitchEnvelope(id) if usize::from(id) >= envelopes => {
                    return Err(invalid("score envelope ID"))
                }
                Token::Note(note) if matches!(instrument, Some(Instrument::Pcm { .. })) => {
                    let id = super::pcm_slot_for_note(note).ok_or_else(|| invalid("PCM note"))?;
                    if samples
                        .get(usize::from(id))
                        .and_then(Option::as_ref)
                        .is_none()
                    {
                        return Err(invalid("score PCM sample ID"));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_parser_validates_control_lengths_and_ends() {
        // provenance: Authored command sequence exercises operand lengths and termination.
        let source = vec![0x64, 2, 0x81, 0xc3, 0x61, 7, 48, 0x65, 0x72, 5, 0x60, 0x60];
        let track = Track::decode(source.clone()).unwrap();
        assert_eq!(track.bytes(), source);
        assert_eq!(
            track.tokens(),
            &[
                Token::LoopStart(2),
                Token::Timing { group: 2, digit: 1 },
                Token::Timing { group: 3, digit: 3 },
                Token::Instrument(7),
                Token::Note(48),
                Token::LoopEnd,
                Token::Control {
                    opcode: 0x72,
                    args: [5, 0x60, 0, 0],
                    len: 2
                },
                Token::End
            ]
        );
        for bad in [
            vec![],
            vec![0x61],
            vec![0x73, 0x60],
            vec![0x60, 0x60],
            vec![0x64, 2, 0x60],
            vec![0x65, 0x60],
            vec![0x6f, 0, 0, 0x60],
            vec![0x72, 6, 0, 0x60],
            vec![0x67, 0, 0x60],
            vec![0x72, 3, 0, 0x60],
        ] {
            assert!(Track::decode(bad).is_err());
        }
    }
}
