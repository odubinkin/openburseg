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

/// Projection using logical 8-subunit pixels and the original piece attributes.
pub(super) struct Painter<'a> {
    /// The loaded game assets and tables used for this operation.
    pub(super) assets: &'a GameAssets,
    /// The destination or source pixel buffer.
    pub(super) raster: Raster,
    /// The phases stored for this painter.
    pub(super) phases: [Option<usize>; 2],
}
impl Painter<'_> {
    /// Record the original descriptor order in the Classic tile list.
    ///
    /// - `descriptors` World sprites to project.
    /// - `order` Reusable ordering state.
    /// - `pass` Sprite projection state.
    /// - `view` Optional viewport for visibility checks.
    pub(super) fn paint_descriptors(
        &mut self,
        descriptors: &[WorldDescriptor<'_>],
        order: &mut DescriptorOrder<projection::DescriptorId>,
        pass: &mut SpritePass,
        view: Option<view::View>,
    ) {
        let list = self.raster.record(&self.assets.battlefield.atlas.palette);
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
        for (i, (d, p, xy)) in pieces.into_iter().enumerate().rev() {
            if i + 1 == position {
                if let Some(outline) = outline.take() {
                    list.radar = Some((list.sprites.len(), outline));
                }
            }
            let phases = if d.screen_space {
                [None; 2]
            } else {
                self.phases
            };
            list.piece(p, xy, |id| {
                d.graphic
                    .as_deref()
                    .and_then(|g| g.tile(id))
                    .or_else(|| atlas.animated_tile(id, phases))
            });
        }
        if let Some(outline) = outline {
            list.radar = Some((list.sprites.len(), outline));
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
    Ok(Painter {
        assets,
        raster: terrain.raster(assets)?,
        phases: terrain.phases(),
    })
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
        assert_ne!(direct.picture, running.picture);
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
