//! Battlefield terrain and sprite rasterization.

use super::projection::{DescriptorId, UiRole};
use super::*;

/// Front-to-back position behind the visible pointer and ahead of the radar.
///
/// - `ids` Accepted descriptors in front-to-back order.
///
/// Returns the number of pieces in front of the outline.
pub(super) fn after_pointer(ids: impl Iterator<Item = projection::DescriptorId>) -> usize {
    ids.enumerate()
        .filter(|(_, id)| *id == DescriptorId::Ui(UiRole::Cursor))
        .map(|(i, _)| i + 1)
        .last()
        .unwrap_or(0)
}

/// Apply the blit world piece operation to the render.
///
/// - `out` The out to update.
/// - `xy` The xy used by this operation.
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `w` The w used by this operation.
/// - `h` The h used by this operation.
/// - `priority` The priority used by this operation.
/// - `occupied` The occupied to update.
/// - `high` Whether high applies to this operation.
pub(super) fn blit_world_piece(
    out: &mut Raster,
    xy: Point,
    bytes: &[u8],
    w: usize,
    h: usize,
    priority: &[bool],
    occupied: &mut [bool],
    high: bool,
) {
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (xy.0 + x as i32, xy.1 + y as i32);
            if !(0..i32::from(out.width)).contains(&dx) || !(0..i32::from(out.height)).contains(&dy)
            {
                continue;
            }
            let at = dy as usize * usize::from(out.width) + dx as usize;
            let src = (y * w + x) * 4;
            if occupied[at] || bytes[src + 3] == 0 {
                continue;
            }
            occupied[at] = true;
            if high || !priority[at] {
                out.put(
                    dx as usize,
                    dy as usize,
                    bytes[src..src + 3].try_into().unwrap(),
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn world_sprite_opaque_precedence_before_plane_priority() {
    let mut out = Raster::new(3, 1);
    let mut occupied = [false; 3];
    let priority = [true, false, false];
    let first = [200, 10, 10, 255, 200, 10, 10, 255, 0, 0, 0, 0];
    let second = [10, 200, 10, 255, 10, 200, 10, 255, 10, 200, 10, 255];
    blit_world_piece(
        &mut out,
        (0, 0),
        &first,
        3,
        1,
        &priority,
        &mut occupied,
        false,
    );
    blit_world_piece(
        &mut out,
        (0, 0),
        &second,
        3,
        1,
        &priority,
        &mut occupied,
        true,
    );
    assert_eq!(out.rgba, [0, 0, 0, 255, 200, 10, 10, 255, 10, 200, 10, 255]);
}

#[cfg(test)]
#[test]
fn clipped_world_piece_samples_the_surviving_pixel_and_mask_entry() {
    let mut out = Raster::new(2, 2);
    let bytes: Vec<_> = (0..4u8)
        .flat_map(|pixel| [47 + pixel, 91 - pixel, 233, 255])
        .collect();
    let mut occupied = [false; 4];
    blit_world_piece(
        &mut out,
        (-1, -1),
        &bytes,
        2,
        2,
        &[false; 4],
        &mut occupied,
        false,
    );
    assert_eq!(&out.rgba[..4], &[50, 88, 233, 255]);
    assert_eq!(&occupied, &[true, false, false, false]);
}

/// Projection using logical 8-subunit pixels and the original piece attributes.
pub(super) struct Painter<'a> {
    /// The loaded game assets and tables used for this operation.
    pub(super) assets: &'a GameAssets,
    /// The destination or source pixel buffer.
    pub(super) raster: Raster,
    /// The priority stored for this painter.
    pub(super) priority: Vec<bool>,
    /// The phases stored for this painter.
    pub(super) phases: [Option<usize>; 2],
}
impl Painter<'_> {
    /// Paint uncovered outline pixels in sprite order.
    ///
    /// - `outline` Rounded Classic spans.
    /// - `occupied` Pixels claimed by foreground sprites.
    pub(super) fn paint_radar(&mut self, outline: view::RadarOutline, occupied: &mut [bool]) {
        let white = view::RadarOutline::intensity(0);
        let (width, height) = (
            usize::from(self.raster.width),
            usize::from(self.raster.height),
        );
        for (x, y) in outline.pixels(width, height) {
            if !std::mem::replace(&mut occupied[y * width + x], true) {
                self.raster.put(x, y, [white; 3]);
            }
        }
    }

    /// Paint the descriptors.
    ///
    /// - `descriptors` The descriptors used by this operation.
    /// - `order` The order to assign or inspect.
    /// - `pass` The pass to update.
    ///
    /// - `view` Published view used when the battlefield outline is requested.
    pub(super) fn paint_descriptors(
        &mut self,
        descriptors: &[WorldDescriptor<'_>],
        order: &mut DescriptorOrder<projection::DescriptorId>,
        pass: &mut SpritePass,
        view: Option<view::View>,
    ) {
        let mut occupied = vec![false; WIDTH * HEIGHT];
        let atlas = &self.assets.battlefield.atlas;
        let mut pieces = Vec::new();
        project(descriptors, order, pass, None, |d, p, xy| {
            pieces.push((d, p, xy))
        });
        let visible = pieces
            .iter()
            .any(|(d, ..)| d.id == DescriptorId::Ui(UiRole::Radar));
        let position = after_pointer(pieces.iter().map(|(d, ..)| d.id));
        let mut outline = view.and_then(|v| v.radar_outline(visible));
        for (i, (d, p, xy)) in pieces.into_iter().enumerate() {
            if i == position {
                if let Some(outline) = outline.take() {
                    self.paint_radar(outline, &mut occupied);
                }
            }
            let phases = if d.screen_space {
                [None; 2]
            } else {
                self.phases
            };
            if let Some(rgba) =
                p.rgba_animated(atlas, d.graphic.as_deref(), Some(p.tile.palette()), phases)
            {
                blit_world_piece(
                    &mut self.raster,
                    xy,
                    &rgba,
                    p.columns() * 8,
                    p.rows() * 8,
                    &self.priority,
                    &mut occupied,
                    p.tile.priority(),
                );
            }
        }
        if let Some(outline) = outline {
            self.paint_radar(outline, &mut occupied);
        }
    }
}

/// The host's relative grid cursor can be between cells while completing
/// a direction. Its continuous sprite anchor and latched hover are distinct.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `navigation` The current cursor and navigation state.
/// - `credits` The current credit amount.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn battlefield_with_navigation(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    navigation: &navigation::Navigation,
    credits: u32,
) -> Result<Raster> {
    battlefield_with_navigation_observed(assets, world, camera, control, navigation, credits, None)
}

/// Obtain the battlefield with navigation observed for the render.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `navigation` The current cursor and navigation state.
/// - `credits` The current credit amount.
/// - `observation` The observation, if supplied.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn battlefield_with_navigation_observed(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    navigation: &navigation::Navigation,
    credits: u32,
    observation: Option<(&mut SpriteTimeline, u32)>,
) -> Result<Raster> {
    render_battlefield(
        assets,
        world,
        camera,
        control,
        navigation.point(),
        credits,
        None,
        navigation.relative_grid(),
        observation,
    )
}

/// The result ceremony keeps the live battlefield and original HUD but
/// hides the input cursors and publishes the screen-space flag.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn result_ceremony(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    credits: u32,
    ceremony: &crate::campaign::Ceremony,
) -> Result<Raster> {
    result_ceremony_observed(assets, world, camera, credits, ceremony, None)
}

/// Obtain the result ceremony observed for the render.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony used by this operation.
/// - `observation` The observation, if supplied.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn result_ceremony_observed(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    credits: u32,
    ceremony: &crate::campaign::Ceremony,
    observation: Option<(&mut SpriteTimeline, u32)>,
) -> Result<Raster> {
    render_battlefield(
        assets,
        world,
        camera,
        &Control::default(),
        (-1, -1),
        credits,
        Some(ceremony),
        None,
        observation,
    )
}

/// Advance source-visible descriptor publication without allocating a raster
/// or generating HUD image bytes. One call per completed logical display tick.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `navigation` The current cursor and navigation state.
/// - `credits` The current credit amount.
/// - `timeline` The timeline to update.
/// - `tick` The logical tick at which to perform the operation.
pub fn observe_battlefield(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    navigation: &navigation::Navigation,
    credits: u32,
    timeline: &mut SpriteTimeline,
    tick: u32,
) {
    observe_descriptors(
        assets,
        world,
        camera,
        control,
        navigation.point(),
        credits,
        None,
        navigation.relative_grid(),
        timeline,
        tick,
    );
}

/// Observe the ceremony.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony used by this operation.
/// - `timeline` The timeline to update.
/// - `tick` The logical tick at which to perform the operation.
pub fn observe_ceremony(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    credits: u32,
    ceremony: &crate::campaign::Ceremony,
    timeline: &mut SpriteTimeline,
    tick: u32,
) {
    observe_descriptors(
        assets,
        world,
        camera,
        &Control::default(),
        (-1, -1),
        credits,
        Some(ceremony),
        None,
        timeline,
        tick,
    );
}

/// Observe the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `cursor` The current pointer position or cursor state.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony, if supplied.
/// - `relative_grid` The relative grid, if supplied.
/// - `timeline` The timeline to update.
/// - `tick` The logical tick at which to perform the operation.
pub(super) fn observe_descriptors(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    cursor: Point,
    credits: u32,
    ceremony: Option<&crate::campaign::Ceremony>,
    relative_grid: Option<Cell>,
    timeline: &mut SpriteTimeline,
    tick: u32,
) {
    if timeline.has_observed(tick) {
        return;
    }
    timeline.refresh_hud(assets, world, control);
    let descriptors = mission_descriptors(
        assets,
        world,
        camera,
        control,
        cursor,
        credits,
        ceremony.map(|c| CeremonySprites::Published(c.flag.as_ref())),
        relative_grid,
        false,
        false,
        timeline.hud_history(),
    );
    let mut order = timeline.retained_order();
    prepare_mission_order(&descriptors, &mut order);
    let mut pass = timeline.begin(tick);
    project(&descriptors, &mut order, &mut pass, None, |_, _, _| {});
    timeline.commit_order(tick, pass, order);
}

/// Obtain the battlefield inner for the render.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `cursor` The current pointer position or cursor state.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony, if supplied.
/// - `relative_grid` The relative grid, if supplied.
/// - `observation` The observation, if supplied.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub(crate) fn render_battlefield(
    assets: &GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    cursor: Point,
    credits: u32,
    ceremony: Option<&crate::campaign::Ceremony>,
    relative_grid: Option<Cell>,
    mut observation: Option<(&mut SpriteTimeline, u32)>,
) -> Result<Raster> {
    let mut p = terrain_projection(assets, world, camera)?;
    let history = observation.as_mut().and_then(|(timeline, tick)| {
        if !timeline.has_observed(*tick) {
            timeline.refresh_hud(assets, world, control);
        }
        timeline.hud_history()
    });
    let descriptors = mission_descriptors(
        assets,
        world,
        camera,
        control,
        cursor,
        credits,
        ceremony.map(|c| CeremonySprites::Published(c.flag.as_ref())),
        relative_grid,
        true,
        true,
        history,
    );
    let (mut order, mut pass) = observation.as_ref().map_or_else(
        || (DescriptorOrder::default(), SpritePass::default()),
        |(timeline, tick)| (timeline.retained_order(), timeline.begin(*tick)),
    );
    prepare_mission_order(&descriptors, &mut order);
    p.paint_descriptors(
        &descriptors,
        &mut order,
        &mut pass,
        Some(view::View::logical(camera, world.map.region)),
    );
    if let Some((timeline, tick)) = observation {
        timeline.commit_order(tick, pass, order);
    }
    Ok(p.raster)
}

/// The current logical terrain frame without actors or HUD. The live
/// compositor uses the same projection, including the sprite-priority mask.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn terrain_frame(assets: &GameAssets, world: &World, camera: Camera) -> Result<Raster> {
    Ok(terrain_projection(assets, world, camera)?.raster)
}

/// Obtain the terrain projection for the render.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn terrain_projection<'a>(
    assets: &'a GameAssets,
    world: &World,
    camera: Camera,
) -> Result<Painter<'a>> {
    terrain_snapshot_projection(assets, &TerrainSnapshot::capture(assets, world, camera))
}

/// Obtain the terrain snapshot projection for the render.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `terrain` The terrain used by this operation.
///
/// Returns the computed value, or an error if the operation cannot complete.
pub(super) fn terrain_snapshot_projection<'a>(
    assets: &'a GameAssets,
    terrain: &TerrainSnapshot,
) -> Result<Painter<'a>> {
    terrain_snapshot_projection_using(assets, terrain, Vec::new())
}

/// Paint captured terrain using a reusable priority buffer.
///
/// - `assets` The loaded game resources.
/// - `terrain` The terrain used by this operation.
/// - `priority` Scratch storage for the new frame's pixel priorities.
///
/// Returns the painter or a terrain projection error.
pub(super) fn terrain_snapshot_projection_using<'a>(
    assets: &'a GameAssets,
    terrain: &TerrainSnapshot,
    priority: Vec<bool>,
) -> Result<Painter<'a>> {
    let camera = terrain.camera;
    terrain_snapshot_crop(
        assets,
        terrain,
        view::Capture {
            start: (camera.x, camera.y),
            end: (camera.x + WIDTH as i32, camera.y + HEIGHT as i32),
        },
        priority,
    )
}

/// Paint a crop in world coordinates without changing the published camera.
///
/// - `assets` Pinned resource generation.
/// - `terrain` Captured cells and image banks.
/// - `crop` Half-open absolute world bounds.
/// - `priority` Reusable priority mask.
///
/// Returns the software plane and its priority mask.
pub(super) fn terrain_snapshot_crop<'a>(
    assets: &'a GameAssets,
    terrain: &TerrainSnapshot,
    crop: view::Capture,
    mut priority: Vec<bool>,
) -> Result<Painter<'a>> {
    let ((left, top_edge), (right, bottom)) = (crop.start, crop.end);
    if left < 0
        || top_edge < 0
        || right > 2048
        || bottom > 2048
        || right <= left
        || bottom <= top_edge
    {
        return Err(bad("terrain viewport outside map"));
    }
    let (width, height) = ((right - left) as usize, (bottom - top_edge) as usize);
    priority.resize(width * height, false);
    priority.fill(false);
    let mut p = Painter {
        assets,
        raster: Raster::new(width as u16, height as u16),
        priority,
        phases: terrain.phases(),
    };
    let b = &assets.battlefield;
    let palette = b.atlas.palette.map(color_rgb);
    let (left, top_edge, right, bottom) = (
        left as usize,
        top_edge as usize,
        right as usize,
        bottom as usize,
    );
    for tile_y in (top_edge & !7..bottom).step_by(8) {
        for tile_x in (left & !7..right).step_by(8) {
            let cell = Cell {
                x: (tile_x / 32) as u8,
                y: (tile_y / 32) as u8,
            };
            let i = (tile_y % 32 / 8) * 4 + tile_x % 32 / 8;
            let pattern = terrain
                .pattern(cell)
                .ok_or_else(|| bad("uncaptured terrain cell"))?;
            if !pattern.tile_is_painted(i) {
                continue;
            }
            let (ground, overlay) = (pattern.ground, pattern.overlay);
            let (ground, over) = b
                .cell_patterns(ground, overlay)
                .ok_or_else(|| bad("unknown cell pattern"))?;
            let resolve = |tile: TileRef| {
                terrain
                    .tile(&b.atlas, tile.id())
                    .map(|bytes| (tile, bytes))
                    .ok_or_else(|| bad("missing animated battlefield tile"))
            };
            let overlay = pattern.overlay_tile(assets, i, over[i]);
            let overlay = match overlay.id() {
                // The Mercenary's direct marker can read the last radar tile.
                terrain::OWNER_MARKER_RADAR_TILE => {
                    let bytes = terrain
                        .marker_radar()
                        .ok_or_else(|| bad("missing owner marker radar tile"))?;
                    Some((overlay, bytes))
                }
                1785 if terrain.dust_image_absent() => None,
                _ => Some(resolve(overlay)?),
            };
            let ground = resolve(ground[i])?;
            for wy in tile_y.max(top_edge)..(tile_y + 8).min(bottom) {
                let y = wy - top_edge;
                for wx in tile_x.max(left)..(tile_x + 8).min(right) {
                    let x = wx - left;
                    let (tx, ty) = (wx - tile_x, wy - tile_y);
                    let a = overlay.and_then(|tile| terrain_pixel(tile, tx, ty));
                    let g = terrain_pixel(ground, tx, ty);
                    p.raster.put(x, y, palette[top(a, g)]);
                    p.priority[y * width + x] =
                        a.is_some_and(|(high, _)| high) || g.is_some_and(|(high, _)| high);
                }
            }
        }
    }
    Ok(p)
}

/// Read an already-resolved tile without consulting the atlas.
///
/// - `layer` The tile attributes and its complete pixel data.
/// - `x` The horizontal coordinate within the tile.
/// - `y` The vertical coordinate within the tile.
///
/// Returns the color index and priority for an opaque pixel.
fn terrain_pixel(layer: (TileRef, &[u8; TILE_BYTES]), x: usize, y: usize) -> Option<(bool, usize)> {
    let (tile, pixels) = layer;
    let x = if tile.flip_x() { 7 - x } else { x };
    let y = if tile.flip_y() { 7 - y } else { y };
    let pair = pixels[y * 4 + x / 2];
    let index = if x.is_multiple_of(2) {
        pair >> 4
    } else {
        pair & 15
    };
    (index != 0).then_some((
        tile.priority(),
        usize::from(tile.palette()) * 16 + usize::from(index),
    ))
}

#[cfg(test)]
mod terrain_sampling_tests;

#[cfg(test)]
mod ceremony_tests {
    use super::*;
    use crate::{
        campaign::{CampaignEnding, ResultPhase},
        mission::{
            BuildingKind, Cell, HealthRatio, House, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        world::{economy::MissionOutcome, scheduler::MissionSimulation, scripts::GameRandom},
    };

    #[test]
    fn observed_and_direct_rendering_agree_for_a_generated_victory_ceremony() {
        let assets = crate::test_fixtures::mission_return_assets();
        let owner = House::Atreides;
        let mut mission = MissionDefinition::from_assets(&assets, owner, 2).unwrap();
        mission
            .setup
            .retain(|event| matches!(event, Setup::Map(_) | Setup::House(_)));
        mission.conditions.ending_flags = 1;
        mission.conditions.victory_flags = 1;
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(9).unwrap(),
            cell: Cell { x: 24, y: 26 },
            mode: StructureMode::FindOrCreate {
                scenario_id: 7,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let camera = Camera::new(&world);
        let navigation = navigation::Navigation::new(camera.initial_cursor(&world));
        let mut control = Control::default();
        let mut simulation =
            MissionSimulation::new(world, GameRandom::new([17, 77, 189]), 0, u64::MAX);
        let viewport = camera.viewport();
        for tick in 1..=600 {
            simulation.advance(&assets, tick, viewport);
            if simulation.outcome() != MissionOutcome::Running {
                break;
            }
        }
        assert_eq!(simulation.outcome(), MissionOutcome::Victory);
        let ending =
            CampaignEnding::begin_at_with_control(&assets, &mut simulation, viewport, &mut control)
                .unwrap();
        let ResultPhase::Ceremony(mut ceremony) = ending.phase else {
            panic!("result must begin with the flag ceremony") // coverage-exclude: This diagnostic runs only when the test fails.
        };
        let flag = ceremony.flag.as_mut().unwrap();
        flag.step();
        flag.step();

        let credits = 283;
        let world = simulation.world();
        let direct = result_ceremony(&assets, world, camera, credits, &ceremony).unwrap();
        let running =
            battlefield_with_navigation(&assets, world, camera, &control, &navigation, credits)
                .unwrap();
        assert_eq!(
            (direct.width, direct.height),
            (running.width, running.height)
        );
        assert_ne!(direct.rgba, running.rgba);
        let mut timeline = SpriteTimeline::default();
        observe_ceremony(
            &assets,
            world,
            camera,
            credits,
            &ceremony,
            &mut timeline,
            23,
        );
        assert!(timeline.has_observed(23));
        let retained = result_ceremony_observed(
            &assets,
            world,
            camera,
            credits,
            &ceremony,
            Some((&mut timeline, 23)),
        )
        .unwrap();
        assert!(direct == retained);
        assert!(terrain_frame(&assets, world, Camera { x: -1, ..camera }).is_err());
    }
}
