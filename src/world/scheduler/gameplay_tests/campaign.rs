use super::*;

#[test]
fn ceremony_releases_only_eligible_offscreen_aircraft() {
    use crate::mission::{Cell, FieldKind, Heading, HealthRatio, Order, UnitSpawn};
    use crate::world::UnitLocation;

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|record| matches!(record, Setup::Map(_) | Setup::House(_)));
    // provenance: Authored mission setup places actors on both sides of the viewport.
    for (kind, x, y) in [
        (1, 43, 28),  // Offscreen Ornithopter.
        (1, 44, 28),  // Offscreen, but the encoding gate is clear.
        (0, 45, 28),  // Empty offscreen Carryall.
        (0, 46, 28),  // Offscreen Carryall with cargo.
        (1, 24, 24),  // Visible Ornithopter.
        (26, 47, 28), // The Frigate is not in the two cleanup classes.
        (7, 46, 29),  // Cargo assigned to the fourth aircraft.
    ] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner: house,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell { x, y },
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
    }
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let ids: Vec<_> = world.units().iter().map(|unit| unit.id).collect();
    world.unit_mut(ids[1]).unwrap().combat.target_disabled = true;
    world.unit_mut(ids[3]).unwrap().transport.cargo.push(ids[6]);
    world.unit_mut(ids[6]).unwrap().location = UnitLocation::InCarrier(ids[3]);
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let viewport = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    assert!(sim.begin_result_ceremony(&assets, viewport).unwrap());
    assert!(!sim.world().radar_enabled);
    assert_eq!(
        ids.into_iter()
            .map(|id| sim.world().unit(id).is_some())
            .collect::<Vec<_>>(),
        [false, true, false, true, true, true, true],
    );
    assert!(!sim.begin_result_ceremony(&assets, viewport).unwrap());
    assert!(!sim.world().radar_enabled);
}

/// Actual graphical host mission and random stream, without a synthetic
/// battlefield or a preloaded harvester. Only victory is suppressed so
/// that a complete cargo cycle can be observed.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_atreides_first_mission_return() {
    use crate::mission::{BuildingKind, Cell};
    use crate::presentation::live::Camera;
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        UnitLocation,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let h = House::Atreides;
    let mut world = World::from_assets(&assets, h, 1).unwrap();
    world.mission.conditions.ending_flags = 0;
    let (yard, origin) = world
        .buildings()
        .iter()
        .find(|b| b.owner == h && b.kind.id() == 8)
        .map(|b| (b.id, b.origin))
        .unwrap();
    let camera = Camera::new(&world);
    let viewport = camera.viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    sim.enable_sound(Preferences::default());
    let mut control = Control::default();
    let mut tick = 0;
    for k in [9, 12] {
        assert!(!sim
            .world()
            .buildings()
            .iter()
            .any(|b| b.owner == h && b.kind.id() == usize::from(k)));
        let expected = if control.selection == Some(Selection::Building(yard)) {
            InputResult::Panel
        } else {
            InputResult::Changed
        };
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
            Ok(expected)
        );
        if control.panel.is_none() {
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
                Ok(InputResult::Panel)
            );
        }
        let kind = BuildingKind::from_id(k).unwrap();
        let site = (0..4096)
            .map(|i| Cell::new((i % 64) as u8, (i / 64) as u8).unwrap())
            .find(|&c| sim.world().placement(&assets, h, kind, c).valid)
            .unwrap();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::Product(k as i16), viewport),
            Ok(InputResult::Changed)
        );
        let limit = tick + 12000;
        while control.ready_placement(sim.world()).is_none() && tick < limit {
            tick += 1;
            assert!(sim.sound_tick(&assets, 1));
            let p = sim.advance(&assets, tick, viewport);
            assert!(
                matches!(p, Progress::Completed(_)),
                "build {k} tick {tick}: {p:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
            sim.take_sound_commands();
        }
        assert_eq!(control.ready_placement(sim.world()), Some((yard, kind)));
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(site), viewport),
            Ok(InputResult::Changed)
        );
        eprintln!("placed {k} at {site:?}, tick {tick}");
    }
    let refinery = sim
        .world()
        .buildings()
        .iter()
        .find(|b| b.owner == h && b.kind.id() == 12)
        .unwrap()
        .id;
    let mut full = None;
    let mut entered = false;
    let mut carried = false;
    let mut ground_steps = 0;
    let mut last_full_cell = None;
    let mut unloaded = false;
    let mut commanded = false;
    while tick < 16000 {
        tick += 1;
        assert!(sim.sound_tick(&assets, 1));
        let p = sim.advance(&assets, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        sim.take_sound_commands();
        let w = sim.world();
        let u = w
            .units()
            .iter()
            .find(|u| u.owner == h && u.kind.id() == 16 && u.alive())
            .expect("the refinery keeps its delivered harvester throughout the test");
        if u.spice.load == 100 && full.is_none() && u.position().is_some() {
            full = Some((u.id, w.spice_income[0], tick));
            eprintln!("full stock harvester at tick {tick}");
        }
        if let Some((id, before, filled_at)) = full.filter(|&(id, _, _)| u.id == id) {
            carried |= matches!(u.location, UnitLocation::InCarrier(_));
            if !entered {
                if let Some(cell) = u.cell() {
                    ground_steps += usize::from(last_full_cell.is_some_and(|old| old != cell));
                    last_full_cell = Some(cell);
                }
            }
            if !entered && u.location == UnitLocation::InBuilding(refinery) {
                assert_eq!(u.spice.load, 100);
                assert_eq!(w.building(refinery).unwrap().access.occupant, Some(id));
                entered = true;
                eprintln!("full stock harvester returned on tick {tick}");
            }
            if entered && !unloaded && u.position().is_some() {
                assert_eq!(w.spice_income[0] - before, 700);
                assert_eq!(u.spice.load, 0);
                unloaded = true;
                eprintln!("stock harvester released after unloading on tick {tick}");
            }
            if unloaded && u.spice.load > 0 {
                // A reachable refinery may be reached on the ground.
                // The separate blocked-route/blocked-exit regressions
                // require airlift, rather than pinning this stock
                // simulation to the old movement timing.
                assert!(
                    carried || ground_steps > 0,
                    "expected a real return journey" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
                );
                assert!(commanded);
                eprintln!("stock harvester resumed collection on tick {tick}; filled at {filled_at}; carried={carried}, ground steps={ground_steps}");
                return;
            }
        }
        // Exercise a real user order once after first deployment.
        let harvest_order = u
            .cell()
            .filter(|&c| {
                !commanded
                    && u.spice.load < 100
                    && crate::world::control::selectable(&assets, w, c)
                    && w.map.at(c).unit == Some(u.id)
            })
            .and_then(|c| w.map.find_spice(&assets, c, 32).map(|patch| (c, patch)));
        if let Some((c, patch)) = harvest_order {
            control.selection = None;
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::A(c), viewport),
                Ok(InputResult::Changed)
            );
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::A(patch), viewport),
                Ok(InputResult::Changed)
            );
            commanded = true;
            eprintln!("harvest order {c:?} -> {patch:?} at {tick}");
        }
    }
    panic!("stock cycle incomplete: full={full:?}, carried={carried}, entered={entered}, unloaded={unloaded}");
    // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}

fn verify_campaign_continuation(
    assets: &GameAssets,
    sim: &mut MissionSimulation,
    expected_stage: u8,
) -> usize {
    use crate::campaign::{
        BannerTransition, CampaignEnding, ResultPhase, StatisticsProgress, Transition,
    };
    use crate::presentation::campaign as raster;
    let tick = sim.tick();
    let h = sim.world().mission.house;
    let camera = crate::presentation::live::Camera::new(sim.world());
    let radar = sim.world().radar_enabled;
    let elapsed = sim.elapsed_ticks();
    use crate::{
        presentation::live::{navigation::Navigation, projection::DescriptorId, MissionFrames},
        world::{control::Control, map::MissionSprite},
    };
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(
        assets,
        sim.world(),
        camera,
        &Control::default(),
        &Navigation::new(camera.initial_cursor(sim.world())),
        sim.credit().glyphs(),
        sim.display_tick(),
    );
    let mut ending = CampaignEnding::begin_at_with_control(
        assets,
        sim,
        camera.viewport(),
        &mut crate::world::control::Control::default(),
    )
    .unwrap();
    assert!(!sim.world().radar_enabled);
    let mut ceremony_rasters = Vec::new();
    let marker_frame = sim.world().map.building_marker_frame();
    let mut bank_phases = sim.world().map.periodic_tile_phases();
    let mut bank_changes = 0;
    for i in 0..180 {
        let ResultPhase::Ceremony(ceremony) = &ending.phase else {
            panic!("ceremony ended early") // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        };
        assert_eq!(ceremony.remaining, 180 - i);
        if i == 0 || i == 90 {
            ceremony_rasters.push(frames.raster(assets).unwrap());
        }
        let previous = frames.prepared().unwrap().clone();
        let mut observed_tick = false;
        frames.publish_prepared(assets, sim.world(), sim.credit().glyphs());
        let surface = frames.published_terrain().unwrap().clone();
        assert_eq!(surface.marker_frame(), marker_frame);
        assert_eq!(surface.phases(), bank_phases);
        // Input cannot skip the battlefield ceremony. The observer runs
        // before FIELD/BUILD mutate the world, even on the last interval.
        ending
            .step_projected(assets, sim, true, |world, flag, credits, display_tick| {
                observed_tick = true;
                frames.prepare_observed_ceremony(
                    assets,
                    world,
                    camera,
                    credits,
                    flag,
                    display_tick,
                );
                let observed = frames.history().retained_order();
                let world_order: Vec<_> = observed
                    .identities()
                    .iter()
                    .filter_map(|id| match *id {
                        DescriptorId::UnitBody(id) => Some(MissionSprite::Body(id)),
                        DescriptorId::UnitSecondary(id) => Some(MissionSprite::Secondary(id)),
                        DescriptorId::BuildingMarker(id, _) => Some(MissionSprite::Marker(id)),
                        DescriptorId::Effect(id, _) => Some(MissionSprite::Effect(id)),
                        DescriptorId::Flag => Some(MissionSprite::ResultFlag),
                        _ => None,
                    })
                    .collect();
                assert_eq!(world_order, world.map.sprite_order(), "ceremony tick {i}");
                assert_eq!(
                    observed.contains(DescriptorId::Flag),
                    world
                        .map
                        .sprite_publication(MissionSprite::ResultFlag)
                        .is_some()
                );
                assert_eq!(frames.published(), Some(&previous));
                assert_eq!(frames.prepared().unwrap().tick, display_tick);
            })
            .unwrap();
        assert!(observed_tick);
        assert_eq!(frames.published(), Some(&previous));
        assert_eq!(frames.published_terrain(), Some(&surface));
        assert_eq!(sim.world().map.building_marker_frame(), marker_frame);
        let next_banks = sim.world().map.periodic_tile_phases();
        bank_changes += usize::from(next_banks != bank_phases);
        bank_phases = next_banks;
        assert_eq!(sim.tick(), tick);
    }
    assert!(matches!(ending.phase, ResultPhase::Banner(_)));
    assert!(
        bank_changes >= 16,
        "tile banks must continue during the stopped ceremony" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    );
    assert!(matches!(
        ending.banner_transition(),
        Some(BannerTransition::BattlefieldFade { .. })
    ));
    assert_ne!(ceremony_rasters[0], ceremony_rasters[1]);
    let banner = raster::result(assets, &ending).unwrap();
    for _ in 0..200 {
        let blanking = matches!(
            ending.banner_transition(),
            Some(BannerTransition::Blanking { .. })
        );
        if matches!(
            ending.banner_transition(),
            Some(BannerTransition::BattlefieldFade { .. })
        ) {
            assert!(sim
                .world()
                .map
                .sprite_publication(MissionSprite::ResultFlag)
                .is_some());
            assert!(!sim.world().radar_enabled);
        }
        ending
            .step_inner(assets, sim, false, |_, _, _, _| false)
            .unwrap();
        if blanking
            && matches!(
                ending.banner_transition(),
                Some(BannerTransition::Loading(_))
            )
        {
            assert!(sim
                .world()
                .map
                .sprite_publication(MissionSprite::ResultFlag)
                .is_none());
            assert_eq!(sim.world().radar_enabled, radar);
            assert_eq!(ending.report.elapsed_ticks, elapsed as u32 + 180);
        }
    }
    assert!(ending.banner_transition().is_none());
    let banner_end = raster::result(assets, &ending).unwrap();
    assert_ne!(banner, banner_end);
    ending
        .step_inner(assets, sim, true, |_, _, _, _| false)
        .unwrap();
    for _ in 0..24 {
        if ending.banner_transition().is_none() {
            break;
        }
        ending
            .step_inner(assets, sim, true, |_, _, _, _| false)
            .unwrap();
    }
    let ResultPhase::Message(message) = &ending.phase else {
        panic!("missing result message") // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert!(!message.awaiting_ack);
    assert_eq!(message.view.backdrop_stage(), expected_stage);
    assert_eq!(message.view.text.shown, 0);
    let initial_message = raster::result(assets, &ending).unwrap();
    for i in 0..1600 {
        if matches!(&ending.phase, ResultPhase::Message(m) if m.awaiting_ack) {
            break;
        }
        ending
            .step_inner(assets, sim, i % 2 == 0, |_, _, _, _| false)
            .unwrap();
    }
    assert!(matches!(&ending.phase, ResultPhase::Message(m) if m.awaiting_ack));
    assert_ne!(initial_message, raster::result(assets, &ending).unwrap());
    ending
        .step_inner(assets, sim, false, |_, _, _, _| false)
        .unwrap();
    assert!(matches!(&ending.phase, ResultPhase::Message(m) if m.awaiting_ack));
    ending
        .step_inner(assets, sim, true, |_, _, _, _| false)
        .unwrap();
    let mut observations = 0;
    while !matches!(ending.phase, ResultPhase::Statistics(_)) && observations < 24 {
        observations += 1;
        ending
            .step_inner(assets, sim, true, |_, _, _, _| false)
            .unwrap();
    }
    assert!(matches!(ending.phase, ResultPhase::Statistics(_)));
    let stats_initial = raster::result(assets, &ending).unwrap();
    let mut seen_stats = false;
    let mut seen_password = false;
    for i in 0..3000 {
        let ack = match &ending.phase {
            ResultPhase::Statistics(s)
                if s.progress == StatisticsProgress::WaitingForAcknowledgement =>
            {
                if !seen_stats {
                    let image = raster::result(assets, &ending).unwrap();
                    assert_ne!(stats_initial, image);
                    assert_eq!(s.displayed_counts, ending.report.counts.map(Some));
                    seen_stats = true;
                    false
                } else {
                    true
                }
            }
            ResultPhase::Statistics(s) if s.progress == StatisticsProgress::Password => {
                if !seen_password {
                    let image = raster::result(assets, &ending).unwrap();
                    assert!(image
                        .picture
                        .as_ref()
                        .unwrap()
                        .colors
                        .iter()
                        .any(|&c| c != 0));
                    seen_password = true;
                    false
                } else {
                    true
                }
            }
            ResultPhase::Returned(t) => {
                assert_eq!(*t, Transition::Reload(expected_stage));
                assert!(seen_stats);
                assert_eq!(seen_password, ending.report.won);
                assert_eq!(sim.tick(), tick);
                let random = sim.random();
                let prefs = sim.sound().map(|d| d.preferences);
                let mut next = sim.reload_after_result(assets).unwrap();
                assert_eq!(next.world().mission.house, h);
                assert_eq!(next.world().mission.stage, expected_stage);
                let mut expected_random = random;
                let mut reserve_vehicle_count = 0;
                for unit in next.world().units() {
                    if unit.location == crate::world::UnitLocation::Reserve
                        && assets.catalog.fields[unit.kind.id()].movement_class == 1
                    {
                        reserve_vehicle_count += 1;
                        let draw = expected_random.next_byte();
                        assert_eq!(
                            unit.birth_trait,
                            u16::from(draw)
                                < assets.world_rules.vehicle_birth_threshold[unit.owner.id()]
                        );
                    }
                }
                assert_eq!(next.random(), expected_random);
                assert_eq!(next.sound().map(|d| d.preferences), prefs);
                assert_eq!(next.world().combat_statistics, Default::default());
                assert_eq!(next.world().spice_income, [0; 2]);
                assert_eq!(next.tick(), 0);
                assert_eq!(
                    next.outcome(),
                    crate::world::economy::MissionOutcome::Running
                );
                let camera = crate::presentation::live::Camera::new(next.world());
                assert!(matches!(
                    next.advance(assets, 1, camera.viewport()),
                    Progress::Completed(_)
                ));
                eprintln!("campaign acknowledged and stage {expected_stage} loaded after {i} statistics ticks");
                return reserve_vehicle_count;
            }
            _ => false,
        };
        ending
            .step_inner(assets, sim, ack, |_, _, _, _| false)
            .unwrap();
        assert!(sim.world_mut().is_none());
    }
    panic!("campaign transition did not finish"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}

#[test]
fn native_campaign_defeat_repeats_original_scenario() {
    use crate::{
        mission::{FieldKind, Heading},
        presentation::live::Camera,
        world::{
            allocation::FieldPresence, construction::status::Marker, geometry::Position,
            map::MissionSprite,
        },
    };
    let assets = crate::test_fixtures::campaign_retry_assets();
    for h in [House::Harkonnen, House::Atreides, House::Ordos] {
        let mut world = World::from_assets(&assets, h, 1).unwrap();
        let ids: Vec<_> = world
            .buildings()
            .iter()
            .filter(|b| b.owner == h)
            .map(|b| (b.id, b.health))
            .collect();
        assert!(!ids.is_empty());
        world.combat_statistics.score = 150;
        for (id, hp) in ids {
            assert!(world.damage_building(&assets, id, hp).unwrap());
        }
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
        sim.enable_sound(Preferences {
            mode: Default::default(),
            music: false,
            effects: true,
        });
        for tick in 1..=600 {
            let p = sim.advance(&assets, tick, viewport);
            assert!(matches!(p, Progress::Completed(_)), "{h:?} {tick}: {p:?}");
            if sim.outcome() != crate::world::economy::MissionOutcome::Running {
                break;
            }
        }
        assert_eq!(sim.outcome(), crate::world::economy::MissionOutcome::Defeat);
        let report = crate::campaign::MissionReport::capture(&assets.campaign, &sim).unwrap();
        assert_eq!(
            report.score,
            (sim.world().combat_statistics.score as i16 / 10).max(0) as u16
        );

        // The stopped battlefield still contains the opponent's machine,
        // a production marker and the last impact when the ceremony starts.
        let world = &mut sim.world;
        let (yard, owner) = world
            .buildings()
            .iter()
            .find(|b| b.owner != h && b.health != 0)
            .map(|b| (b.id, b.owner))
            .unwrap();
        let cell = world.mission.initial_cells[0];
        let harvester = world
            .create_positioned_ground(
                &assets,
                owner,
                FieldKind::from_id(16).unwrap(),
                cell,
                Heading::from_byte(32),
                FieldPresence::Allocated,
                &mut sim.random,
            )
            .unwrap()
            .unwrap();
        world.show_building_indicator(&assets, yard, Marker::PowerShortage);
        world.emit_impact(&assets, 2, Position::center(cell), 0);
        assert!(world
            .map
            .sprite_order()
            .contains(&MissionSprite::Secondary(harvester)));
        assert!(world
            .map
            .sprite_order()
            .contains(&MissionSprite::Marker(yard)));
        assert!(world
            .map
            .sprite_order()
            .iter()
            .any(|id| matches!(id, MissionSprite::Effect(_))));

        assert_eq!(verify_campaign_continuation(&assets, &mut sim, 1), 2);
    }
}

/// Preserve the stock first-mission ending mask and the actual credit goal.
/// Remove combat from the fixture so harvesting can reach the ending gate;
/// neither the credits displayed by the HUD nor the outcome are injected.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_campaign_harvest_victory_and_reload() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::world::{
        control::{Control, Input, InputResult},
        UnitLocation,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let h = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, h, 1).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (kind, x, y) in [(12, 24, 24), (9, 20, 24), (17, 24, 29)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: h,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell::new(x, y).unwrap(),
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: h,
        kind: FieldKind::from_id(16).unwrap(),
        health: HealthRatio::from_raw(256),
        cell: Cell::new(29, 25).unwrap(),
        heading: Heading::from_byte(64),
        order: Order::Guard,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    for y in 18..38 {
        for x in 18..40 {
            let t = world.map.at_mut(Cell::new(x, y).unwrap());
            if t.building.is_none() {
                t.ground = 127;
                t.overlay = 0;
                t.revealed = true;
            }
        }
    }
    let patch = Cell::new(31, 25).unwrap();
    assert!(world.map.change_spice(&assets, patch, 1));
    assert!(world.map.change_spice(&assets, patch, 1));
    // As in the existing transport regressions, a near-full starting cargo
    // keeps the test short but requires real harvesting, routing and unloading.
    let id = world.units()[0].id;
    world.units[id.0].spice.load = 96;
    world.units[id.0].spice.has_load = true;
    let initial = world.houses[h.id()].credits;
    let goal = world.houses[h.id()].credit_goal;
    assert_eq!(goal, 1000);
    assert_eq!(initial, 990);
    let vp = Viewport {
        origin: Cell::new(23, 21).unwrap(),
    };
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 0, 6]), 0, u64::MAX);
    sim.enable_sound(Preferences::default());
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(
            &assets,
            &mut control,
            Input::A(Cell::new(29, 25).unwrap()),
            vp
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(patch), vp),
        Ok(InputResult::Changed)
    );
    for tick in 1..=10000 {
        let p = sim.advance(&assets, tick, vp);
        assert!(matches!(p, Progress::Completed(_)), "{tick}: {p:?}");
        if sim.outcome() != crate::world::economy::MissionOutcome::Running {
            assert_eq!(
                sim.outcome(),
                crate::world::economy::MissionOutcome::Victory
            );
            assert!(sim.world().spice_income[0] > 0);
            assert!(sim.credit().displayed >= u32::from(goal));
            assert_eq!(
                sim.world().units()[id.0].location,
                UnitLocation::InBuilding(sim.world().buildings()[0].id)
            );
            eprintln!(
                "harvest victory at tick {tick}: displayed credits {}, processed spice income {}",
                sim.credit().displayed,
                sim.world().spice_income[0]
            );
            verify_campaign_continuation(&assets, &mut sim, 2);
            return;
        }
    }
    panic!("harvest did not reach the stock victory gate"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}

#[test]
fn native_campaign_final_victory_does_not_load_tenth_mission() {
    use crate::campaign::{CampaignEnding, ResultPhase, StatisticsProgress, Transition};
    use crate::mission::{BuildingKind, Cell, HealthRatio, StructureMode, StructureSpawn};
    let assets = crate::test_fixtures::assets();
    let h = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, h, 9).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.victory_flags = 1;
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: h,
        kind: BuildingKind::from_id(9).unwrap(),
        cell: Cell::new(24, 24).unwrap(),
        mode: StructureMode::FindOrCreate {
            scenario_id: 9,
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
    let vp = crate::presentation::live::Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    for tick in 1..=600 {
        assert!(matches!(
            sim.advance(&assets, tick, vp),
            Progress::Completed(_)
        ));
        if sim.outcome() != crate::world::economy::MissionOutcome::Running {
            break;
        }
    }
    assert_eq!(
        sim.outcome(),
        crate::world::economy::MissionOutcome::Victory
    );
    let viewport = Viewport {
        origin: sim.world().mission.initial_cells[0],
    };
    let mut ending = CampaignEnding::begin_at_with_control(
        &assets,
        &mut sim,
        viewport,
        &mut crate::world::control::Control::default(),
    )
    .unwrap();
    assert_eq!(ending.report.next_password, None);
    assert_eq!(ending.report.rank, *b"EXPERT          \0");
    for _ in 0..180 {
        ending
            .step_inner(&assets, &mut sim, true, |_, _, _, _| false)
            .unwrap();
    }
    assert!(matches!(ending.phase, ResultPhase::Banner(_)));
    for _ in 0..41 {
        if ending.banner_transition().is_none() {
            break;
        }
        ending
            .step_inner(&assets, &mut sim, false, |_, _, _, _| false)
            .unwrap();
    }
    ending
        .step_inner(&assets, &mut sim, true, |_, _, _, _| false)
        .unwrap();
    let mut observations = 0;
    while ending.banner_transition().is_some() && observations < 24 {
        observations += 1;
        ending
            .step_inner(&assets, &mut sim, true, |_, _, _, _| false)
            .unwrap();
    }
    let ResultPhase::Message(m) = &ending.phase else {
        panic!("missing final victory message") // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(m.view.backdrop_stage(), 10);
    assert!(assets.campaign.briefing.record(h, 10).is_err());
    crate::presentation::campaign::result(&assets, &ending).unwrap();
    for i in 0..1600 {
        if matches!(&ending.phase, ResultPhase::Message(m) if m.awaiting_ack) {
            break;
        }
        ending
            .step_inner(&assets, &mut sim, i % 2 == 0, |_, _, _, _| false)
            .unwrap();
    }
    assert!(matches!(&ending.phase, ResultPhase::Message(m) if m.awaiting_ack));
    ending
        .step_inner(&assets, &mut sim, true, |_, _, _, _| false)
        .unwrap();
    for _ in 0..1000 {
        match &ending.phase {
            ResultPhase::Message(_) => ending
                .step_inner(&assets, &mut sim, false, |_, _, _, _| false)
                .unwrap(),
            ResultPhase::Returned(t) => {
                assert_eq!(*t, Transition::EnterFinale);
                assert!(sim.reload_after_result(&assets).is_err());
                use crate::campaign::finale::{Finale, Origin, Phase};
                let frozen = sim.tick();
                let mut finale = Finale::begin(h, Origin::Victory, 64).unwrap();
                let mut saw_credits = false;
                for _ in 0..6500 {
                    let buttons = match &finale.credits {
                        Some(c) if c.can_exit => 1,
                        _ => 64,
                    };
                    sim.advance_finale(&assets, &mut finale, buttons).unwrap();
                    assert_eq!(sim.tick(), frozen);
                    assert_eq!(sim.world().mission.stage, 9);
                    saw_credits |= finale.phase == Phase::Credits;
                    if finale.phase == Phase::ResetRequested {
                        assert!(saw_credits);
                        assert_eq!(finale.palette, [0; 64]);
                        return;
                    }
                }
                panic!("finale did not request reset"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            }
            ResultPhase::Statistics(s) => {
                assert!(!s.password_visible);
                ending
                    .step_inner(
                        &assets,
                        &mut sim,
                        s.progress == StatisticsProgress::WaitingForAcknowledgement,
                        |_, _, _, _| false,
                    )
                    .unwrap();
            }
            _ => panic!("unexpected result phase"), // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        }
    }
    panic!("final victory did not return"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}
