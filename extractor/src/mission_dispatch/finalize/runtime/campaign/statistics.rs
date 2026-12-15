//! Logical 0271DE statistics display: source counters, resources, maps,
//! scroll and acknowledgement waits. Physical VDP/DMA stays out of scope.
use super::*;

/// Obtain the original rank bytes for the statistics.
///
/// - `rom` The cartridge image from which to read.
/// - `score` The score used by this operation.
/// - `won` Whether won applies to this operation.
/// - `stage` The campaign mission number.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn original_rank_bytes(rom: &Cartridge, score: u16, won: bool, stage: u16) -> Result<&[u8], Error> {
    guard(
        rom,
        0x26e36,
        0x26f06,
        "2b5b81b255358a5570de94aa0f15476ebacfaf9b7eb51628fd4c12c7c049645e",
    )?;
    let p = if won && stage == 9 {
        0xa6962
    } else {
        let mut chosen = None;
        for i in 0..8 {
            if score < rom.word(0xa68ca + i * 2)? {
                chosen = Some(0xa68da + i * 17);
                break;
            }
        }
        chosen.ok_or(Error::Invalid("score exceeds source rank table"))?
    };
    Ok(rom.slice(p, 17)?)
}

/// Obtain the original rank for the statistics.
///
/// - `rom` The cartridge image from which to read.
/// - `score` The score used by this operation.
/// - `won` Whether won applies to this operation.
/// - `stage` The campaign mission number.
///
/// Returns the resulting text, or an error if the operation cannot complete.
pub fn original_rank(rom: &Cartridge, score: u16, won: bool, stage: u16) -> Result<String, Error> {
    let s = std::str::from_utf8(original_rank_bytes(rom, score, won, stage)?)
        .map_err(|_| Error::Invalid("invalid ROM rank text"))?;
    Ok(s.trim().to_owned())
}

/// 026F06 indexes the same stock password table used by the pause menu.
///
/// - `rom` The cartridge image from which to read.
/// - `house` The house selected for this operation.
/// - `stage` The campaign mission number.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_next_password(rom: &Cartridge, house: u16, stage: u16) -> Result<[u8; 10], Error> {
    guard(
        rom,
        0x26f06,
        0x26f94,
        "5f095773ff4dcc088ec6b14c31399a0526b1961632f4d1a16e4ee8a994566019",
    )?;
    if house >= 3 || !(1..=8).contains(&stage) {
        return Err(Error::Invalid("no next stock mission password"));
    }
    let p = 0x8811c + usize::from(stage - 1) * 24 + usize::from(house) * 8;
    if rom.word(p + 4)? != house || rom.word(p + 6)? != stage + 1 {
        return Err(Error::Invalid("ROM password table identity mismatch"));
    }
    let address = rom.long(p)? as usize;
    let mut code = [0; 10];
    code.copy_from_slice(rom.slice(address, 10)?);
    if rom.byte(address + 10)? != 0 || !code.iter().all(u8::is_ascii_uppercase) {
        return Err(Error::Invalid("invalid stock password string"));
    }
    Ok(code)
}
