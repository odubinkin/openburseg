//! Asset-driven tutorial film; scripts use resource IDs and local instruction
//! indices. The runtime does not interpret machine code or hardware memory.
use crate::assets::{read, text, AssetError, AssetSource, Result};
use crate::battlefield::sprites::{SpriteFrame, SpritePiece};
use std::collections::BTreeMap;
mod frames;
pub use frames::{Delta, FrameSeed, Stream, FRAME_WORDS};
mod player;
pub use player::{Cursor, Overlay, Player, SoundEvent, Wait};

/// Border and glyph tiles in the local caption bank.
pub(crate) const CAPTION_TILES: usize = 6 + 32 * 2;

/// Scene IDs used by tutorial.
pub const SCENE_IDS: [u8; 6] = [0, 1, 3, 5, 6, 7];
/// Set IDs used by tutorial.
pub const SET_IDS: [u8; 9] = [0, 1, 3, 4, 6, 7, 9, 10, 11];
/// Index header used by tutorial.
pub const INDEX_HEADER: &str = "DUNE2-TUTORIAL 1";
/// Scene header used by tutorial.
pub const SCENE_HEADER: &str = "DUNE2-TUTORIAL-SCENE 1";
/// Set header used by tutorial.
pub const SET_HEADER: &str = "DUNE2-TUTORIAL-SET 1";

/// The possible command values used by tutorial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// The wait alternative for command.
    Wait(u16),
    /// The load alternative for command.
    Load(u8),
    /// The frame alternative for command.
    Frame(u8),
    /// The mark alternative for command.
    Mark,
    /// The until alternative for command.
    Until(u16),
    /// The jump alternative for command.
    Jump(usize),
    /// The black alternative for command.
    Black,
    /// The fade alternative for command.
    Fade(usize),
    /// The repeat alternative for command.
    Repeat(u16),
    /// The end repeat alternative for command.
    EndRepeat,
    /// The batch alternative for command.
    Batch(u8, u16),
    /// The sound alternative for command.
    Sound(u8),
    /// The rewind both alternative for command.
    RewindBoth,
    /// The rewind alternative for command.
    Rewind(u8),
    /// The reset cursor alternative for command.
    ResetCursor,
    /// The cursor alternative for command.
    Cursor(u16, u16, u8),
    /// The hide cursor alternative for command.
    HideCursor,
    /// The move cursor alternative for command.
    MoveCursor(u16, u16),
    /// The slide alternative for command.
    Slide(i16),
    /// The palette alternative for command.
    Palette(usize),
    /// The tick alternative for command.
    Tick,
    /// The caption alternative for command.
    Caption(usize),
    /// The hide caption alternative for command.
    HideCaption,
    /// The clear second alternative for command.
    ClearSecond,
    /// The end alternative for command.
    End,
}
/// The scene used by the tutorial module.
#[derive(Debug)]
pub struct Scene {
    /// The identifier of the object to find or update.
    pub id: u8,
    /// The commands stored for this scene.
    pub commands: Vec<Command>,
}
/// The graphic set used by the tutorial module.
#[derive(Debug)]
pub struct GraphicSet {
    /// The tiles associated with this graphic set, when present.
    pub tiles: Option<Vec<u8>>,
    /// The streams stored for this graphic set.
    pub streams: [Option<Stream>; 2],
    /// The seed stored for this graphic set.
    pub(crate) seed: FrameSeed,
}
/// The glyph used by the tutorial module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glyph {
    /// The zero-based index into the relevant sequence.
    pub index: u8,
    /// The column to read or update.
    pub column: u16,
    /// The row to read or update.
    pub row: u16,
}
/// The caption used by the tutorial module.
#[derive(Debug)]
pub struct Caption {
    /// The text stored for this caption.
    pub text: String,
    /// The glyphs stored for this caption.
    pub glyphs: Vec<Glyph>,
}
/// Loaded tutorial resources used by this subsystem.
#[derive(Debug)]
pub struct TutorialAssets {
    /// The scenes stored for this tutorial assets.
    pub(crate) scenes: Vec<Scene>,
    /// The sets stored for this tutorial assets.
    pub(crate) sets: BTreeMap<u8, GraphicSet>,
    /// The palettes stored for this tutorial assets.
    pub(crate) palettes: Vec<[u16; 64]>,
    /// The captions stored for this tutorial assets.
    pub(crate) captions: Vec<Caption>,
    /// Ordered pieces of the caption border and text rows in local coordinates.
    pub(crate) caption_pieces: Vec<SpritePiece>,
    /// The cursor tiles stored for this tutorial assets.
    pub cursor_tiles: Vec<u8>,
    /// The cursor seed stored for this tutorial assets.
    pub(crate) cursor_seed: FrameSeed,
    // Descriptor resources retain the observed original format; these
    // are separate data files, not executable code or address maps.
    /// The cursor shapes stored for this tutorial assets.
    pub cursor_shapes: Vec<Vec<u8>>,
    /// The glyph tiles stored for this tutorial assets.
    pub glyph_tiles: Vec<u8>,
}

/// Obtain the invalid for the tutorial.
///
/// - `s` A value implementing the indicated interface supplied to the invalid operation.
///
/// Returns the invalid.
fn invalid(s: impl Into<String>) -> AssetError {
    AssetError::invalid(s)
}
/// Obtain the number for the tutorial.
///
/// - `s` Text supplied to the number operation.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn number<T: std::str::FromStr>(s: &str) -> Result<T> {
    s.parse()
        .map_err(|_| invalid(format!("invalid asset operand {s:?}")))
}
/// Count the line.
///
/// - `line` The line, if supplied.
/// - `name` The resource or item name to look up.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn count_line(line: Option<&str>, name: &str) -> Result<usize> {
    let line = line.ok_or_else(|| invalid("missing tutorial index line"))?;
    let (key, n) = line
        .split_once(' ')
        .ok_or_else(|| invalid("invalid tutorial index line"))?;
    if key != name {
        return Err(invalid("unexpected tutorial index key"));
    }
    let count = number::<usize>(n)?;
    if count == 0 || count > 256 {
        return Err(invalid("tutorial asset count outside bounds"));
    }
    Ok(count)
}
/// Parse the scene.
///
/// - `id` The identifier of the object to find or update.
/// - `source` The source record or origin of the operation.
///
/// Returns the resulting `Scene`, or an error if the operation cannot complete.
fn parse_scene(id: u8, source: &str) -> Result<Scene> {
    let mut lines = source.lines();
    if lines.next() != Some(SCENE_HEADER) {
        return Err(invalid("invalid tutorial scene version"));
    }
    let mut commands = Vec::new();
    for line in lines {
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        let cmd = match parts.as_slice() {
            ["wait", n] => Command::Wait(number(n)?),
            ["load", n] => Command::Load(number(n)?),
            ["frame", n] => Command::Frame(number(n)?),
            ["mark"] => Command::Mark,
            ["until", n] => Command::Until(number(n)?),
            ["jump", n] => Command::Jump(number(n)?),
            ["black"] => Command::Black,
            ["fade", n] => Command::Fade(number(n)?),
            ["repeat", n] => Command::Repeat(number(n)?),
            ["end_repeat"] => Command::EndRepeat,
            ["batch", p, n] => Command::Batch(number(p)?, number(n)?),
            ["sound", n] => Command::Sound(number(n)?),
            ["rewind_both"] => Command::RewindBoth,
            ["rewind", n] => Command::Rewind(number(n)?),
            ["cursor_reset"] => Command::ResetCursor,
            ["cursor", x, y, k] => Command::Cursor(number(x)?, number(y)?, number(k)?),
            ["cursor_hide"] => Command::HideCursor,
            ["cursor_move", x, y] => Command::MoveCursor(number(x)?, number(y)?),
            ["cursor_slide", n] => Command::Slide(number(n)?),
            ["palette", n] => Command::Palette(number(n)?),
            ["tick"] => Command::Tick,
            ["caption", n] => Command::Caption(number(n)?),
            ["clear_caption"] => Command::HideCaption,
            ["clear_second"] => Command::ClearSecond,
            ["end"] => Command::End,
            _ => return Err(invalid(format!("unknown tutorial command: {line}"))),
        };
        commands.push(cmd);
        if commands.len() > 4096 {
            return Err(invalid("tutorial script exceeds command limit"));
        }
    }
    if commands.last() != Some(&Command::End)
        || commands[..commands.len() - 1].contains(&Command::End)
    {
        return Err(invalid("tutorial scene must have one final end"));
    }
    Ok(Scene { id, commands })
}

/// Read the caption frame and check its geometry against the local tile bank.
///
/// - `root` The asset source containing the tutorial resources.
///
/// Returns the frame pieces in drawing order or an error for an invalid frame.
fn load_caption_pieces(root: &dyn AssetSource) -> Result<Vec<SpritePiece>> {
    /// Number of pieces required for one tutorial caption.
    const PIECES: usize = 36;
    let path = "tutorial/caption.frame";
    let bytes = read(root, path)?;
    let frame = SpriteFrame::decode_bounded(&bytes, false, PIECES)
        .map_err(|e| invalid(format!("{path}: {e}")))?;
    if frame.pieces.len() != PIECES
        || frame.pieces.iter().any(|p| {
            p.size & !0x0f00 != 0
                || p.cull_width != (p.columns() * 8) as i16
                || p.cull_height != (p.rows() * 8) as i16
                || !(0..=272 - p.cull_width).contains(&p.x)
                || !(0..=32 - p.cull_height).contains(&p.y)
                || usize::from(p.tile.id()) + p.columns() * p.rows() > CAPTION_TILES
        })
    {
        return Err(invalid(format!("{path}: invalid caption geometry")));
    }
    Ok(frame.pieces)
}

impl TutorialAssets {
    /// Load the tutorial assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the tutorial assets on success, or the error that prevented it from being created.
    pub(crate) fn load(root: &dyn AssetSource) -> Result<Self> {
        let index = text(root, "tutorial/index.txt")?;
        let mut lines = index.lines();
        if lines.next() != Some(INDEX_HEADER) {
            return Err(invalid("invalid tutorial index version"));
        }
        let n_palettes = count_line(lines.next(), "palettes")?;
        let n_captions = count_line(lines.next(), "captions")?;
        if lines.next().is_some() {
            return Err(invalid("unexpected tutorial index lines"));
        }
        let mut palettes = Vec::new();
        for i in 0..n_palettes {
            let bytes = read(root, &format!("tutorial/palettes/{i:02}.bin"))?;
            if bytes.len() != 128 {
                return Err(invalid("invalid palette length"));
            }
            let mut colors = [0u16; 64];
            for (c, pair) in colors.iter_mut().zip(bytes.chunks_exact(2)) {
                *c = u16::from_be_bytes([pair[0], pair[1]]);
                if *c & !0xeee != 0 {
                    return Err(invalid("invalid palette color bits"));
                }
            }
            palettes.push(colors);
        }
        let glyph_map = read(root, "tutorial/glyph-map.bin")?;
        let glyph_tiles = read(root, "tutorial/glyphs.4bpp")?;
        if glyph_map.len() != 128
            || glyph_tiles.len() < 12 * 32
            || !glyph_tiles.len().is_multiple_of(32)
            || glyph_map
                .iter()
                .any(|&v| usize::from(v) >= glyph_tiles.len() / 32)
        {
            return Err(invalid("invalid glyph resources"));
        }
        let mut captions = Vec::new();
        for i in 0..n_captions {
            let text = text(root, &format!("tutorial/captions/{i:02}.txt"))?;
            let mut glyphs = Vec::new();
            let (mut column, mut row) = (0u16, 0u16);
            for b in text.bytes() {
                if b == b'\n' {
                    row += 1;
                    column = 0;
                    continue;
                }
                if !(32..=126).contains(&b) || column >= 40 || row >= 2 {
                    return Err(invalid("caption outside two visible lines"));
                }
                glyphs.push(Glyph {
                    index: glyph_map[usize::from(b)],
                    column,
                    row,
                });
                column += 1;
            }
            if glyphs.is_empty() {
                return Err(invalid("empty caption"));
            }
            captions.push(Caption { text, glyphs });
        }
        let tiles = |path: &str| -> Result<Vec<u8>> {
            let data = read(root, path)?;
            if data.is_empty() || !data.len().is_multiple_of(32) {
                return Err(invalid(format!("invalid tile data: {path}")));
            }
            Ok(data.into_owned())
        };
        let cursor_tiles = tiles("tutorial/cursor/tiles.4bpp")?;
        let cursor_seed = FrameSeed::decode(&read(root, "tutorial/cursor/frame-seed.bin")?)?;
        let mut cursor_shapes = Vec::new();
        for i in 0..6 {
            let data = read(root, &format!("tutorial/cursor/shape-{i}.bin"))?;
            if data.len() != 0xf2 {
                return Err(invalid("invalid cursor shape length"));
            }
            cursor_shapes.push(data.into_owned());
        }
        let mut sets = BTreeMap::new();
        for id in SET_IDS {
            let base = format!("tutorial/sets/{id:02}");
            let meta = text(root, &format!("{base}/index.txt"))?;
            let mut lines = meta.lines();
            if lines.next() != Some(SET_HEADER) {
                return Err(invalid("invalid graphics set version"));
            }
            let flags = lines
                .next()
                .ok_or_else(|| invalid("missing graphics set flags"))?;
            let flags: Vec<_> = flags.split_ascii_whitespace().collect();
            if flags.len() != 3
                || flags.iter().any(|x| !matches!(*x, "0" | "1"))
                || lines.next().is_some()
            {
                return Err(invalid("invalid graphics set flags"));
            }
            let mut streams = [None, None];
            for (i, s) in streams.iter_mut().enumerate() {
                if flags[i + 1] == "1" {
                    *s = Some(Stream::decode(&read(
                        root,
                        &format!("{base}/plane-{i}.frames"),
                    )?)?);
                }
            }
            let tiles = if flags[0] == "1" {
                Some(tiles(&format!("{base}/tiles.4bpp"))?)
            } else {
                None
            };
            let seed = if tiles.is_some() {
                FrameSeed::decode(&read(root, &format!("{base}/frame-seed.bin"))?)?
            } else {
                FrameSeed::default()
            };
            sets.insert(
                id,
                GraphicSet {
                    tiles,
                    streams,
                    seed,
                },
            );
        }
        let mut scenes = Vec::new();
        for id in SCENE_IDS {
            let scene = parse_scene(id, &text(root, &format!("tutorial/scene-{id}.txt"))?)?;
            for &cmd in &scene.commands {
                let valid = match cmd {
                    Command::Load(id) => sets.contains_key(&id),
                    Command::Frame(p) | Command::Rewind(p) => p < 2,
                    Command::Batch(p, n) => p < 2 && n > 0,
                    Command::Jump(n) => n < scene.commands.len(),
                    Command::Wait(n) | Command::Repeat(n) => n > 0,
                    Command::Fade(n) | Command::Palette(n) => n < palettes.len(),
                    Command::Caption(n) => n < captions.len(),
                    Command::Cursor(_, _, k) => k < 6,
                    Command::Slide(d) => matches!(d, -3 | 3),
                    Command::Until(n) => matches!(n, 0 | 0xffff),
                    _ => true,
                };
                if !valid {
                    return Err(invalid(format!(
                        "invalid command operand in scene {id}: {cmd:?}"
                    )));
                }
            }
            scenes.push(scene);
        }
        Ok(Self {
            scenes,
            sets,
            palettes,
            captions,
            caption_pieces: load_caption_pieces(root)?,
            cursor_tiles,
            cursor_seed,
            cursor_shapes,
            glyph_tiles: glyph_tiles.into_owned(),
        })
    }
    /// Obtain the scenes for the tutorial assets.
    ///
    /// Returns the scenes.
    pub fn scenes(&self) -> &[Scene] {
        &self.scenes
    }
    /// Obtain the sets for the tutorial assets.
    ///
    /// Returns the sets.
    pub fn sets(&self) -> &BTreeMap<u8, GraphicSet> {
        &self.sets
    }
    /// Obtain the palettes for the tutorial assets.
    ///
    /// Returns the palettes.
    pub fn palettes(&self) -> &[[u16; 64]] {
        &self.palettes
    }
    /// Obtain the captions for the tutorial assets.
    ///
    /// Returns the captions.
    pub fn captions(&self) -> &[Caption] {
        &self.captions
    }
}

#[cfg(test)]
mod tests;
