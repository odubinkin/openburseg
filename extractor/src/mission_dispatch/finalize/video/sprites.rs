//! 0x001088 projection of the original descriptor list into sprite RAM.
//! CPU arithmetic and RAM writes, not hardware sprite rendering.
use super::*;

/// Apply the low half operation to the sprites.
///
/// - `reg` The register to update.
/// - `value` The value supplied for conversion or assignment.
fn lo(reg: &mut u32, value: u16) {
    *reg = (*reg & 0xffff0000) | u32::from(value);
}
/// Apply the low byte operation to the sprites.
///
/// - `reg` The register to update.
/// - `value` The value supplied for conversion or assignment.
fn low_byte(reg: &mut u32, value: u8) {
    *reg = (*reg & 0xffffff00) | u32::from(value);
}
/// Read the byte.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the byte operation.
/// - `p` A 32-bit value supplied to the byte operation.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn read_byte(rom: &Cartridge, r: &GenesisRam, p: u32) -> Result<u8, Error> {
    Ok(mapped(rom, r, p, 1)?[0])
}
/// Obtain the put for the sprites.
///
/// - `r` The r to update.
/// - `p` A 32-bit value supplied to the put operation.
/// - `v` A byte supplied to the put operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn put(r: &mut GenesisRam, p: u32, v: u8) -> Result<(), Error> {
    r.write(bus(p), &[v])?;
    Ok(())
}
/// Add the byte.
///
/// - `r` The r to update.
/// - `a` The first operand.
/// - `n` The number of items to process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn add_byte(r: &mut GenesisRam, a: u32, n: u8) -> Result<(), Error> {
    put(r, a, byte(r, a)?.wrapping_add(n))
}
/// Obtain the visible for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `p` A 32-bit value supplied to the visible operation.
///
/// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
fn visible(rom: &Cartridge, r: &mut GenesisRam, p: u32) -> Result<bool, Error> {
    let f = read_byte(rom, r, p.wrapping_add(7))?;
    if f & 128 != 0 {
        return Ok(false);
    }
    if f & 32 == 0 {
        return Ok(true);
    }
    let delay = read_byte(rom, r, p.wrapping_add(4))?;
    if delay != 0 {
        put(r, p.wrapping_add(4), delay - 1)?;
        return Ok(f & 16 == 0);
    }
    put(r, p.wrapping_add(4), read_byte(rom, r, p.wrapping_add(5))?)?;
    if f & 8 != 0 {
        put(r, p.wrapping_add(7), f ^ 16)?;
    }
    Ok(f & 16 != 0)
}

/// Projection can change D0, D1 and A0. The caller retains D2 through D7
/// and A2 through A5.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProjectionRegisters {
    /// The d0 stored for this projection registers.
    pub d0: u32,
    /// The d1 stored for this projection registers.
    pub d1: u32,
    /// The a0 stored for this projection registers.
    pub a0: u32,
}

/// Stages of the phase sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The node stage of the sequence.
    Node(u32),
    /// The pieces stage of the sequence.
    Pieces {
        /// The node stored for this pieces.
        node: u32,
        /// The at stored for this pieces.
        at: u32,
        /// The left stored for this pieces.
        left: u32,
        /// The horizontal coordinate.
        x: u16,
        /// The vertical coordinate.
        y: u16,
    },
}

/// The pending projection used by the sprites module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingProjection {
    /// The phase stored for this pending projection.
    phase: Phase,
    /// The emitted stored for this pending projection.
    emitted: usize,
    /// The registers stored for this pending projection.
    regs: ProjectionRegisters,
}

/// The projection exit used by the sprites module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionExit {
    /// The emitted stored for this projection exit.
    pub emitted: usize,
    /// The registers stored for this projection exit.
    pub registers: ProjectionRegisters,
}

/// The possible projection progress values used by sprites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionProgress {
    /// The operation is waiting to complete.
    Pending(PendingProjection),
    /// The returned alternative for projection progress.
    Returned(ProjectionExit),
}

/// Obtain the projection guard for the sprites.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn projection_guard(rom: &Cartridge) -> Result<(), Error> {
    guard(
        rom,
        0x1088,
        0x12f6,
        "80e31c75a63ec3c81bf1de1e049f7f27bbd30364dcb6859d512a44eca076ba2a",
    )
}

/// Initialize the sprites.
///
/// - `r` The r to update.
/// - `regs` The registers used by this operation.
///
/// Returns the resulting `PendingProjection`, or an error if the operation cannot complete.
fn initialize(r: &mut GenesisRam, regs: ProjectionRegisters) -> Result<PendingProjection, Error> {
    r.write(0xfff3ae, &[255])?;
    r.fill(0xfff700, 8, 0)?;
    r.fill(0xfff710, 8, 0)?;
    r.fill(0xffe428, 8, 0)?;
    Ok(PendingProjection {
        phase: Phase::Node(short(regs.a0 as u16)),
        emitted: 0,
        regs,
    })
}

/// Obtain the row gate for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `p` A 32-bit value supplied to the row gate operation.
/// - `at` The at used by this operation.
/// - `y` The vertical coordinate.
/// - `regs` The registers to update.
///
/// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
fn row_gate(
    rom: &Cartridge,
    r: &mut GenesisRam,
    p: u32,
    at: u32,
    y: u16,
    regs: &mut ProjectionRegisters,
) -> Result<bool, Error> {
    let row = y.wrapping_sub(128) as i16;
    lo(&mut regs.d1, row as u16);
    if row < -31 {
        return Ok(true);
    }
    let row = row >> 5;
    lo(&mut regs.d1, row as u16);
    if row >= 7 {
        return Ok(true);
    }
    let a = 0xfff701u32.wrapping_add_signed(i32::from(row));
    add_byte(r, a, 1)?;
    // 11E0 rereads width after the counter store.
    let w = mapped_word(rom, r, at)? >> 3;
    lo(&mut regs.d0, w);
    add_byte(r, a + 16, w as u8)?;
    if read_byte(rom, r, p.wrapping_add(7))? & 2 == 0 {
        return Ok(true);
    }
    let marker = byte(r, a + 8)? as i8;
    if marker == 0 {
        return Ok(true);
    }
    let n = byte(r, a)? as i8;
    low_byte(&mut regs.d0, n as u8);
    let nl = byte(r, a + 32)? as i8;
    if n <= nl {
        return Ok(marker < 0);
    }
    let w = byte(r, a + 16)? as i8;
    low_byte(&mut regs.d0, w as u8);
    let wl = byte(r, a + 24)? as i8;
    if w <= wl {
        return Ok(marker < 0);
    }
    if marker > 0 {
        return Ok(true);
    }
    let twice_n = nl.wrapping_mul(2);
    low_byte(&mut regs.d0, twice_n as u8);
    if twice_n >= n {
        return Ok(false);
    }
    let twice_w = wl.wrapping_mul(2);
    low_byte(&mut regs.d0, twice_w as u8);
    Ok(twice_w < w)
}

/// Obtain the finish for the sprites.
///
/// - `r` The r to update.
/// - `s` A `PendingProjection` value supplied to the finish operation.
///
/// Returns the resulting `ProjectionProgress`, or an error if the operation cannot complete.
fn finish(r: &mut GenesisRam, mut s: PendingProjection) -> Result<ProjectionProgress, Error> {
    if s.emitted != 0 {
        let offset = (s.emitted as u32 - 1) * 8;
        s.regs.a0 = offset;
        let a = 0xffe428 + offset + 2;
        r.write_word(a, word(r, a)? & 0xff00)?;
    }
    let marker = if byte(r, 0xffe007)? & 1 == 0 { 31 } else { 225 };
    low_byte(&mut s.regs.d1, marker);
    // Process the eight rows in descending order.
    for i in (0..8u32).rev() {
        r.write(0xfff708 + i, &[0])?;
        let w = byte(r, 0xfff710 + i)? as i8;
        let n = byte(r, 0xfff700 + i)? as i8;
        if w > 32 || n > 16 {
            r.write(0xfff718 + i, &[(w as u8).wrapping_sub(32)])?;
            r.write(0xfff720 + i, &[(n as u8).wrapping_sub(16)])?;
            r.write(0xfff708 + i, &[marker])?;
        }
    }
    Ok(ProjectionProgress::Returned(ProjectionExit {
        emitted: s.emitted,
        registers: s.regs,
    }))
}

/// Obtain the next node for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the next node operation.
/// - `s` The s to update.
/// - `node` The node used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn next_node(
    rom: &Cartridge,
    r: &GenesisRam,
    s: &mut PendingProjection,
    node: u32,
) -> Result<(), Error> {
    // 128C loads the link AFTER all projection stores.
    s.phase = Phase::Node(short(mapped_word(rom, r, node.wrapping_add(14))?));
    Ok(())
}

/// Advance the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `s` A `PendingProjection` value supplied to the advance operation.
///
/// Returns the resulting `ProjectionProgress`, or an error if the operation cannot complete.
fn advance(
    rom: &Cartridge,
    r: &mut GenesisRam,
    mut s: PendingProjection,
) -> Result<ProjectionProgress, Error> {
    match s.phase {
        Phase::Node(p) => {
            lo(&mut s.regs.d0, p as u16);
            if p == 0 {
                return finish(r, s);
            }
            if !visible(rom, r, p)? {
                next_node(rom, r, &mut s, p)?;
                return Ok(ProjectionProgress::Pending(s));
            }
            let payload = pools::source_long(rom, r, p)?;
            let mut x = mapped_word(rom, r, payload)?;
            s.regs.a0 = payload.wrapping_add(2);
            let mut y = mapped_word(rom, r, s.regs.a0)?;
            if read_byte(rom, r, p.wrapping_add(7))? & 64 == 0 {
                // This payload stores the vertical coordinate first.
                std::mem::swap(&mut x, &mut y);
                x = (x >> 3).wrapping_sub(word(r, 0xffe3be)?);
                y = (y >> 3).wrapping_sub(word(r, 0xffe3c0)?);
                if read_byte(rom, r, p.wrapping_add(7))? & 4 != 0 {
                    let i = read_byte(rom, r, payload.wrapping_add(104))? & 7;
                    s.regs.d0 = u32::from(i) * 4;
                    let a = 0x1164 + s.regs.d0;
                    x = x.wrapping_add(mapped_word(rom, r, a)?);
                    s.regs.a0 = a + 2;
                    y = y.wrapping_add(mapped_word(rom, r, a + 2)?);
                }
            }
            let desc = pools::source_long(rom, r, p.wrapping_add(8))?;
            let left = u32::from(mapped_word(rom, r, desc)?) + 1;
            s.phase = Phase::Pieces {
                node: p,
                at: desc.wrapping_add(2),
                left,
                x: x.wrapping_add(128),
                y: y.wrapping_add(128),
            };
        }
        Phase::Pieces {
            node,
            at,
            left,
            x,
            y,
        } => {
            let d3 = y.wrapping_add(mapped_word(rom, r, at.wrapping_add(4))?);
            let dh = mapped_word(rom, r, at.wrapping_add(2))?;
            lo(&mut s.regs.d1, dh);
            let d2 = x.wrapping_add(mapped_word(rom, r, at.wrapping_add(10))?);
            let dw = mapped_word(rom, r, at)?;
            lo(&mut s.regs.d0, dw);
            let mut show = d2 as i16 <= 0x1bf && d3 as i16 <= 0x15f;
            if show {
                lo(&mut s.regs.d0, dw.wrapping_add(d2));
                show = (s.regs.d0 as u16 as i16) >= 128;
            }
            if show {
                lo(&mut s.regs.d1, dh.wrapping_add(d3));
                show = (s.regs.d1 as u16 as i16) >= 128;
            }
            if show && row_gate(rom, r, node, at, d3, &mut s.regs)? {
                let out = 0xffe428 + s.emitted as u32 * 8;
                r.write_word(out, d3)?;
                // 123E/1244: the descriptor may alias the just-written Y.
                let link = mapped_word(rom, r, at.wrapping_add(6))?;
                r.write_word(out + 2, link)?;
                r.write_word(
                    out + 2,
                    word(r, out + 2)?.wrapping_add(s.emitted as u16 + 1),
                )?;
                let attr = mapped_word(rom, r, at.wrapping_add(8))?;
                let flags = mapped_word(rom, r, node.wrapping_add(6))? & 0xf800;
                lo(&mut s.regs.d1, flags);
                r.write_word(out + 4, (attr & 0x9fff) ^ flags)?;
                // 125E rereads the live attribute after the write.
                let palette = mapped_word(rom, r, at.wrapping_add(8))? & 0x6000;
                lo(&mut s.regs.d0, palette);
                if palette != 0 {
                    r.write_word(out + 4, word(r, out + 4)? & 0x9fff)?;
                    lo(&mut s.regs.d0, mapped_word(rom, r, at.wrapping_add(8))?);
                }
                r.write_word(out + 4, word(r, out + 4)? | s.regs.d0 as u16)?;
                r.write_word(out + 6, d2)?;
                s.emitted += 1;
                if s.emitted == 80 {
                    return finish(r, s);
                }
            }
            if left == 1 {
                next_node(rom, r, &mut s, node)?;
            } else {
                s.phase = Phase::Pieces {
                    node,
                    at: at.wrapping_add(12),
                    left: left - 1,
                    x,
                    y,
                };
            }
        }
    }
    Ok(ProjectionProgress::Pending(s))
}

/// Obtain the original project sprites for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `head` The head used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub fn original_project_sprites(
    rom: &Cartridge,
    r: &mut GenesisRam,
    head: u16,
) -> Result<usize, Error> {
    project(rom, r, head, crate::queue_pool::QueueGeometry::Mission)
}

/// Obtain the project for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `head` The head used by this operation.
/// - `pool` The pool used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn project(
    rom: &Cartridge,
    r: &mut GenesisRam,
    head: u16,
    pool: crate::queue_pool::QueueGeometry,
) -> Result<usize, Error> {
    projection_guard(rom)?;
    let mut t = r.clone();
    let mut s = initialize(
        &mut t,
        ProjectionRegisters {
            a0: u32::from(head),
            ..Default::default()
        },
    )?;
    let mut visited = std::collections::HashSet::new();
    loop {
        if let Phase::Node(p) = s.phase {
            if p != 0 && (pool.address(p as u16).is_none() || !visited.insert(p)) {
                return Err(Error::Invalid(
                    "invalid or cyclic original sprite queue node",
                ));
            }
        }
        if let Phase::Pieces { left, .. } = s.phase {
            if left > 1024 {
                return Err(Error::Invalid("unbounded original sprite descriptor"));
            }
        }
        match advance(rom, &mut t, s)? {
            ProjectionProgress::Pending(p) => s = p,
            ProjectionProgress::Returned(exit) => {
                *r = t;
                return Ok(exit.emitted);
            }
        }
    }
}
