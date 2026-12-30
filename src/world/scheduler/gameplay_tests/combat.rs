use super::*;

/// Real UNIT scripts must acquire targets and exchange fire without input.
/// Keep both bases outside the engagement so victory cannot mask a stall.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_autonomous_combat() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    for (owner, x, y) in [(House::Atreides, 20, 20), (House::Harkonnen, 40, 40)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(9).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: 9,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    for (owner, x, heading) in [(House::Atreides, 27, 64), (House::Harkonnen, 30, 192)] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(9).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell { x, y: 28 },
            heading: Heading::from_byte(heading),
            order: Order::AreaGuard,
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
    for y in 22..38 {
        for x in 22..38 {
            let tile = world.map.at_mut(Cell { x, y });
            if tile.building.is_none() {
                tile.ground = 127;
                tile.overlay = 0;
                tile.revealed = true;
            }
        }
    }
    let ids = world
        .units()
        .iter()
        .map(|u| (u.id, u.health))
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 2);
    let viewport = Viewport {
        origin: Cell { x: 24, y: 25 },
    };
    let mut sim = MissionSimulation::new(world, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    let mut fired = [false; 2];
    let mut damaged = false;
    let mut visible_impact = false;
    for tick in 1..=3000 {
        let p = sim.advance(&assets, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        let w = sim.world();
        for u in w
            .units()
            .iter()
            .filter(|u| u.allocated() && matches!(u.kind.id(), 18..=24))
        {
            if u.owner == House::Atreides {
                fired[0] = true;
            }
            if u.owner == House::Harkonnen {
                fired[1] = true;
            }
        }
        damaged |= ids
            .iter()
            .any(|&(id, hp)| w.unit(id).is_none_or(|u| u.health < hp));
        visible_impact |= !w.map.sprite_animations().is_empty();
        if fired == [true, true]
            && damaged
            && visible_impact
            && ids.iter().any(|&(id, _)| w.unit(id).is_none())
        {
            assert!(w.combat_statistics.unit_losses + w.combat_statistics.unit_kills > 0);
            eprintln!("Autonomous battle reached final unit release at tick {tick}");
            return;
        }
    }
    // coverage-exclude-start: These diagnostics run only when the gameplay test fails.
    assert_eq!(fired, [true, true], "both stock UNIT programs must fire");
    assert!(damaged, "projectiles must cause real damage");
    assert!(visible_impact, "combat must generate live sprite effects");
    panic!("autonomous battle did not reach final unit release");
    // coverage-exclude-end
}

/// The same field removal transition must invalidate live pursuit and
/// defensive references without making a suspended identity unallocated.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_combat_target_lifecycle_reacquires_after_suspension() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::world::{traversal::Target, UnitLocation};
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let own = House::Atreides;
    let foe = House::Harkonnen;
    let mut mission = MissionDefinition::from_assets(&assets, own, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    for (owner, kind, x, y) in [(own, 9, 20, 20), (own, 15, 26, 26), (foe, 9, 40, 40)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    for (owner, kind, x, y, heading) in [
        (own, 9, 27, 28, 64),
        (foe, 9, 30, 28, 192),
        (foe, 9, 31, 28, 192),
        (own, 16, 23, 27, 64),
    ] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell { x, y },
            heading: Heading::from_byte(heading),
            order: Order::AreaGuard,
        }));
    }
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    for y in 22..38 {
        for x in 22..38 {
            let tile = w.map.at_mut(Cell { x, y });
            if tile.building.is_none() {
                tile.ground = 127;
                tile.overlay = 0;
                tile.revealed = true;
            }
        }
    }
    let actor = w.units()[0].id;
    let lost = w.units()[1].id;
    let next = w.units()[2].id;
    let harvester = w.units()[3].id;
    let turret = w.buildings().iter().find(|b| b.kind.id() == 15).unwrap().id;
    for id in [lost, next] {
        w.observe_ground_contact(&assets, id, own).unwrap();
    }
    for id in [actor, harvester] {
        let u = w.unit_mut(id).unwrap();
        u.attack_target = Some(Target::Unit(lost));
        u.movement_target = Some(Target::Unit(lost));
    }
    w.buildings[turret.0].construction.turret_target = Some(Target::Unit(lost));
    w.suspend_payload(&assets, lost, UnitLocation::Reserve)
        .unwrap();
    assert_eq!(w.unit(actor).unwrap().attack_target, None);
    assert_eq!(w.unit(actor).unwrap().movement_target, None);
    assert_eq!(w.unit(harvester).unwrap().movement_target, None);
    assert_eq!(
        w.unit(harvester).unwrap().attack_target,
        Some(Target::Unit(lost))
    );
    assert_eq!(w.building(turret).unwrap().construction.turret_target, None);
    assert!(w.script_target_exists(Target::Unit(lost)));
    assert!(!w.valid_target(Target::Unit(lost)));
    assert_eq!(w.map.at(Cell { x: 30, y: 28 }).unit, None);
    let viewport = Viewport {
        origin: Cell { x: 24, y: 25 },
    };
    let mut sim = MissionSimulation::new(w, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    let mut acquired = false;
    let mut fired = false;
    for tick in 1..=1000 {
        let p = sim.advance(&assets, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        let w = sim.world();
        acquired |= w
            .unit(actor)
            .is_some_and(|u| u.attack_target == Some(Target::Unit(next)));
        fired |= w
            .units()
            .iter()
            .any(|u| u.allocated() && u.owner == own && matches!(u.kind.id(), 18..=24));
        if acquired && fired {
            break;
        }
    }
    assert!(
        acquired && fired,
        "stock scripts must reacquire and fire after suspension" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    );
}

/// A formed stock TEAM chooses a target and issues attack orders.
/// FIELD actors and BUILD defenders then operate through the same scheduler.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_team_assault() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        TeamSpawn, UnitSpawn,
    };
    use crate::world::traversal::Target;
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let selected = House::Atreides;
    let enemy = House::Harkonnen;
    let mut mission = MissionDefinition::from_assets(&assets, selected, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    for (owner, kind, x, y) in [
        (selected, 9, 23, 28),
        (selected, 15, 26, 28),
        (selected, 9, 20, 20),
        (enemy, 9, 40, 40),
    ] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    for (owner, x, y, heading) in [(selected, 19, 20, 64)] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(9).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell { x, y },
            heading: Heading::from_byte(heading),
            order: Order::Guard,
        }));
    }
    mission.setup.push(Setup::Team(TeamSpawn {
        owner: enemy,
        script_entry: 3,
        movement_class: assets.catalog.fields[9].movement_class as u8,
        min_members: 1,
        max_members: 2,
    }));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    for y in 19..39 {
        for x in 18..39 {
            let t = w.map.at_mut(Cell { x, y });
            if t.building.is_none() {
                t.ground = 127;
            }
            t.overlay = 0;
            t.revealed = true;
        }
    }
    // Form the team directly because recruitment searches the opposite
    // relation group. Exercise the attack through the TEAM, UNIT and BUILD
    // scripts loaded from the local asset pack.
    let mut creation_rng = GameRandom::new([147, 91, 130]);
    for cell in [Cell { x: 32, y: 28 }, Cell { x: 33, y: 30 }] {
        let heading = Heading::from_byte(192);
        let id = w
            .create_transport_actor(
                &assets,
                enemy,
                FieldKind::from_id(9).unwrap(),
                crate::world::UnitLocation::Reserve,
                heading,
                &mut creation_rng,
            )
            .unwrap()
            .unwrap();
        assert!(w.deploy_payload(&assets, id, cell, heading).unwrap());
        assert!(!w.unit(id).unwrap().scenario_linked);
        w.attach_team(TeamId(0), id).unwrap();
    }
    let defenders = w
        .buildings()
        .iter()
        .filter(|b| b.owner == selected)
        .map(|b| (b.id, b.health))
        .collect::<Vec<_>>();
    let turret = defenders[1].0;
    let attackers = w
        .units()
        .iter()
        .filter(|u| u.owner == enemy)
        .map(|u| u.id)
        .collect::<Vec<_>>();
    let viewport = Viewport {
        origin: Cell { x: 24, y: 25 },
    };
    let mut sim = MissionSimulation::new(w, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    let mut has_members = false;
    let mut acquired = false;
    let mut assigned = false;
    let mut shot = false;
    let mut returned_fire = false;
    let mut damaged = false;
    for tick in 1..=8000 {
        let progress = sim.advance(&assets, tick, viewport);
        assert!(
            matches!(progress, Progress::Completed(_)),
            "tick {tick}: {progress:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        let w = sim.world();
        let team = w.team_state(TeamId(0)).unwrap();
        has_members |= !team.members().is_empty();
        acquired |= matches!(team.target, Some(Target::Building(_)));
        assigned |= team.members().iter().any(|&id| {
            w.unit(id)
                .is_some_and(|u| matches!(u.attack_target, Some(Target::Building(_))))
        });
        for u in w
            .units()
            .iter()
            .filter(|u| u.allocated() && matches!(u.kind.id(), 18..=24))
        {
            shot |= matches!(u.combat.source, Some(Target::Unit(id)) if attackers.contains(&id))
                && assigned;
            returned_fire |= u.combat.source == Some(Target::Building(turret));
        }
        damaged |= defenders
            .iter()
            .any(|&(id, hp)| w.building(id).is_none_or(|b| b.health < hp));
        if has_members && acquired && assigned && shot && returned_fire && damaged {
            assert!(w.houses[selected.id()].attacked);
            assert!(w.houses[selected.id()].attack_warning > 0);
            assert!(w
                .sound_cues
                .contains(&crate::audio::dispatch::Cue::Voice(48)));
            eprintln!(
                "Stock TEAM assault and BUILD return fire reached building damage at tick {tick}"
            );
            return;
        }
    }
    panic!("TEAM assault timeout: members={has_members} target={acquired} assigned={assigned} fired={shot} defense={returned_fire} damage={damaged}; team={:?}", sim.world().team_state(TeamId(0)));
    // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_unit_effect_devastator_stock_script_lifecycle() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::world::control::{Control, Input, InputResult, Selection};
    let a = GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
    let house = House::Harkonnen;
    let mut m = MissionDefinition::from_assets(&a, house, 9).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    m.conditions.ending_flags = 0;
    for (owner, x, y) in [(house, 18, 18), (House::Atreides, 43, 43)] {
        m.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(9).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: 0,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    let cell = Cell { x: 28, y: 28 };
    m.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(11).unwrap(),
        health: HealthRatio::from_raw(256),
        cell,
        heading: Heading::from_byte(0),
        order: Order::Guard,
    }));
    let mut world =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    for y in 24..33 {
        for x in 24..33 {
            let tile = world.map.at_mut(Cell { x, y });
            tile.ground = 127;
            tile.overlay = 0;
            tile.revealed = true;
        }
    }
    for h in &mut world.houses {
        h.active = false;
    }
    let id = world.units()[0].id;
    let viewport = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let sim = MissionSimulation::new(world, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    for action in ["expiry", "reselect-cancel", "move-cancel", "B"] {
        let mut sim = sim.clone();
        let mut control = Control::default();
        let click = |sim: &mut MissionSimulation, control: &mut Control, c| {
            assert_eq!(
                sim.apply_input(&a, control, Input::A(c), viewport),
                Ok(InputResult::Changed)
            );
        };
        click(&mut sim, &mut control, cell);
        assert_eq!(control.selection, Some(Selection::Unit(id)));
        click(&mut sim, &mut control, cell);
        let effect = sim.world().unit(id).unwrap().combat.effect;
        assert!(effect.armed());
        assert_eq!(effect.remaining(), 255);
        assert_eq!(effect.display_countdown(), 8);
        assert_eq!(sim.world().unit(id).unwrap().order, Order::AreaGuard);
        assert_eq!(control.selection, None);
        if action != "expiry" {
            click(&mut sim, &mut control, cell);
            assert_eq!(control.selection, Some(Selection::Unit(id)));
            match action {
                "reselect-cancel" => click(&mut sim, &mut control, cell),
                "move-cancel" => click(&mut sim, &mut control, Cell { x: 29, y: 28 }),
                "B" => {
                    assert_eq!(
                        sim.apply_input(&a, &mut control, Input::B, viewport),
                        Ok(InputResult::Changed)
                    );
                    assert_eq!(control.selection, Some(Selection::Unit(id)));
                }
                _ => unreachable!(), // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            }
            let effect = sim.world().unit(id).unwrap().combat.effect;
            assert_eq!(effect.armed(), action == "B");
            assert_eq!(effect.remaining(), 0);
            assert!(effect.visible());
        }
        let expiry = if action == "B" { 1 } else { 255 };
        let should_die = matches!(action, "expiry" | "B");
        let mut blast = false;
        let mut release = None;
        for tick in 1..=expiry + 100 {
            let progress = sim.advance(&a, tick, viewport);
            assert!(
                matches!(progress, Progress::Completed(_)),
                "{action} {tick}: {progress:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
            blast |= sim.world().impact_cues.iter().any(|c| c.effect == 11);
            if tick < expiry && should_die {
                let u = sim.world().unit(id).unwrap();
                assert!(u.combat.effect.armed());
                assert_eq!(u.combat.effect.remaining(), (255 - tick) as u8);
                assert_eq!(u.combat.effect.visible(), tick % 9 != 0);
            }
            if should_die && tick == expiry {
                let u = sim.world().unit(id).unwrap();
                assert_eq!(u.order, Order::Hunt, "source numeric death order 10");
                assert!(!u.combat.effect.armed());
            }
            if sim.world().unit(id).is_none() {
                release = Some(tick);
                break;
            }
        }
        assert_eq!(
            release.is_some(),
            should_die,
            "{action} release {release:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        assert_eq!(blast, should_die, "{action} actual UNIT.EMC blast");
        if should_die {
            assert_eq!(sim.world().combat_statistics.unit_losses, 1);
        }
        eprintln!("Devastator {action}: release {release:?}, blast {blast}");
    }
}

#[test]
fn native_field_effect_clock_follows_live_sprite_visits() {
    use crate::{
        mission::{Cell, FieldKind, Heading, HealthRatio, Order, UnitSpawn},
        presentation::live::{
            navigation::Navigation, projection::DescriptorId, Camera, MissionFrames,
        },
        world::{combat::effect::EffectPurpose, control::Control, map::MissionSprite},
    };
    let mut assets = crate::test_fixtures::assets();
    // Keep the test above the visible piece budget with multi-piece bodies.
    for frame in &mut assets.battlefield.sprites.tanks {
        let center = frame.pieces[0];
        frame.source_header = 3;
        frame.pieces.extend(
            [(8, 0), (0, 8), (8, 8)].map(|(x, y)| crate::battlefield::sprites::SpritePiece {
                x,
                y,
                ..center
            }),
        );
    }
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let cells: Vec<_> = (20..27)
        .flat_map(|y| (20..30).map(move |x| Cell { x, y }))
        .collect();
    let spawn = |kind, cell| {
        Setup::Unit(UnitSpawn {
            owner: house,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell,
            heading: Heading::from_byte(0),
            order: Order::Guard,
        })
    };
    mission
        .setup
        .extend(cells.iter().map(|&cell| spawn(9, cell)));
    mission
        .setup
        .extend(cells.iter().take(11).map(|&cell| spawn(0, cell)));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.hide_shroud = true;
    world.set_radar_enabled(true);
    let camera = Camera { x: 640, y: 640 };
    let nav = Navigation::new((100, 80));
    let control = Control::default();
    let bodies: Vec<_> = world
        .map
        .sprite_order()
        .iter()
        .map(|sprite| {
            let MissionSprite::Body(id) = *sprite else {
                panic!("expected a body in the generated field sprite list"); // coverage-exclude: This diagnostic runs only when the fixture contract fails.
            };
            id
        })
        .collect();
    assert!(bodies.len() >= 80);
    let first = bodies[0];
    let last = *bodies
        .iter()
        .rev()
        .find(|&&id| {
            let (x, y) = camera.screen(world.unit(id).unwrap().script_position());
            (24..216).contains(&x) && (24..192).contains(&y)
        })
        .unwrap();
    for id in [first, last] {
        world
            .unit_mut(id)
            .unwrap()
            .combat
            .effect
            .start(EffectPurpose::TargetFeedback, 24, 7, 36);
    }
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut frames = MissionFrames::default();
    let observe = |sim: &mut MissionSimulation, frames: &mut MissionFrames| {
        assert!(sim.sound_tick_projected(&assets, |world, credits, tick| {
            frames.prepare_observed_battlefield(
                &assets, world, camera, &control, &nav, credits, tick,
            );
        }));
    };
    observe(&mut sim, &mut frames);
    let crowded = frames.prepared().unwrap().pieces();
    assert!(crowded.len() > 80);
    assert!(crowded
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(first)));
    assert!(crowded.iter().any(|p| p.id == DescriptorId::UnitBody(last)));
    assert_eq!(
        sim.world
            .unit(first)
            .unwrap()
            .combat
            .effect
            .display_countdown(),
        6
    );
    assert_eq!(
        sim.world
            .unit(last)
            .unwrap()
            .combat
            .effect
            .display_countdown(),
        6
    );

    // Remove preceding bodies from display. Repaint, same-tick
    // preparation, and the hidden first body must not consume pulses.
    for id in bodies.into_iter().filter(|&id| id != last) {
        sim.world.unit_mut(id).unwrap().combat.body_hidden = true;
    }
    observe(&mut sim, &mut frames);
    let tick = sim.display_tick();
    frames.prepare_observed_battlefield(
        &assets,
        &mut sim.world,
        camera,
        &control,
        &nav,
        1000,
        tick,
    );
    frames.publish_prepared(&assets, sim.world(), 1000);
    let visible = frames.raster(&assets).unwrap();
    assert_eq!(visible, frames.raster(&assets).unwrap());
    assert_eq!(
        sim.world
            .unit(last)
            .unwrap()
            .combat
            .effect
            .display_countdown(),
        5
    );
    for _ in 0..6 {
        observe(&mut sim, &mut frames);
    }
    frames.publish_prepared(&assets, sim.world(), 1000);
    let hidden = frames.raster(&assets).unwrap();
    assert_ne!(visible, hidden);
    assert!(!frames
        .published()
        .unwrap()
        .pieces()
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(last)));
    let first = sim.world.unit(first).unwrap().combat.effect;
    let last = sim.world.unit(last).unwrap().combat.effect;
    assert_eq!(first.display_countdown(), 6);
    assert_eq!(last.display_countdown(), 7);
    assert_eq!(last.remaining(), 24); // Display has not serviced FIELD duration.
}

#[test]
fn native_unit_effect_linked_confirmation_and_target_feedback() {
    use crate::audio::dispatch::Cue;
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::presentation::live::{render::render_battlefield, Camera};
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        traversal::Target,
        UnitLocation,
    };
    let a = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut m = MissionDefinition::from_assets(&a, house, 5).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    m.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(13).unwrap(),
        cell: Cell { x: 20, y: 20 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 0,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let target_cell = Cell { x: 30, y: 28 };
    for (owner, kind, cell) in [
        (house, 7, Cell { x: 28, y: 28 }),
        (house, 0, Cell { x: 27, y: 27 }),
        (House::Harkonnen, 9, target_cell),
    ] {
        m.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell,
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
    }
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    for y in 24..33 {
        for x in 24..33 {
            let tile = w.map.at_mut(Cell { x, y });
            tile.ground = 127;
            tile.overlay = 0;
            tile.revealed = true;
        }
    }
    let actor = w.units().iter().find(|u| u.kind.id() == 7).unwrap().id;
    let carrier = w.units().iter().find(|u| u.kind.id() == 0).unwrap().id;
    let target = w.units().iter().find(|u| u.kind.id() == 9).unwrap().id;
    let repair = w.buildings()[0].id;
    assert_eq!(w.unit(target).unwrap().cell(), Some(target_cell));
    // Materialize the controlled fixture's target in the visible cell;
    // the initial scenario map can retain a pre-existing field occupant.
    w.map.at_mut(target_cell).unit = Some(target);
    w.units[actor.0].transport.link = Some(Target::Unit(carrier));
    w.units[carrier.0].attack_target = Some(Target::Building(repair));
    let prior = w.unit(actor).unwrap().clone();
    let mut control = Control {
        selection: Some(Selection::Unit(actor)),
        ..Default::default()
    };
    let mut rng = GameRandom::new([147, 91, 130]);
    let viewport = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    w.sound_cues.clear();
    assert_eq!(
        control.apply_with_panel_entry(&a, &mut w, &mut rng, Input::A(target_cell), viewport, true),
        Ok(InputResult::Changed)
    );
    assert_eq!(w.unit(actor).unwrap(), &prior);
    assert_eq!(control.selection, None);
    assert_eq!(w.sound_cues, vec![Cue::Effect(36), Cue::Effect(18)]);
    assert_eq!(w.unit(target).unwrap().combat.effect.remaining(), 24);
    assert!(w.unit(target).unwrap().combat.effect.targeted());
    let camera = Camera {
        x: 24 * 32,
        y: 24 * 32,
    };
    let raster = |world: &World| {
        render_battlefield(
            &a,
            world,
            camera,
            &Control::default(),
            (-1, -1),
            0,
            None,
            None,
            None,
        )
        .unwrap()
    };
    let before = raster(&w);
    w.advance_field_effect_display(7);
    assert!(!w.unit(target).unwrap().combat.effect.visible());
    let hidden = raster(&w);
    let mut absent = w.clone();
    absent.units[target.0].location = UnitLocation::Reserve;
    assert_ne!(before, hidden);
    assert_eq!(hidden, raster(&absent));
    w.tick_target_effect(target, 7);
    assert_eq!(w.unit(target).unwrap().combat.effect.remaining(), 17);
    w.advance_field_effect_display(1);
    assert!(w.unit(target).unwrap().combat.effect.visible());
    w.tick_target_effect(target, 17);
    assert!(!w.unit(target).unwrap().combat.effect.targeted());
    // With the facility link gone, the same command now reaches attack assignment.
    w.units[actor.0].transport.link = None;
    control.selection = Some(Selection::Unit(actor));
    w.sound_cues.clear();
    assert_eq!(
        control.apply_with_panel_entry(&a, &mut w, &mut rng, Input::A(target_cell), viewport, true),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        w.unit(actor).unwrap().attack_target,
        Some(Target::Unit(target))
    );
    assert_eq!(w.sound_cues, vec![Cue::Effect(36), Cue::Effect(18)]);
}
