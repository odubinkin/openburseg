//! Campaign territory transition on the suspended mission's display clock.
//! All geometry, palettes and zoom parameters come from named extracted assets.
use super::{
    art::{BANK_BYTES, REGION_STRIDE},
    bad, MapRecord, TerritoryArt, TerritoryBanks, ZoomParameters,
};
use crate::assets::Result;
use crate::presentation::palette::{PaletteFade, MISSION_FADE_DELAY};

// The original vertical blank budget publishes 4,488 bytes per observation.
/// Tile bytes per observation used by deployment.
const TILE_BYTES_PER_OBSERVATION: usize = 0x1188;
/// Map upload observations used by deployment.
const MAP_UPLOAD_OBSERVATIONS: u8 = (2 * BANK_BYTES).div_ceil(TILE_BYTES_PER_OBSERVATION) as u8;
/// Zoom upload observations used by deployment.
const ZOOM_UPLOAD_OBSERVATIONS: u8 = BANK_BYTES.div_ceil(TILE_BYTES_PER_OBSERVATION) as u8;

/// Stages of the deployment sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeploymentPhase {
    /// The dismiss stage of the sequence.
    Dismiss {
        /// The remaining stored for this dismiss.
        remaining: u16,
    },
    /// The map entry stage of the sequence.
    MapEntry,
    /// The map reveal stage of the sequence.
    MapReveal,
    /// The initial wait stage of the sequence.
    InitialWait {
        /// The remaining stored for this initial wait.
        remaining: u16,
    },
    /// The removing stage of the sequence.
    Removing {
        /// The next stored for this removing.
        next: i8,
        /// The delay stored for this removing.
        delay: u8,
        /// Whether special wait done applies to this removing.
        special_wait_done: bool,
    },
    /// The region upload stage of the sequence.
    RegionUpload {
        /// The next stored for this region upload.
        next: i8,
        /// The slot index to inspect or use.
        slot: usize,
    },
    /// The redraw stage of the sequence.
    Redraw {
        /// The next stored for this redraw.
        next: i8,
        /// The slot index to inspect or use.
        slot: usize,
    },
    /// The settle stage of the sequence.
    Settle {
        /// The remaining stored for this settle.
        remaining: u16,
    },
    /// The focus stage of the sequence.
    Focus {
        /// The remaining stored for this focus.
        remaining: u8,
    },
    /// The focus upload stage of the sequence.
    FocusUpload {
        /// The slot index to inspect or use.
        slot: usize,
    },
    /// The position stage of the sequence.
    Position {
        /// The remaining stored for this position.
        remaining: u8,
    },
    /// The focus clear stage of the sequence.
    FocusClear,
    /// The finish stage of the sequence.
    Finish {
        /// The remaining stored for this finish.
        remaining: u8,
    },
    /// The initial zoom upload stage of the sequence.
    InitialZoomUpload,
    /// The zoom stage of the sequence.
    Zoom {
        /// The step stored for this zoom.
        step: u8,
    },
    /// The returned stage of the sequence.
    Returned,
}

/// The moving region used by the deployment module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovingRegion {
    /// The region stored for this moving region.
    pub region: u8,
    /// The distance quarters stored for this moving region.
    pub distance_quarters: u16,
    /// The velocity quarters stored for this moving region.
    pub velocity_quarters: u16,
    /// Whether moving applies to this moving region.
    pub moving: bool,
}

impl MovingRegion {
    /// Offset the vertical coordinate.
    ///
    /// Returns the vertical coordinate.
    pub fn offset_y(self) -> i16 {
        (self.distance_quarters / 4) as i16
    }
}

/// Draw one rectangle into a persistent tile grid. The source's visible
/// sampling cadence omits one fractional advance after the fifth pixel
/// of each eight-pixel tile; express that directly in sample coordinates,
/// not in terms of console registers, carry flags or memory addresses.
///
/// - `pixels` The pixels used by this operation.
/// - `tiles` The tiles to update.
/// - `p` A `ZoomParameters` value supplied to the region operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub fn scale_region(pixels: &[u8], tiles: &mut [u8], p: ZoomParameters) -> Result<()> {
    if tiles.len() != BANK_BYTES
        || !(1..=33).contains(&p.columns)
        || !(1..=14).contains(&p.rows)
        || !(24576..=65536).contains(&p.scale)
    {
        return Err(bad("invalid zoom surface"));
    }
    let scale = p.scale as usize;
    let fractional = scale % 65536;
    for y in 0..p.rows * 8 {
        let source_row = (y * scale / 65536) * REGION_STRIDE;
        for x in (0..p.columns * 8).step_by(2) {
            let sample = |x: usize| {
                let sx = (x * scale - ((x + 3) / 8) * fractional) / 65536;
                pixels
                    .get(source_row + sx)
                    .copied()
                    .ok_or_else(|| bad("zoom sample bounds"))
            };
            let at = (y / 8 * 33 + x / 8) * 32 + (y % 8) * 4 + (x % 8) / 2;
            tiles[at] = sample(x)? << 4 | sample(x + 1)?;
        }
    }
    Ok(())
}

/// The zoom used by the deployment module.
#[derive(Debug, Clone)]
pub struct Zoom {
    /// The pixels stored for this zoom.
    pub pixels: Vec<u8>,
    /// The tiles stored for this zoom.
    pub tiles: [Vec<u8>; 2],
    /// The displayed stored for this zoom.
    pub displayed: usize,
    /// The displayed step associated with this zoom, when present.
    pub displayed_step: Option<u8>,
    /// The prepared associated with this zoom, when present.
    pub prepared: Option<usize>,
    /// The published tiles stored for this zoom.
    published_tiles: Vec<u8>,
}

impl Zoom {
    /// Construct the zoom with the supplied initial state.
    ///
    /// - `art` The art used by this operation.
    /// - `region` The region used by this operation.
    ///
    /// Returns the zoom on success, or the error that prevented it from being created.
    fn new(art: &TerritoryArt, region: u8) -> Result<Self> {
        let mut state = Self {
            pixels: art.region_pixels(region)?,
            tiles: std::array::from_fn(|_| vec![0; BANK_BYTES]),
            displayed: 0,
            displayed_step: None,
            prepared: None,
            published_tiles: vec![0; BANK_BYTES],
        };
        if let Err(error) = scale_region(
            &state.pixels,
            &mut state.tiles[0],
            ZoomParameters {
                scale: 65536,
                columns: 14,
                rows: 10,
                scroll_delta: [0, 0],
            },
        ) {
            return Err(error); // coverage-exclude: Region pixels supply the full canvas, and the fixed initial dimensions and tile bank fit it.
        }
        Ok(state)
    }
    /// Prepare the first.
    ///
    /// - `art` The art used by this operation.
    /// - `region` The region used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn prepare_first(&mut self, art: &TerritoryArt, region: u8) -> Result<()> {
        scale_region(
            &self.pixels,
            &mut self.tiles[1],
            art.zoom_parameters(region, 0),
        )?;
        self.prepared = Some(1);
        Ok(())
    }
    /// Prepare the next.
    ///
    /// - `art` The art used by this operation.
    /// - `region` The region used by this operation.
    /// - `step` The step used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn prepare_next(&mut self, art: &TerritoryArt, region: u8, step: u8) -> Result<()> {
        let current = self.prepared.ok_or_else(|| bad("missing prepared zoom"))?;
        let next = 1 - current;
        let params = art.zoom_parameters(region, step);
        scale_region(&self.pixels, &mut self.tiles[next], params)?;
        self.prepared = Some(next);
        Ok(())
    }
    /// Obtain the publish for the zoom.
    ///
    /// - `step` The step used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn publish(&mut self, step: u8) -> Result<()> {
        self.displayed = 1 - self.prepared.ok_or_else(|| bad("missing zoom bank"))?;
        self.displayed_step = Some(step - 1);
        self.published_tiles
            .copy_from_slice(&self.tiles[self.displayed]);
        Ok(())
    }
    /// Obtain the displayed tiles for the zoom.
    ///
    /// Returns the displayed tiles.
    pub fn displayed_tiles(&self) -> &[u8] {
        &self.published_tiles
    }
}

/// Obtain the darken for the deployment.
///
/// - `color` The color used by this operation.
///
/// Returns the darken.
fn darken(color: u16) -> u16 {
    [(0xe00, 0x200), (0xe0, 0x20), (0xe, 2)]
        .into_iter()
        .map(|(mask, step)| (color & mask).saturating_sub(step))
        .sum()
}

/// The deployment used by the deployment module.
#[derive(Debug, Clone)]
pub struct Deployment {
    /// The record stored for this deployment.
    pub record: MapRecord,
    /// The phase stored for this deployment.
    pub phase: DeploymentPhase,
    /// The banks stored for this deployment.
    pub banks: TerritoryBanks,
    /// The colors stored for this deployment.
    pub colors: [u16; 64],
    /// The bit mask used to select active bits.
    pub mask: u16,
    /// The slots stored for this deployment.
    pub slots: [Option<MovingRegion>; 4],
    /// The previously prepared region sprites are published before motion.
    pub published: [Option<MovingRegion>; 4],
    /// The prepared stored for this deployment.
    prepared: [Option<MovingRegion>; 4],
    /// The ready stored for this deployment.
    ready: [bool; 4],
    /// Dismissal ticks on the clock that advances this deployment.
    pub dismissal_ticks: u8,
    /// Dismissal sprite ticks on the clock that advances this deployment.
    pub(crate) dismissal_sprite_ticks: u8,
    /// Whether indicator visible applies to this deployment.
    pub(crate) indicator_visible: bool,
    /// The scroll stored for this deployment.
    pub scroll: [i16; 2],
    /// The zoom associated with this deployment, when present.
    pub zoom: Option<Zoom>,
    /// The number of logical ticks.
    pub ticks: u32,
    /// Palette count recorded for this deployment.
    palette_count: u8,
    /// Palette index recorded for this deployment.
    palette_index: usize,
    /// The portrait fade stored for this deployment.
    portrait_fade: [u16; 16],
    /// The palette shadow stored for this deployment.
    palette_shadow: [u16; 64],
    /// The map reveal associated with this deployment, when present.
    map_reveal: Option<PaletteFade>,
    /// Completed territory image awaiting visible publication.
    prepared_territory: Option<TerritoryBanks>,
    /// Display observations elapsed during a territory redraw or the initial zoom load.
    tile_observations: u8,
    /// Zoom fade count recorded for this deployment.
    zoom_fade_count: u8,
    /// The zoom wait stored for this deployment.
    zoom_wait: u8,
    /// Whether frozen regions applies to this deployment.
    frozen_regions: bool,
}

impl Deployment {
    /// Construct the deployment with the supplied initial state.
    ///
    /// - `record` The record used by this operation.
    /// - `banks` The banks used by this operation.
    /// - `colors` The colors used by this operation.
    /// - `palette_shadow` The palette shadow used by this operation.
    /// - `palette_count` The palette count used to locate, size, or bound the operation.
    /// - `palette_index` The palette index used to locate, size, or bound the operation.
    ///
    /// Returns the constructed deployment.
    pub fn new(
        record: MapRecord,
        banks: TerritoryBanks,
        colors: [u16; 64],
        palette_shadow: [u16; 64],
        palette_count: u8,
        palette_index: usize,
    ) -> Self {
        Self {
            record,
            phase: DeploymentPhase::Dismiss { remaining: 24 },
            banks,
            colors,
            mask: 0x3ff,
            slots: [None; 4],
            published: [None; 4],
            prepared: [None; 4],
            ready: [false; 4],
            dismissal_ticks: 0,
            dismissal_sprite_ticks: 0,
            indicator_visible: true,
            scroll: [0; 2],
            zoom: None,
            ticks: 0,
            palette_count,
            palette_index,
            portrait_fade: std::array::from_fn(|i| colors[48 + i]),
            palette_shadow,
            map_reveal: None,
            prepared_territory: None,
            tile_observations: 0,
            zoom_fade_count: 40,
            zoom_wait: 0,
            frozen_regions: true,
        }
    }
    /// Tick the regions.
    ///
    /// - `art` The art used by this operation.
    fn tick_regions(&mut self, art: &TerritoryArt) {
        if self.palette_count == 0 {
            self.palette_count = 7;
            for i in 0..4 {
                self.colors[40 + i] = art.normal_palette[40 + (self.palette_index + i) % 4];
            }
            self.palette_index = (self.palette_index + 1) % 4;
        } else {
            self.palette_count -= 1;
        }
        self.published = self.prepared;
        if !self.frozen_regions {
            for (slot, ready) in self.slots.iter_mut().zip(&mut self.ready) {
                if let Some(region) = slot.as_mut().filter(|r| r.moving) {
                    region.velocity_quarters += 1;
                    region.distance_quarters += region.velocity_quarters;
                    if art.region_origin(region.region)[1] + region.offset_y() >= 224 {
                        *slot = None;
                        *ready = false;
                    }
                }
            }
            self.prepared = std::array::from_fn(|i| self.slots[i].filter(|_| self.ready[i]));
        }
    }
    /// Obtain the allocate for the deployment.
    ///
    /// - `region` The region used by this operation.
    ///
    /// Returns the allocate if it is available.
    fn allocate(&mut self, region: u8) -> Option<usize> {
        let candidates: &[usize] = if region == 7 { &[2] } else { &[0, 1, 2, 3] };
        if let Some(slot) = candidates
            .iter()
            .copied()
            .find(|i| self.slots[*i].is_none())
        {
            self.slots[slot] = Some(MovingRegion {
                region,
                distance_quarters: 0,
                velocity_quarters: 0,
                moving: false,
            });
            Some(slot)
        } else {
            None
        }
    }
    /// Publish the map slice.
    ///
    /// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
    fn publish_map_slice(&mut self) -> Result<bool> {
        let target = self
            .prepared_territory
            .take()
            .ok_or_else(|| bad("missing territory redraw"))?;
        let start = usize::from(self.tile_observations) * TILE_BYTES_PER_OBSERVATION;
        self.tile_observations += 1;
        if self.tile_observations == MAP_UPLOAD_OBSERVATIONS {
            // Previous observations already published the prefix of this image.
            self.banks = target;
            return Ok(true);
        }
        let end = start + TILE_BYTES_PER_OBSERVATION;
        for (bank, (published, target)) in
            self.banks.tiles.iter_mut().zip(&target.tiles).enumerate()
        {
            let base = bank * BANK_BYTES;
            let first = start.saturating_sub(base).min(BANK_BYTES);
            let last = end.saturating_sub(base).min(BANK_BYTES);
            published[first..last].copy_from_slice(&target[first..last]);
        }
        self.prepared_territory = Some(target);
        Ok(false)
    }
    /// Remove the ready.
    ///
    /// - `region` The region used by this operation.
    /// - `special_wait_done` Whether special wait done applies to this operation.
    ///
    /// Returns the ready.
    fn remove_ready(&mut self, mut region: i8, mut special_wait_done: bool) -> DeploymentPhase {
        while region >= 0 {
            if region == 7 && !special_wait_done {
                return DeploymentPhase::Removing {
                    next: region,
                    delay: 21,
                    special_wait_done: true,
                };
            }
            if region as u8 != self.record.region {
                return match self.allocate(region as u8) {
                    Some(slot) => DeploymentPhase::RegionUpload { next: region, slot },
                    None => DeploymentPhase::Removing {
                        next: region,
                        delay: 0,
                        special_wait_done: region != 7,
                    },
                };
            }
            region -= 1;
            special_wait_done = false;
        }
        DeploymentPhase::Settle { remaining: 51 }
    }
    /// Advance exactly one source display observation, independent of world
    /// time. The caller retains the shared sound interrupt and reload logic.
    ///
    /// - `art` The art used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
    pub fn step(&mut self, art: &TerritoryArt) -> Result<bool> {
        use DeploymentPhase::*;
        if self.phase == Returned {
            return Ok(true);
        }
        self.ticks += 1;
        if let Zoom { step } = self.phase {
            let zoom = self
                .zoom
                .as_mut()
                .ok_or_else(|| bad("missing zoom state"))?;
            if self.zoom_wait == 0 {
                zoom.prepare_next(art, self.record.region, step)?;
            }
            self.zoom_wait += 1;
            self.zoom_fade_count -= 1;
            if self.zoom_fade_count == 0 {
                self.zoom_fade_count = 5;
                self.colors = self.colors.map(darken);
            }
            // The zoom bank takes four blanking slices. Scroll is visible
            // at the following observation, when the grid changes banks.
            if self.zoom_wait == ZOOM_UPLOAD_OBSERVATIONS + 1 {
                zoom.publish(step)?;
                let params = art.zoom_parameters(self.record.region, step);
                for (scroll, delta) in self.scroll.iter_mut().zip(params.scroll_delta) {
                    *scroll -= delta;
                }
                self.zoom_wait = 0;
                self.phase = if step == 16 {
                    self.colors.fill(0);
                    Returned
                } else {
                    Zoom { step: step + 1 }
                };
            }
            return Ok(self.phase == Returned);
        }
        if self.phase == MapReveal {
            let fade = self
                .map_reveal
                .as_ref()
                .ok_or_else(|| bad("missing territory palette"))?;
            if fade.awaiting_publication() {
                self.colors = *fade.colors();
            }
        }
        self.tick_regions(art);
        self.phase = match self.phase {
            Dismiss { remaining } => {
                self.dismissal_sprite_ticks = self.dismissal_ticks;
                self.dismissal_ticks += 1;
                self.colors[48..].copy_from_slice(&self.portrait_fade);
                if remaining <= 9 {
                    self.portrait_fade = self.portrait_fade.map(darken);
                }
                if remaining > 1 {
                    Dismiss {
                        remaining: remaining - 1,
                    }
                } else {
                    self.frozen_regions = false;
                    self.slots = [None; 4];
                    self.prepared = [None; 4];
                    MapEntry
                }
            }
            MapEntry => {
                let target = if self.record.stage == 9 {
                    art.final_palette
                } else {
                    art.normal_palette
                };
                self.map_reveal = Some(PaletteFade::new(
                    self.palette_shadow,
                    target,
                    MISSION_FADE_DELAY,
                ));
                MapReveal
            }
            MapReveal => {
                let fade = self
                    .map_reveal
                    .as_mut()
                    .ok_or_else(|| bad("missing territory palette"))?;
                if fade.observe() {
                    self.map_reveal = None;
                    InitialWait { remaining: 101 }
                } else {
                    MapReveal
                }
            }
            InitialWait { remaining } if remaining > 1 => InitialWait {
                remaining: remaining - 1,
            },
            InitialWait { .. } => self.remove_ready(9, false),
            Removing {
                next,
                delay,
                special_wait_done,
            } if delay > 1 => Removing {
                next,
                delay: delay - 1,
                special_wait_done,
            },
            Removing {
                next,
                special_wait_done,
                ..
            } => self.remove_ready(next, special_wait_done),
            RegionUpload { next, slot } => {
                self.ready[slot] = true;
                self.mask &= !(1 << (9 - next));
                self.prepared_territory = Some(art.compose_mask(self.record.owners, self.mask)?);
                self.tile_observations = 0;
                Redraw { next, slot }
            }
            Redraw { next, slot } => {
                if self.publish_map_slice()? {
                    self.slots[slot]
                        .as_mut()
                        .ok_or_else(|| bad("missing redrawn region"))?
                        .moving = true;
                    self.remove_ready(next - 1, false)
                } else {
                    Redraw { next, slot }
                }
            }
            Settle { remaining } if remaining > 1 => Settle {
                remaining: remaining - 1,
            },
            Settle { .. } => Focus { remaining: 1 },
            Focus { .. } => {
                if let Some(slot) = self.allocate(self.record.region) {
                    FocusUpload { slot }
                } else {
                    Focus { remaining: 1 } // coverage-exclude: All occupied slots are moving when the 51-observation settle begins. Each falls past the viewport before focus allocation.
                }
            }
            FocusUpload { slot } => {
                self.ready[slot] = true;
                Position { remaining: 3 }
            }
            Position { remaining } if remaining > 1 => Position {
                remaining: remaining - 1,
            },
            Position { .. } => {
                self.tile_observations = 0;
                self.prepared_territory = Some(TerritoryBanks {
                    tiles: std::array::from_fn(|_| vec![0; BANK_BYTES]),
                });
                FocusClear
            }
            FocusClear => {
                if self.publish_map_slice()? {
                    self.indicator_visible = false;
                    Finish { remaining: 5 }
                } else {
                    FocusClear
                }
            }
            Finish { remaining: 3 } => {
                self.scroll = [
                    self.record.focus[0] as i16 - 48,
                    72 - self.record.focus[1] as i16,
                ];
                let owner = self.record.owners[usize::from(self.record.region)];
                if owner != 0 {
                    self.colors[2..8].copy_from_slice(&art.owner_colors(owner));
                }
                self.zoom = Some(self::Zoom::new(art, self.record.region)?);
                self.tile_observations = 0;
                InitialZoomUpload
            }
            Finish { remaining } if remaining > 3 => Finish {
                remaining: remaining - 1,
            },
            InitialZoomUpload => {
                let zoom = self
                    .zoom
                    .as_mut()
                    .ok_or_else(|| bad("missing zoom upload"))?;
                let start = usize::from(self.tile_observations) * TILE_BYTES_PER_OBSERVATION;
                let end = (start + TILE_BYTES_PER_OBSERVATION).min(BANK_BYTES);
                zoom.published_tiles[start..end].copy_from_slice(&zoom.tiles[0][start..end]);
                self.tile_observations += 1;
                if self.tile_observations == ZOOM_UPLOAD_OBSERVATIONS {
                    Finish { remaining: 2 }
                } else {
                    InitialZoomUpload
                }
            }
            Finish { remaining: 2 } => {
                self.frozen_regions = true;
                self.prepared = [None; 4];
                Finish { remaining: 1 }
            }
            Finish { .. } => {
                self.zoom_fade_count = 40;
                self.zoom
                    .as_mut()
                    .ok_or_else(|| bad("missing initial zoom"))?
                    .prepare_first(art, self.record.region)?;
                Zoom { step: 1 }
            }
            Zoom { .. } | Returned => unreachable!(), // coverage-exclude: Zoom and returned phases exit at the start of the step.
        };
        Ok(false)
    }
}
