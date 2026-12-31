use super::*;
use crate::{
    mission::{
        BuildingKind, Cell, Heading, MissionDefinition, Setup, StructureMode, StructureSpawn,
        UnitSpawn,
    },
    world::{geometry::Direction, route::Route},
};

#[test]
fn radial_impact_damages_the_center_without_including_the_next_cell() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let center = Cell { x: 23, y: 26 };
    let next = Cell { x: 24, y: 26 };
    let center_unit = world.map.at(center).unit.unwrap();
    let next_unit = world.map.at(next).unit.unwrap();
    let center_health = world.unit(center_unit).unwrap().health;
    let next_health = world.unit(next_unit).unwrap().health;
    let pos = world.unit(center_unit).unwrap().position().unwrap();
    let mut random = GameRandom::new([19, 141, 58]);
    world
        .impact(&assets, 1, pos, 12, None, &mut random)
        .unwrap();
    assert_eq!(world.unit(center_unit).unwrap().health, center_health - 12);
    assert_eq!(world.unit(next_unit).unwrap().health, next_health);
    assert!(world
        .impact_cues
        .iter()
        .any(|impact| impact.position == pos));
}

#[test]
fn resource_only_bloom_preserves_its_occupant_and_burst_removes_it() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let bloom = Cell { x: 23, y: 26 };
    let nearby = Cell { x: 23, y: 27 };
    let resident = world.map.at(bloom).unit.unwrap();
    world.map.at_mut(bloom).ground = 143;
    world.map.at_mut(bloom).overlay = 0;
    let mut burst = world.clone();
    let mut random = GameRandom::new([19, 141, 58]);
    let saved_random = random;
    assert_eq!(
        world.apply_spice_bloom(
            &assets,
            Cell { x: 64, y: 26 },
            Some(house),
            BloomMode::ResourceOnly,
            &mut random,
        ),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(random, saved_random);
    world
        .apply_spice_bloom(
            &assets,
            bloom,
            Some(house),
            BloomMode::ResourceOnly,
            &mut random,
        )
        .unwrap();
    assert_eq!(world.map.at(bloom).unit, Some(resident));
    assert_eq!(world.map.spice_class(&assets, bloom), 14);
    assert_eq!(world.map.spice_class(&assets, nearby), 8);
    assert!(world.impact_cues.is_empty());

    let mut random = saved_random;
    burst
        .apply_terrain_impact(&assets, Position::center(bloom), &mut random)
        .unwrap();
    assert!(burst.unit(resident).is_none());
    assert_eq!(burst.map.at(bloom).unit, None);
    assert_eq!(burst.map.spice_class(&assets, bloom), 9);
    assert_eq!(burst.map.spice_class(&assets, nearby), 8);
    assert!(burst
        .impact_cues
        .iter()
        .any(|impact| { impact.effect == 19 && impact.position == Position::center(bloom) }));
}

#[test]
fn exterior_wall_impacts_update_retained_state_without_overwriting_the_map() {
    use crate::world::{camera::GridPanState, control::Selection};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let wall = 40;
    let material = (2 << 9) | wall;
    let repaint = (2 << 9) | assets.world_rules.wall_base;
    let resident = world.units()[0].id;
    world.battlefield_cursor_y = Some(material);
    world.battlefield_grid_pan = Some(GridPanState {
        previous_direction: wall as u8,
        slow_remaining: 13,
    });
    world.selection_marker = Some((
        Selection::Unit(resident),
        Position {
            x: i32::from(material),
            y: 17,
        },
    ));
    world.starport.price_timer = material;
    world
        .camera_effects
        .observe_origin((i32::from(material), 17));
    world.camera_effects.request_shake(material);
    world.house_chooser_ticks = material;
    world.combat_statistics.unit_kills = material;
    world.combat_statistics.building_losses = 0xcc73;

    let mut random = GameRandom::new([19, 141, 58]);
    let strength = assets.catalog.buildings[14].stats.max_health;
    // provenance: Authored exterior cell locations exercise impact and overlay cases.
    for (x, y) in [
        (2, 65),
        (3, 65),
        (25, 65),
        (30, 65),
        (43, 65),
        (48, 65),
        (59, 65),
        (63, 66),
    ] {
        let wrapped = Cell::new(x, y % 64).unwrap();
        let tile = world.map.at(wrapped);
        let previous = (tile.ground, tile.overlay);
        let position = Position {
            x: i32::from(x) * 256 + 128,
            y: i32::from(y) * 256 + 128,
        };
        assert_eq!(position.impact_cell(), None);
        world
            .impact(&assets, 1, position, strength, None, &mut random)
            .unwrap();
        let tile = world.map.at(wrapped);
        assert_eq!((tile.ground, tile.overlay), previous);
    }
    assert_eq!(world.battlefield_cursor_y, Some(repaint));
    assert_eq!(
        world.battlefield_grid_pan,
        Some(GridPanState {
            previous_direction: assets.world_rules.wall_base as u8,
            slow_remaining: 0
        })
    );
    assert_eq!(
        world.selection_marker.unwrap().1,
        Position {
            x: i32::from(repaint),
            y: 17
        }
    );
    assert_eq!(world.starport.price_timer, repaint);
    assert_eq!(world.camera_effects.edge_impact_material(), Some(repaint));
    assert_eq!(world.camera_effects.remaining(), Some(repaint));
    assert_eq!(world.house_chooser_ticks, repaint);
    assert_eq!(world.combat_statistics.unit_kills, repaint);
    assert_eq!(world.combat_statistics.building_losses, 0xc800);
}

#[test]
fn exterior_field_tally_impact_preserves_unrelated_owners_and_masks_flags() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let owner = House::Harkonnen;
    let kinds = [0, 1, 2, 3].map(|kind| FieldKind::from_id(kind).unwrap());
    for (kind, count) in kinds.into_iter().zip([0, 40, 99, 17]) {
        world.adjust_field_type_tally(owner, kind, count);
    }
    let other = kinds.map(|kind| world.owned_field_count(House::Atreides, kind));
    let mut random = GameRandom::new([19, 141, 58]);
    let pos = Position {
        x: 24 * 256 + 128,
        y: 64 * 256 + 128,
    };
    world
        .impact(
            &assets,
            1,
            pos,
            assets.catalog.buildings[14].stats.max_health,
            None,
            &mut random,
        )
        .unwrap();
    assert_eq!(
        kinds.map(|kind| world.owned_field_count(owner, kind)),
        [0, usize::from(assets.world_rules.wall_base), 64, 0]
    );
    assert_eq!(
        kinds.map(|kind| world.owned_field_count(House::Atreides, kind)),
        other
    );
}

#[test]
fn native_combat_wall_clear_retains_cached_route_and_suspended_target() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    assets.battlefield.maps[usize::from(mission.map_id) - 1]
        .cells
        .fill(127);
    let wall = Cell { x: 32, y: 32 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(14).unwrap(),
        cell: wall,
        mode: StructureMode::Direct,
    }));
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(7).unwrap(),
        cell: Cell { x: 36, y: 32 },
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(0),
        order: Order::Guard,
    }));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = w.units()[0].id;
    let mut rng = GameRandom::new([147, 91, 130]);
    let minimum = HealthRatio::scaled_fraction(assets.catalog.buildings[14].stats.max_health, 1);
    let mut weak_rng = (0..=u8::MAX)
        .map(|byte| GameRandom::new([byte, 91, 130]))
        .find(|&seed| u16::from(seed.clone().next_byte()) > minimum)
        .unwrap();
    let mut weak = w.clone();
    weak.impact(&assets, 1, Position::center(wall), 1, None, &mut weak_rng)
        .unwrap();
    assert_eq!(weak.map.at(wall).ground, w.map.at(wall).ground);
    let reserve = w
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let target = Some(Target::Cell(wall));
    let path = Route {
        steps: vec![Direction::West, Direction::North],
        cost: 1,
        terminated: true,
    };
    for q in [id, reserve] {
        let u = w.unit_mut(q).unwrap();
        u.attack_target = target;
        u.movement_target = target;
        u.motion.route.install(&path);
    }
    w.impact_inner(
        &assets,
        1,
        Position::center(wall),
        assets.catalog.buildings[14].stats.max_health,
        None,
        &mut rng,
    )
    .unwrap();
    assert_eq!(w.unit(id).unwrap().attack_target, None);
    assert_eq!(w.unit(id).unwrap().movement_target, None);
    assert_eq!(w.unit(reserve).unwrap().attack_target, target);
    assert_eq!(w.unit(reserve).unwrap().movement_target, target);
    for q in [id, reserve] {
        assert_eq!(
            w.unit(q)
                .unwrap()
                .motion
                .route
                .directions()
                .collect::<Vec<_>>(),
            path.steps
        );
    }
}

#[test]
fn failed_constructor_remains_damageable_through_a_build_marker() {
    use crate::audio::dispatch::Cue;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 9).unwrap();
    let owner = House::Harkonnen;
    let kind = BuildingKind::from_id(12).unwrap();
    let rank = world.first_free_admission().unwrap();
    let cell = Cell { x: 34, y: 38 };
    world.initialize_unplaced_admission(rank, owner, kind, 12);
    world.map.at_mut(cell).building = Some(BuildingId(0));
    world.map.clear_registration_target(cell);
    world
        .map
        .restore_registration_target(cell, rank, UnitId(0), None);
    let credits = world.houses[owner.id()].credits;
    world.houses[owner.id()].storage = credits as u32;
    let mut effect = 2;

    world
        .impact_building(&assets, cell, &mut effect, 5, None)
        .unwrap();
    assert_eq!(effect, 15);
    assert_eq!(world.building_marker_health(cell), Some(7));
    assert!(world.houses[owner.id()].attacked);
    assert_eq!(world.combat_statistics.building_kills, 0);

    world
        .damage_registered_building(&assets, cell, 7, None)
        .unwrap();
    assert_eq!(world.building_marker_health(cell), Some(0));
    assert_eq!(world.combat_statistics.building_kills, 1);
    assert!(world
        .sound_cues
        .ends_with(&[Cue::Effect(44), Cue::Voice(21)]));
    let cost = i32::from(assets.catalog.buildings[kind.id()].stats.cost);
    assert_eq!(
        world.houses[owner.id()].credits,
        credits - 75 + cost + cost / 2
    );
    world
        .damage_registered_building(&assets, cell, 7, None)
        .unwrap();
    assert_eq!(world.combat_statistics.building_kills, 1);
}

#[test]
fn retained_terrain_destruction_restarts_build_script_only_after_lethal_damage() {
    use crate::audio::dispatch::Cue;

    let assets = crate::test_fixtures::assets();
    let selected = House::Ordos;
    let mut world = World::from_assets(&assets, selected, 2).unwrap();
    let wall = BuildingKind::from_id(14).unwrap();
    let rank = world.begin_terrain_placement(selected, wall, 46);
    world.release_terrain_admission(rank);
    world.damage_protected = true;
    world
        .damage_retired_structure(&assets, rank, 46, 23)
        .unwrap();
    assert_eq!(world.retained_terrain_health(wall).unwrap().0, 46);
    assert!(world.terrain_admission_mut(wall).script.is_none());

    world.damage_protected = false;
    world
        .damage_retired_structure(&assets, rank, 46, 20)
        .unwrap();
    assert_eq!(world.retained_terrain_health(wall).unwrap().0, 26);
    world
        .damage_retired_structure(&assets, rank, 26, 27)
        .unwrap();
    assert_eq!(world.retained_terrain_health(wall).unwrap().0, 0);
    let script = world.terrain_admission_mut(wall).script.as_ref().unwrap();
    assert_eq!(script.vm.registers[0], 1);
    assert_eq!(script.delay, 0);
    assert_eq!(world.combat_statistics.building_losses, 1);
    assert!(world
        .sound_cues
        .ends_with(&[Cue::Effect(44), Cue::Voice(24)]));
}

#[test]
fn reset_constructor_damage_releases_the_first_aircraft_and_its_cargo() {
    use crate::audio::dispatch::Cue;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let owner = House::Harkonnen;
    let rank = world.first_free_admission().unwrap();
    let cell = Cell { x: 34, y: 38 };
    world.map.at_mut(cell).building = Some(BuildingId(0));
    world.map.clear_registration_target(cell);
    world
        .map
        .restore_registration_target(cell, rank, UnitId(0), None);
    let mut random = GameRandom::new([22, 151, 187]);
    let carrier = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(cell)),
            Heading::from_byte(28),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let cargo = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::InCarrier(carrier),
            Heading::from_byte(53),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(carrier).unwrap().transport.cargo.push(cargo);
    assert_eq!(
        world.field_allocations.retained_field_at_index(0),
        Some(carrier)
    );
    world
        .damage_unissued_building(&assets, rank, 28, 12)
        .unwrap();
    assert_eq!(world.building_marker_health(cell), Some(16));
    world
        .damage_registered_building(&assets, cell, 16, None)
        .unwrap();
    assert!(world.unit(carrier).is_none());
    assert!(world.unit(cargo).is_none());
    assert_eq!(world.building_marker_health(cell), Some(0));
    assert!(world
        .sound_cues
        .ends_with(&[Cue::Effect(44), Cue::Voice(21)]));
}

#[test]
fn reset_constructor_damage_honors_protection_and_tallies_the_retired_aircraft() {
    use crate::audio::dispatch::Cue;

    let assets = crate::test_fixtures::assets();
    let selected = House::Harkonnen;
    let mut world = World::from_assets(&assets, selected, 1).unwrap();
    let rank = world.first_free_admission().unwrap();
    let cell = Cell { x: 35, y: 39 };
    world.map.at_mut(cell).building = Some(BuildingId(0));
    world.map.clear_registration_target(cell);
    world
        .map
        .restore_registration_target(cell, rank, UnitId(0), None);
    world
        .damage_unissued_building(&assets, rank, 46, 15)
        .unwrap();

    world.damage_protected = true;
    world
        .damage_registered_building(&assets, cell, 31, None)
        .unwrap();
    assert_eq!(world.building_marker_health(cell), Some(31));
    assert_eq!(world.combat_statistics.building_losses, 0);
    world.damage_protected = false;

    let carrier_kind = FieldKind::from_id(0).unwrap();
    let mut random = GameRandom::new([32, 56, 25]);
    let carrier = world
        .create_transport_actor(
            &assets,
            selected,
            carrier_kind,
            UnitLocation::Reserve,
            Heading::from_byte(51),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.release_unit_slot(&assets, carrier).unwrap();
    assert_eq!(
        world.field_allocations.retained_field_at_index(0),
        Some(carrier)
    );
    assert!(world.unit(carrier).is_none());
    let tally = world.field_allocations.type_tally_adjustments[selected.id()][carrier_kind.id()];
    world
        .damage_registered_building(&assets, cell, 31, None)
        .unwrap();
    assert_eq!(
        world.field_allocations.type_tally_adjustments[selected.id()][carrier_kind.id()],
        tally.wrapping_sub(1)
    );
    assert_eq!(world.building_marker_health(cell), Some(0));
    assert!(world
        .sound_cues
        .ends_with(&[Cue::Effect(44), Cue::Voice(22)]));

    world
        .damage_registered_building(&assets, cell, 31, None)
        .unwrap();
    assert_eq!(world.combat_statistics.building_losses, 1);
}

#[test]
fn a_shared_field_marker_can_release_cargo_while_its_delivery_operand_survives() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let cell = Cell { x: 33, y: 39 };
    let mut random = GameRandom::new([23, 137, 179]);
    for in_carrier in [false, true] {
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
        let carrier = world
            .create_transport_actor(
                &assets,
                owner,
                FieldKind::from_id(0).unwrap(),
                UnitLocation::Deployed(Position::center(Cell { x: 33, y: 38 })),
                Heading::from_byte(48),
                &mut random,
            )
            .unwrap()
            .unwrap();
        let location = if in_carrier {
            UnitLocation::InCarrier(carrier)
        } else {
            UnitLocation::InBuilding(refinery)
        };
        let id = world
            .create_transport_actor(
                &assets,
                owner,
                FieldKind::from_id(9).unwrap(),
                location,
                Heading::from_byte(51),
                &mut random,
            )
            .unwrap()
            .unwrap();
        if in_carrier {
            world.unit_mut(carrier).unwrap().transport.cargo.push(id);
        } else {
            world.buildings[refinery.0].prepend_cargo(id);
        }
        let payload = world.unit_mut(id).unwrap();
        payload.transport.drop_candidate = Some(Position::center(cell));
        payload.transport.ordered = true;
        world.starport.pending[owner.id()].push(id);
        world.map.at_mut(cell).unit = Some(id);

        world.release_registered_field(&assets, cell).unwrap();
        assert!(world.unit(id).is_none());
        assert_eq!(
            world.issued_unit(id).unwrap().location,
            UnitLocation::Released(Position::center(cell))
        );
        assert!(world.issued_unit(id).unwrap().transport.ordered);
        assert_eq!(world.starport.pending[owner.id()], [id]);
        if in_carrier {
            assert_eq!(world.unit(carrier).unwrap().transport.cargo, [id]);
        } else {
            assert_eq!(world.building(refinery).unwrap().access.occupant, Some(id));
        }
        assert_eq!(world.release_unit(&assets, id), Err(LiveError::MissingUnit));
    }
}

#[test]
fn release_of_retained_field_registrations_does_not_require_a_live_unit() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let kind = world.unit(actor).unwrap().kind;
    let owner = world.unit(actor).unwrap().owner;
    world.release_unit(&assets, actor).unwrap();
    world.map.at_mut(cell).unit = Some(actor);
    let tally = world.field_allocations.type_tally_adjustments[owner.id()][kind.id()];
    world.release_registered_field(&assets, cell).unwrap();
    assert_eq!(
        world.field_allocations.type_tally_adjustments[owner.id()][kind.id()],
        tally.wrapping_sub(1)
    );

    assert!(world.unissued_field_target().is_none());
    let rank = world.first_free_admission().unwrap();
    let marker = world.map.at_mut(cell);
    marker.building = Some(BuildingId(0));
    world
        .map
        .restore_registration_target(cell, rank, actor, None);
    world.map.at_mut(cell).unit = None;
    let carryall = FieldKind::from_id(0).unwrap();
    let tally =
        world.field_allocations.type_tally_adjustments[House::Harkonnen.id()][carryall.id()];
    world.release_registered_field(&assets, cell).unwrap();
    assert_eq!(
        world.field_allocations.type_tally_adjustments[House::Harkonnen.id()][carryall.id()],
        tally.wrapping_sub(1)
    );
}

#[test]
fn an_aircraft_released_during_its_fuse_keeps_its_retained_target_without_scoring() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let mut random = GameRandom::new([149, 65, 231]);
    let aircraft = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(41),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Some(Target::Cell(Cell { x: 37, y: 39 }));
    let unit = world.unit_mut(aircraft).unwrap();
    unit.attack_target = target;
    unit.combat.reload = 9;
    let score = world.combat_statistics;
    world
        .finish_unit_death(&assets, aircraft, &mut random)
        .unwrap();
    assert!(world.unit(aircraft).is_none());
    assert_eq!(world.issued_unit(aircraft).unwrap().attack_target, target);
    assert_eq!(world.combat_statistics, score);
}

#[test]
fn building_loss_for_a_non_campaign_owner_uses_the_silent_voice_selector() {
    let assets = crate::test_fixtures::assets();
    let house = House::Fremen;
    let mission = crate::test_fixtures::mission(house, 5, vec![Setup::Map(1)]);
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.announce_building_death(house);
    assert_eq!(
        world.sound_cues.last(),
        Some(&crate::audio::dispatch::Cue::Voice(-1))
    );
}
