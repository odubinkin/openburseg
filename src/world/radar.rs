//! Radar display state. Raster rows and timed images are
//! logical resources; no video memory, descriptor pool or device is modeled.
use super::World;
use crate::{
    assets::{read, text, AssetError, AssetSource, Result},
    battlefield::sprites::SpriteImageUpdate,
    mission::{Cell, House, Region},
};
use std::sync::Arc;

/// Side used by radar.
const SIDE: usize = 64;
/// Type alias for the row used by radar.
type Row = [u8; SIDE];
/// Type alias for the rows used by radar.
type Rows = [Row; SIDE];

/// The step used by the radar module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Step {
    /// The number of logical ticks.
    ticks: u16,
    /// The image stored for this step.
    image: usize,
}

/// Loaded radar resources used by this subsystem.
#[derive(Debug)]
pub struct RadarAssets {
    /// The terrain stored for this radar assets.
    terrain: Vec<u8>,
    /// The house that owns or controls the entity.
    owner: [u8; 8],
    /// The border stored for this radar assets.
    border: [[u8; 8]; 3],
    /// The initial border stored for this radar assets.
    initial_border: [[u8; 8]; 3],
    /// The edge stored for this radar assets.
    edge: [u8; 6],
    /// The palettes stored for this radar assets.
    pub palettes: [u8; 3],
    /// The images stored for this radar assets.
    images: Vec<[[u8; 32]; 32]>,
    /// The on stored for this radar assets.
    on: Vec<Step>,
    /// The offset stored for this radar assets.
    off: Vec<Step>,
}
/// Obtain the bad for the radar.
///
/// - `name` The resource or item name to look up.
///
/// Returns the bad.
fn bad(name: &str) -> AssetError {
    AssetError::invalid(format!("radar resource: {name}"))
}
/// Obtain the bytes for the radar.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn bytes<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[u8; N]> {
    read(root, &format!("ui/hud/{name}"))?
        .as_ref()
        .try_into()
        .map_err(|_| bad(name))
}
/// Obtain the patterns for the radar.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn patterns(root: &dyn AssetSource, name: &str) -> Result<[[u8; 8]; 3]> {
    let data = bytes::<12>(root, name)?;
    Ok(std::array::from_fn(|h| {
        std::array::from_fn(|x| {
            let b = data[h * 4 + x / 2];
            if x % 2 == 0 {
                b >> 4
            } else {
                b & 15
            }
        })
    }))
}
/// Obtain the sequence for the radar.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `Step` records, or an error if the operation cannot complete.
fn sequence(root: &dyn AssetSource, name: &str, count: usize) -> Result<Vec<Step>> {
    let data = text(root, &format!("ui/hud/radar/{name}.tsv"))?;
    let mut lines = data.lines();
    if lines.next() != Some("ticks\tframe") {
        return Err(bad(name));
    }
    let mut steps = Vec::new();
    for line in lines {
        let (ticks, image) = line.split_once('\t').ok_or_else(|| bad(name))?;
        let ticks = ticks.parse::<u16>().map_err(|_| bad(name))?;
        let image = image.parse::<usize>().map_err(|_| bad(name))?;
        if ticks > 127 || image >= 12 {
            return Err(bad(name));
        }
        steps.push(Step { ticks, image });
    }
    if steps.len() != count {
        return Err(bad(name));
    }
    Ok(steps)
}
impl RadarAssets {
    /// Load the radar assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the radar assets on success, or the error that prevented it from being created.
    pub(crate) fn load(root: &dyn AssetSource) -> Result<Self> {
        let terrain = bytes::<360>(root, "minimap/terrain-colors.i8")?.to_vec();
        let palette = bytes::<6>(root, "minimap/border-palettes.bin")?;
        let mut images = Vec::new();
        for i in 0..12 {
            let bytes = bytes::<512>(root, &format!("radar/{i:02}.4bpp"))?;
            // One 4x4 tile image, column-major, mirrored in the four
            // quadrants by the original animation descriptor.
            images.push(std::array::from_fn(|y| {
                std::array::from_fn(|x| {
                    let tile = x / 8 * 4 + y / 8;
                    let b = bytes[tile * 32 + (y % 8) * 4 + (x % 8) / 2];
                    if x % 2 == 0 {
                        b >> 4
                    } else {
                        b & 15
                    }
                })
            }));
        }
        Ok(Self {
            terrain,
            owner: bytes(root, "minimap/owner-colors.bin")?,
            border: patterns(root, "minimap/border-patterns.bin")?,
            initial_border: patterns(root, "minimap/initial-border-patterns.bin")?,
            edge: bytes(root, "minimap/edge-colors.bin")?,
            palettes: std::array::from_fn(|h| palette[h * 2] >> 5),
            images,
            on: sequence(root, "on", 19)?,
            off: sequence(root, "off", 18)?,
        })
    }

    /// Obtain the initial row for the radar assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the initial row.
    pub(crate) fn initial_row(&self, house: House, y: usize) -> Row {
        let p = self.initial_border[house.id()];
        if y == 0 || y == SIDE - 1 {
            std::array::from_fn(|x| p[x % 8])
        } else {
            let mut row = [12; SIDE];
            row[0] = p[0];
            row[SIDE - 1] = p[3];
            row
        }
    }

    /// Obtain the image row for the radar assets.
    ///
    /// - `image` The image used by this operation.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the image row.
    pub(crate) fn image_row(&self, image: usize, y: usize) -> &[u8; 32] {
        &self.images[image][y]
    }

    /// Obtain the cell color for the radar assets.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `cell` The map cell to inspect or update.
    /// - `revealed` Whether revealed applies to this operation.
    ///
    /// Returns the cell color.
    fn cell_color(&self, world: &World, cell: Cell, revealed: bool) -> u8 {
        let tile = world.map.at(cell);
        let building_owner = world.building_marker_owner(cell);
        if !revealed {
            return if building_owner == Some(world.mission.house) {
                self.owner[world.mission.house.id()]
            } else {
                12
            };
        }
        let overlay = self.terrain[usize::from(tile.overlay)];
        if (overlay as i8) > 0 {
            return overlay;
        }
        // A field marker can outlive the actor's admission. Its retained
        // owner still colors the radar until the marker is cleared or rebound.
        let owner = if tile.has_field_registration() {
            world.field_marker_owner(cell)
        } else {
            building_owner
        };
        owner.map_or_else(
            || self.terrain[usize::from(tile.ground)],
            |h| self.owner[h.id()],
        )
    }

    /// Obtain the row for the radar assets.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `y` The vertical coordinate.
    /// - `revealed` Whether revealed applies to this operation.
    ///
    /// Returns the row.
    fn row(&self, world: &World, y: usize, revealed: bool) -> Row {
        let house = world.mission.house.id();
        if y == 0 || y == SIDE - 1 {
            return std::array::from_fn(|x| self.border[house][x % 8]);
        }
        let stride = SIDE / world.map.region.side();
        let margin = usize::from(world.map.region.margin());
        let mut row = std::array::from_fn(|x| {
            self.cell_color(
                world,
                Cell {
                    x: (margin + x / stride) as u8,
                    y: (margin + y / stride) as u8,
                },
                revealed,
            )
        });
        // The source packs pairs of color bytes into nibbles. Preserve
        // its visible result even for negative terrain table entries.
        if stride == 1 {
            row[0] = self.edge[house];
            row[SIDE - 1] = self.edge[house];
        }
        for pair in row.chunks_exact_mut(2) {
            let packed = (pair[0] << 4) | pair[1];
            pair[0] = packed >> 4;
            pair[1] = packed & 15;
        }
        if stride == 2 {
            row[0] = self.edge[house];
            row[SIDE - 1] = self.edge[house];
        }
        row
    }

    /// Project world pixels, not cells. The full map's camera begins
    /// one cell inside the border; the compact map begins at cell 16
    /// and resolves half-cell movement. Source projection wraps across
    /// the logical 64-cell world (including temporary edge shake).
    ///
    /// - `region` The region used by this operation.
    /// - `world_pixel` The world pixel used by this operation.
    ///
    /// Returns the cursor offset values in the order shown by the signature.
    pub fn cursor_offset(region: Region, world_pixel: (i32, i32)) -> (i32, i32) {
        let (origin, pixels_per_dot) = match region {
            Region::Full => (32, 32),
            Region::Centered => (512, 16),
        };
        let project = |pixel: i32| (pixel - origin).rem_euclid(64 * 32) / pixels_per_dot;
        (project(world_pixel.0), project(world_pixel.1))
    }
}

/// The animation used by the radar module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
struct Animation {
    /// Whether on applies to this animation.
    on: bool,
    /// The next stored for this animation.
    next: usize,
    /// The remaining stored for this animation.
    remaining: u16,
    /// Whether interrupted applies to this animation.
    interrupted: bool,
}

/// The possible radar advance values used by radar.
enum RadarAdvance {
    /// The operation is waiting for its next observation.
    Waiting,
    /// The image alternative for radar advance.
    Image(SpriteImageUpdate),
    /// The restart alternative for radar advance.
    Restart,
}

/// The radar state maintained across observations.
#[derive(Debug, Clone, Default)]
#[derive(save_derive::Save)]
pub struct RadarState {
    /// Whether revealed applies to this radar state.
    revealed: bool,
    /// The next row stored for this radar state.
    next_row: usize,
    /// The animation state or sequence to use.
    animation: Option<Animation>,
    // Frame transactions share unchanged rows; only presentation updates
    // need a copy. An absent raster denotes the source cleared map.
    /// The rows associated with this radar state, when present.
    rows: Option<Arc<Rows>>,
}
impl RadarState {
    /// Apply the begin operation to the radar state.
    ///
    /// - `on` Whether on applies to this operation.
    fn begin(&mut self, on: bool) {
        self.revealed = on;
        self.next_row = 0;
        if !on {
            self.rows = None;
        }
        self.animation = Some(Animation {
            on,
            next: 0,
            remaining: 0,
            interrupted: false,
        });
    }
    /// Apply the reactivate operation to the radar state.
    fn reactivate(&mut self) {
        self.revealed = true;
        self.next_row = 0;
    }
    /// Obtain the rows mut for the radar state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    ///
    /// Returns the rows mut.
    fn rows_mut(&mut self, assets: &RadarAssets, house: House) -> &mut Rows {
        Arc::make_mut(
            self.rows.get_or_insert_with(|| {
                Arc::new(std::array::from_fn(|y| assets.initial_row(house, y)))
            }),
        )
    }
    /// Obtain the color for the radar state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the color.
    pub fn color(&self, assets: &RadarAssets, house: House, x: usize, y: usize) -> u8 {
        let (x, y) = if self.animation.is_some() {
            (x.min(SIDE - 1 - x), y.min(SIDE - 1 - y))
        } else {
            (x, y)
        };
        self.bank_color(assets, house, x, y)
    }
    /// Sample the underlying graphic without applying the current
    /// descriptor's mirroring. A previously prepared list can still
    /// reference all four quadrants after the descriptor changes mode.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the bank color.
    pub(crate) fn bank_color(&self, assets: &RadarAssets, house: House, x: usize, y: usize) -> u8 {
        self.rows
            .as_ref()
            .map_or_else(|| assets.initial_row(house, y)[x], |r| r[y][x])
    }
    /// Check the animation active condition for the radar state.
    ///
    /// Returns whether the animation active test or action succeeded.
    pub fn animation_active(&self) -> bool {
        self.animation.is_some()
    }
    /// Read the next row recorded in the radar state.
    ///
    /// Returns the next row.
    pub fn next_row(&self) -> usize {
        self.next_row
    }
    /// The powered reveal has four stages exposed to the southern impact.
    ///
    /// Returns the interruption overlay if it is available.
    pub(super) fn interruption_overlay(&self) -> Option<u8> {
        self.animation
            .filter(|a| a.on && !a.interrupted && matches!(a.next, 3..=5 | 14))
            .map(|_| 70)
    }

    /// Apply the interrupt reveal operation to the radar state.
    pub(super) fn interrupt_reveal(&mut self) {
        if let Some(animation) = &mut self.animation {
            animation.interrupted = true;
            animation.remaining = 0;
        }
    }

    /// Draw the row.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    fn draw_row(&mut self, assets: &RadarAssets, world: &World) {
        let y = self.next_row;
        let row = assets.row(world, y, self.revealed);
        self.rows_mut(assets, world.mission.house)[y] = row;
        self.next_row = (y + 1) % SIDE;
    }
    /// Advance the radar state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns the advance.
    fn advance(&mut self, assets: &RadarAssets, world: &World, elapsed: u16) -> RadarAdvance {
        if let Some(mut a) = self.animation {
            if (a.remaining as i16) > (elapsed as i16) {
                a.remaining = a.remaining.wrapping_sub(elapsed);
                self.animation = Some(a);
                return RadarAdvance::Waiting;
            }
            if a.interrupted {
                return RadarAdvance::Restart;
            }
            let sequence = if a.on { &assets.on } else { &assets.off };
            if let Some(step) = sequence.get(a.next) {
                a.remaining = step.ticks;
                a.next += 1;
                self.animation = Some(a);
                // The original image occupies the top-left quadrant of
                // the ordinary map graphic, which persists until refreshed.
                let rows = self.rows_mut(assets, world.mission.house);
                for (y, row) in assets.images[step.image].iter().enumerate() {
                    rows[y][..32].copy_from_slice(row);
                }
                return RadarAdvance::Image(SpriteImageUpdate::RadarImage(step.image));
            }
            self.animation = None;
        }
        let y = self.next_row;
        self.draw_row(assets, world);
        let row = &self.rows.as_ref().unwrap()[y];
        let packed = std::array::from_fn(|x| (row[x * 2] << 4) | row[x * 2 + 1]);
        RadarAdvance::Image(SpriteImageUpdate::RadarRow { y, packed })
    }
    /// Apply the refresh operation to the radar state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    fn refresh(&mut self, assets: &RadarAssets, world: &World) {
        self.animation = None;
        // One reset/fallthrough row, then 65 additional source row calls.
        for _ in 0..66 {
            self.draw_row(assets, world);
        }
    }
}
impl World {
    /// Check the radar ready condition for the mission world.
    ///
    /// Returns whether the radar ready test or action succeeded.
    fn radar_ready(&self) -> bool {
        let h = &self.houses[self.mission.house.id()];
        h.technology & (1 << 18) != 0 && h.power_used <= h.power_produced
    }
    /// The hardware-era active flag is distinct from display preference.
    /// Normal readiness transitions animate and request effect 62 once.
    ///
    /// Returns whether the radar test or action succeeded.
    pub fn update_radar(&mut self) -> bool {
        let ready = self.radar_ready();
        let changed = ready != self.radar_active;
        if changed && self.radar_enabled {
            self.radar.begin(ready);
            if !ready {
                self.map.stage_mission_image(SpriteImageUpdate::RadarClear(self.mission.house));
            }
            self.sound_cues
                .push(crate::audio::dispatch::Cue::Effect(62));
        }
        self.radar_active = ready;
        changed
    }
    /// Source menu reactivation is silent and resets the reveal row when
    /// ready; the full redraw is performed on return to the mission.
    ///
    /// - `enabled` Whether enabled applies to this operation.
    pub fn set_radar_enabled(&mut self, enabled: bool) {
        if enabled && !self.radar_enabled {
            let ready = self.radar_ready();
            if ready {
                self.radar.reactivate();
            } else if self.radar_active {
                self.radar.begin(false);
                self.map.stage_mission_image(SpriteImageUpdate::RadarClear(self.mission.house));
                self.sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(62));
            }
            self.radar_active = ready;
        }
        self.radar_enabled = enabled;
    }
    /// Advance the normal radar tail. Return true if the interrupted
    /// reveal requires a fresh startup instead of another image.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns whether the radar test or action succeeded.
    pub fn advance_radar(&mut self, assets: &RadarAssets, elapsed: u16) -> bool {
        // The original row/animation tail runs even when its sprites are hidden.
        let mut radar = std::mem::take(&mut self.radar);
        let update = radar.advance(assets, self, elapsed);
        self.radar = radar;
        match update {
            RadarAdvance::Waiting => false,
            RadarAdvance::Image(update) => {
                self.map.stage_mission_image(update);
                false
            }
            RadarAdvance::Restart => true,
        }
    }
    /// Refresh the radar.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn refresh_radar(&mut self, assets: &RadarAssets) {
        let mut radar = std::mem::take(&mut self.radar);
        radar.refresh(assets, self);
        self.radar = radar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::GameAssets, audio::dispatch::Cue};

    fn fixture() -> (GameAssets, World) {
        let assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        (assets, world)
    }

    #[test]
    fn radar_power_animation_and_hidden_reactivation() {
        let (mut assets, mut world) = fixture();
        assets.radar.on[0].ticks = 1;
        let radar = &assets.radar;
        let h = world.mission.house;
        world.houses[h.id()].technology |= 1 << 18;
        world.houses[h.id()].power_used = 10;
        world.houses[h.id()].power_produced = 10;
        world.sound_cues.clear();
        assert!(world.update_radar());
        assert!(world.radar_active);
        assert!(!world.update_radar());
        assert_eq!(world.sound_cues, vec![Cue::Effect(62)]);
        for (on, steps) in [(true, &radar.on), (false, &radar.off)] {
            if !on {
                world.houses[h.id()].power_produced = 9;
                assert!(world.update_radar());
                assert!(!world.radar_active);
                assert_eq!(world.sound_cues, vec![Cue::Effect(62); 2]);
                assert!(world.radar.rows.is_none());
            }
            world.advance_radar(radar, 1);
            for (i, step) in steps.iter().enumerate() {
                assert_eq!(world.radar.animation.unwrap().on, on);
                assert_eq!(world.radar.animation.unwrap().next, i + 1);
                assert_eq!(world.radar.next_row(), 0);
                for y in 0..64 {
                    for x in 0..64 {
                        assert_eq!(
                            world.radar.color(radar, h, x, y),
                            radar.images[step.image][y.min(63 - y)][x.min(63 - x)]
                        );
                    }
                }
                if step.ticks > 1 {
                    world.advance_radar(radar, step.ticks - 1);
                    assert_eq!(world.radar.animation.unwrap().next, i + 1);
                    assert_eq!(world.radar.animation.unwrap().remaining, 1);
                }
                world.advance_radar(radar, 1);
            }
            assert!(world.radar.animation.is_none());
            assert_eq!(world.radar.next_row(), 1);
            for x in 0..64 {
                assert_eq!(
                    world.radar.color(radar, h, x, 0),
                    radar.border[h.id()][x % 8]
                );
            }
        }
        world.set_radar_enabled(false);
        world.sound_cues.clear();
        world.houses[h.id()].power_produced = 10;
        assert!(world.update_radar());
        assert!(world.radar.animation.is_none());
        assert!(!world.radar.revealed);
        assert!(world.sound_cues.is_empty());
        world.set_radar_enabled(true);
        assert!(world.radar.revealed);
        assert_eq!(world.radar.next_row(), 0);
        world.refresh_radar(radar);
        assert_eq!(world.radar.next_row(), 2);
        assert!(world.sound_cues.is_empty());
        for y in 0..64 {
            assert_eq!(
                world.radar.rows.as_ref().unwrap()[y],
                radar.row(&world, y, true)
            );
        }
    }

    #[test]
    fn radar_hidden_power_transitions_preserve_inflight_stream() {
        let (assets, mut world) = fixture();
        let h = world.mission.house.id();
        world.houses[h].technology |= 1 << 18;
        world.houses[h].power_used = 10;
        world.houses[h].power_produced = 10;
        assert!(world.update_radar());
        world.advance_radar(&assets.radar, 1);
        let animation = world.radar.animation;
        world.sound_cues.clear();
        world.set_radar_enabled(false);
        world.houses[h].power_produced = 9;
        assert!(world.update_radar());
        assert!(!world.radar_active);
        assert!(world.radar.revealed);
        assert_eq!(world.radar.animation, animation);
        world.advance_radar(&assets.radar, animation.unwrap().remaining);
        assert_eq!(world.radar.animation.unwrap().next, 2);
        let animation = world.radar.animation;
        world.set_radar_enabled(true);
        assert_eq!(world.radar.animation, animation);
        assert!(!world.radar_active);
        assert!(world.radar.revealed);
        assert!(world.sound_cues.is_empty());
        world.refresh_radar(&assets.radar);
        assert!(!world.radar.animation_active());
        assert_eq!(world.radar.next_row(), 2);
        assert!(world.radar.revealed);
        world.houses[h].power_produced = 10;
        assert!(world.update_radar());
        assert!(world.radar.animation.unwrap().on);
        assert_eq!(world.radar.next_row(), 0);
        assert_eq!(world.sound_cues, vec![Cue::Effect(62)]);
    }

    #[test]
    fn exterior_impact_during_a_powered_radar_reveal_requests_a_fresh_session() {
        use crate::world::{
            geometry::Position,
            map::{EdgeImpactRedraw, TerrainDisplayChange},
            scheduler::{MissionSimulation, Progress},
            scripts::{GameRandom, Viewport},
        };

        let (mut assets, mut world) = fixture();
        assets.radar.on.extend([Step { ticks: 11, image: 2 }, Step { ticks: 13, image: 3 }]);
        let index = world.mission.house.id();
        world.houses[index].technology |= 1 << 18;
        world.houses[index].power_used = 37;
        world.houses[index].power_produced = 39;
        assert!(world.update_radar());
        assert!(!world.advance_radar(&assets.radar, 1));
        assert!(!world.advance_radar(&assets.radar, 3));
        assert!(!world.advance_radar(&assets.radar, 5));
        assert_eq!(world.radar.interruption_overlay(), Some(70));

        let mut random = GameRandom::new([41, 86, 181]);
        let pos = Position { x: 53 * 256 + 128, y: 65 * 256 + 128 };
        let strength = assets.catalog.buildings[14].stats.max_health;
        world.map.take_terrain_display_changes();
        let alias = Cell { x: 53, y: 1 };
        let tile = world.map.at(alias);
        let previous = (tile.ground, tile.overlay);
        world.impact(&assets, 1, pos, strength, None, &mut random).unwrap();
        assert_eq!(world.radar.interruption_overlay(), None);
        assert_eq!(
            world.map.take_terrain_display_changes(),
            [TerrainDisplayChange::EdgeImpact(EdgeImpactRedraw {
                cell: alias,
                previous,
                replacement: (assets.world_rules.wall_base, 70),
            })]
        );

        let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
        let viewport = Viewport { origin: Cell { x: 22, y: 24 } };
        assert_eq!(sim.advance(&assets, 1, viewport), Progress::RestartRequested);
        assert!(sim.restart_requested());
        assert_eq!(sim.advance(&assets, 2, viewport), Progress::RestartRequested);
        assert_eq!(sim.tick(), 0);
    }

    #[test]
    fn radar_tail_samples_terrain_before_tile_animation() {
        use crate::{
            mission::{MissionDefinition, Setup},
            world::{scheduler::{MissionSimulation, Progress}, scripts::{GameRandom, Viewport}},
        };
        let (assets, _) = fixture();
        let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
        mission.setup.retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        mission.conditions.ending_flags = 0;
        let base = World::initialize(mission, &assets.catalog, &assets.battlefield, &assets.world_rules, &assets.programs).unwrap();
        let clip = 44;
        let frames = assets.battlefield.animations.tile_variant(clip, 0).unwrap();
        let elapsed = u64::try_from(frames[0].duration).unwrap();
        for region in [Region::Full, Region::Centered] {
            let mut world = base.clone();
            world.map.region = region;
            let cell = Cell { x: 25, y: 25 };
            let stride = 64 / region.side();
            let x = usize::from(cell.x - region.margin()) * stride;
            let y = usize::from(cell.y - region.margin()) * stride;
            let tile = world.map.at_mut(cell);
            tile.ground = 127;
            tile.overlay = 0;
            tile.unit = None;
            tile.building = None;
            world.radar.revealed = true;
            world.radar.next_row = y;
            world.map.start_tile_animation(&assets.battlefield, cell, vec![cell], clip, frames[0]);
            let old_color = assets.radar.row(&world, y, true)[x];
            let mut expected = world.clone();
            expected.advance_visual_animations(&assets, elapsed as u16);
            assert_eq!(expected.map.at(cell).ground, frames[1].id);
            let new_color = assets.radar.row(&expected, y, true)[x];
            assert_ne!(old_color, new_color);
            let mut sim = MissionSimulation::new(world, GameRandom::new([1, 2, 3]), 0, u64::MAX);
            let viewport = Viewport { origin: Cell { x: 20, y: 20 } };
            let report = sim.advance(&assets, elapsed, viewport);
            assert!(matches!(report, Progress::Completed(_)), "{report:?}");
            assert_eq!(sim.world().map.at(cell).ground, frames[1].id);
            assert_eq!(sim.world().radar.next_row(), (y + 1) % 64);
            assert_eq!(sim.world().radar.color(&assets.radar, House::Atreides, x, y), old_color);
        }
    }

    #[test]
    fn radar_compact_and_full_projection() {
        let (assets, mut world) = fixture();
        let radar = &assets.radar;
        let h = world.mission.house.id();
        for region in [Region::Full, Region::Centered] {
            world.map.region = region;
            let stride = 64 / region.side();
            let cell = Cell {
                x: region.margin() + 1,
                y: region.margin() + (2 / stride) as u8,
            };
            let tile = world.map.at_mut(cell);
            tile.overlay = 33;
            tile.building = None;
            tile.unit = None;
            let overlay_color = radar.terrain[33];
            let row = radar.row(&world, 2, true);
            assert_eq!(&row[stride..stride * 2], &vec![overlay_color; stride]);
            assert_eq!(row[63], radar.edge[h]);
            assert_eq!(radar.row(&world, 2, false)[stride], 12);
            let pixel = (i32::from(cell.x) * 32, i32::from(cell.y) * 32);
            assert_eq!(
                RadarAssets::cursor_offset(region, pixel),
                if region == Region::Full {
                    (0, 1)
                } else {
                    (2, 2)
                }
            );
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl RadarAssets {
    /// Construct authored radar frames and timers.
    ///
    /// Returns the fixture radar assets.
    pub(crate) fn synthetic() -> Self {
        use crate::test_fixtures::{radar_pixel, RADAR_OFF, RADAR_ON};

        let steps = |order: [(u16, usize); 2]| {
            order
                .into_iter()
                .map(|(ticks, image)| Step { ticks, image })
                .collect()
        };
        Self {
            terrain: (0..512)
                .map(|i| if i == 0 { 0 } else { (1 + i % 14) as u8 })
                .collect(),
            owner: [3, 4, 5, 6, 7, 8, 9, 10],
            border: std::array::from_fn(|house| std::array::from_fn(|x| (1 + house + x % 5) as u8)),
            initial_border: [[2, 3, 4, 5, 6, 7, 8, 9]; 3],
            edge: [2, 5, 8, 11, 14, 3],
            palettes: [1, 2, 3],
            images: (0..4)
                .map(|frame| {
                    std::array::from_fn(|y| std::array::from_fn(|x| radar_pixel(frame, x, y)))
                })
                .collect(),
            on: steps(RADAR_ON),
            off: steps(RADAR_OFF),
        }
    }
}

#[cfg(feature = "test-support")]
impl RadarAssets {
    /// Extend the authored reveal through the interruptible observations.
    pub(crate) fn extend_authored_reveal(&mut self) {
        self.on.extend([Step { ticks: 11, image: 2 }, Step { ticks: 13, image: 3 }]);
    }
}

#[cfg(test)]
pub(crate) mod test_assets;
