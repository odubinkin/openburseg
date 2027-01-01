use super::*;

#[test]
fn native_emc_admission_word_survives_long_field_issuance() {
    use crate::{
        mission::Heading,
        world::{scripts::GameRandom, UnitLocation},
    };

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let kind = FieldKind::from_id(0).unwrap();
    let mut world = World::from_assets(&assets, owner, 1).unwrap();
    let mut random = GameRandom::cold_start();
    let mut reserve = |world: &mut World| {
        world
            .create_transport_actor(
                &assets,
                owner,
                kind,
                UnitLocation::Reserve,
                Heading::from_byte(96),
                &mut random,
            )
            .unwrap()
            .unwrap()
    };
    let first = reserve(&mut world);
    let word = world.script_target_word(Target::Unit(first)).unwrap();
    world.release_unit_slot(&assets, first).unwrap();
    while world.units.len() < 0x4000 {
        let occupant = reserve(&mut world);
        world.release_unit_slot(&assets, occupant).unwrap();
    }
    let replacement = reserve(&mut world);
    assert!(replacement.0 >= 0x4000);
    assert_eq!(
        world.script_target_word(Target::Unit(replacement)),
        Some(word)
    );
    assert_eq!(
        world.script_target_from_word(word),
        Some(Target::Unit(replacement))
    );
    assert_eq!(world.script_target_word(Target::Unit(first)), Some(word));
    assert!(world.unit(first).is_none());
}

#[test]
fn native_rival_predicate_includes_reserved_and_cancelled_structure_admissions() {
    use crate::{
        mission::Cell,
        world::{construction::Product, scripts::GameRandom},
    };
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 8 && b.owner == House::Atreides)
        .unwrap()
        .id;
    let mut rng = GameRandom::cold_start();
    let kind = BuildingKind::from_id(9).unwrap();
    assert!(world
        .request_production(&assets, yard, Product::Structure(kind), &mut rng)
        .unwrap());
    let child = world.structure_child(yard).unwrap();
    let rank = world.buildings[child.0].admission.unwrap();
    // Isolate the actual admission created by the production path so
    // the existing yard does not satisfy the predicate on its own.
    let isolate = |world: &World| {
        let mut trial = world.clone();
        let retained = trial.map_admissions[rank];
        trial.map_admissions = MapAdmissions::default();
        trial.map_admissions[rank] = retained;
        trial
    };
    assert!(matches!(
        world.map_admissions[rank],
        Some(MapAdmission::Reserved { .. })
    ));
    let marker = Cell { x: 31, y: 38 };
    world.map.at_mut(marker).building = Some(yard);
    world.map.clear_registration_target(marker);
    world
        .map
        .restore_registration_target(marker, rank, UnitId(0), None);
    assert!(world.admission_occupied(rank));
    assert_eq!(
        world.structure_admission_access(rank),
        Some(world.buildings[child.0].access)
    );
    assert_eq!(
        world.building_marker_origin(marker),
        Some(world.buildings[child.0].origin)
    );
    assert_eq!(world.building_marker_health(marker), None);
    assert!(isolate(&world).has_rival_structure_record(House::Atreides));
    world.cancel_production(&assets, yard).unwrap();
    assert!(matches!(
        world.map_admissions[rank],
        Some(MapAdmission::Retired { .. })
    ));
    assert!(isolate(&world).has_rival_structure_record(House::Atreides));
    assert!(!world.admission_occupied(rank));
    assert_eq!(
        world.building_marker_origin(marker),
        Some(world.buildings[child.0].origin)
    );
    world.initialize_unplaced_admission(
        rank,
        House::Ordos,
        kind,
        assets.catalog.buildings[kind.id()].stats.max_health,
    );
    let replaced = isolate(&world);
    assert!(!replaced.has_rival_structure_record(House::Atreides));
    assert!(replaced.has_rival_structure_record(House::Ordos));
    let mut unissued = replaced;
    unissued.map_admissions[rank] = Some(MapAdmission::HitBeforeIssue { health: 67 });
    assert!(!unissued.has_rival_structure_record(House::Ordos));
    assert_eq!(unissued.remembered_structure_record(child), None);
    assert_eq!(unissued.building_marker_health(marker), Some(67));
}

#[test]
fn native_owner_quota_capture_and_factory_admission() {
    use crate::mission::{
        BuildingKind, Cell, Heading, HealthRatio, MissionDefinition, Order, Setup, StructureMode,
        StructureSpawn, UnitSpawn,
    };
    use crate::world::{construction::Product, scripts::GameRandom, UnitLocation};
    let assets = crate::test_fixtures::assets();
    let selected = House::Atreides;
    let enemy = House::Harkonnen;
    let mut mission = MissionDefinition::from_assets(&assets, selected, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let kind = FieldKind::from_id(9).unwrap();
    for (owner, x) in [(selected, 22), (enemy, 30)] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind,
            cell: Cell { x, y: 22 },
            health: HealthRatio::from_raw(256),
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
    }
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: selected,
        kind: BuildingKind::from_id(4).unwrap(),
        cell: Cell { x: 40, y: 40 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 4,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let own = w.units()[0].id;
    let captured = w.units()[1].id;
    let factory = w.buildings()[0].id;
    w.houses[selected.id()].unit_limit = 10;
    let active = w.active_houses().collect::<Vec<_>>();
    w.release_unit(&assets, own).unwrap();
    assert_eq!(w.owner_quota_used(&assets, selected), 0);
    w.relink_owner(&assets, captured, selected, true).unwrap();
    assert_eq!(w.houses[selected.id()].unit_count, 1);
    assert_eq!(w.owner_quota_used(&assets, selected), 0);
    assert_eq!(w.owner_quota_used(&assets, enemy), 1);
    w.release_unit(&assets, captured).unwrap();
    assert_eq!(w.houses[selected.id()].unit_count, 0);
    assert_eq!(w.owner_quota_used(&assets, selected), usize::from(u16::MAX));
    assert_eq!(w.active_houses().collect::<Vec<_>>(), active);
    let mut rng = GameRandom::new([0, 6, 0]);
    let before = rng.state();
    assert!(!w
        .request_production(&assets, factory, Product::Field(kind), &mut rng)
        .unwrap());
    assert_eq!(rng.state(), before);
    assert!(w.field_capacity_available(kind));
    // Forced transport/special arrivals bypass the quota gate; their
    // real allocation can restore the source counter and admission.
    assert!(w
        .create_transport_actor(
            &assets,
            selected,
            kind,
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .is_some());
    assert_eq!(w.owner_quota_used(&assets, selected), 0);
    assert!(w
        .request_production(&assets, factory, Product::Field(kind), &mut rng)
        .unwrap());
    assert_eq!(w.owner_quota_used(&assets, selected), 1);
    assert_eq!(w.houses[selected.id()].unit_count, 2);
}

#[test]
fn historical_gate_is_not_actual_capacity() {
    for kind in [0, 3] {
        let mut a = FieldAllocations::default();
        let k = FieldKind::from_id(kind).unwrap();
        let capacity = Category::for_kind(k).capacity();
        for i in 0..capacity {
            assert_eq!(a.reserve(k, UnitId(i)), Ok(None));
            assert_eq!(a.rank(k, UnitId(i)), Some(i));
        }
        assert!(!a.has_space(k));
        assert!(a.reserve(k, UnitId(1000)).is_err());
        assert!(a.release(k, UnitId(1)));
        assert_eq!(a.reserve(k, UnitId(1001)), Ok(Some(UnitId(1))));
        assert_eq!(a.rank(k, UnitId(1001)), Some(1));
        assert!(!a.has_space(k));
        // Filling a hole while the terminal seat is already held
        // opens the historical gate even though the pool is full.
        if kind == 0 {
            assert!(a.availability.aircraft_open);
        } else {
            assert!(!a.availability.ground_blocked);
        }
        assert!(a.reserve(k, UnitId(1002)).is_err());
        if kind == 0 {
            assert!(!a.availability.aircraft_open);
        } else {
            assert!(a.availability.ground_blocked);
        }
        assert!(!a.release(k, UnitId(1)));
    }
}

#[test]
fn build_marker_exposes_reset_and_vacant_constructor_metadata_without_a_live_building() {
    use crate::mission::Cell;
    use crate::world::traversal::BuildingAccess;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let rank = world.first_free_admission().unwrap();
    let cell = Cell { x: 31, y: 38 };
    assert_eq!(world.building_marker_target(Cell { x: 0, y: 64 }), None);
    assert_eq!(world.building_marker_health(Cell { x: 0, y: 64 }), None);
    assert_eq!(world.building_marker_target(cell), None);
    assert_eq!(world.building_marker_origin(cell), None);

    world.map.at_mut(cell).building = Some(BuildingId(0));
    world.map.clear_registration_target(cell);
    world
        .map
        .restore_registration_target(cell, rank, UnitId(0), None);
    let origin = Cell { x: 0, y: 0 };
    assert_eq!(
        world.building_marker_target(cell),
        world.retained_structure_target(0)
    );
    assert_eq!(world.building_marker_origin(cell), Some(origin));
    assert_eq!(world.building_marker_owner(cell), Some(House::Harkonnen));
    assert_eq!(world.building_marker_health(cell), Some(0));
    assert_eq!(world.structure_admission_access(rank), None);

    world.map_admissions[rank] = Some(MapAdmission::HitBeforeIssue { health: 7 });
    assert_eq!(world.structure_admission_access(rank), None);
    assert_eq!(world.building_marker_health(cell), Some(7));
    world.map_admissions[rank] = Some(MapAdmission::HitBeforeIssue { health: 0 });
    assert_eq!(
        world.structure_admission_access(rank),
        Some(BuildingAccess::default())
    );

    let kind = BuildingKind::from_id(2).unwrap();
    world.initialize_unplaced_admission(rank, House::Ordos, kind, 137);
    let dormant = BuildingId::dormant_admission(rank);
    assert_eq!(world.building_marker_target(cell), Some(dormant));
    assert_eq!(world.building_marker_owner(cell), Some(House::Ordos));
    assert_eq!(
        world.building_operand_geometry(dormant),
        Some((kind, origin))
    );
    assert_eq!(world.building_marker_health(cell), Some(137));
    assert!(world.building(dormant).is_none());
}

#[test]
fn cancelled_product_words_resolve_to_new_residents_only_after_readmission() {
    use crate::{
        mission::{Cell, Heading},
        world::{construction::Product, scripts::GameRandom, UnitLocation},
    };

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let power = BuildingKind::from_id(9).unwrap();
    let refinery = BuildingKind::from_id(12).unwrap();
    let mut random = GameRandom::new([78, 105, 64]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(power), &mut random),
        Ok(true)
    );
    let first = world.structure_child(yard).unwrap();
    let rank = world.building_operand_rank(first).unwrap();
    assert_eq!(
        world.remembered_structure_record(first),
        Some((owner, power, Some(first)))
    );

    world.cancel_production(&assets, yard).unwrap();
    assert_eq!(
        world.remembered_structure_record(first),
        Some((owner, power, None))
    );
    assert_eq!(world.retained_structure_target(rank), Some(first));
    assert!(world.remembered_facility(first).is_none());
    let courier = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(69),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let old = Some(Target::Building(first));
    let actor = world.unit_mut(courier).unwrap();
    actor.movement_target = old;
    actor.attack_target = old;
    actor.transport.link = old;
    actor.home = old;
    let marker = Cell { x: 31, y: 39 };
    world.map.at_mut(marker).building = Some(yard);
    world.map.clear_registration_target(marker);
    world
        .map
        .restore_registration_target(marker, rank, courier, None);
    world.unit_mut(courier).unwrap().movement_target = None;
    world
        .request_unit_destination(&assets, courier, Some(Target::Cell(marker)))
        .unwrap();
    assert_eq!(world.unit(courier).unwrap().movement_target, old);

    let shared = world.clone();
    world.rebind_building_operands(rank, first);
    assert!(std::ptr::eq(
        world.unit(courier).unwrap(),
        shared.unit(courier).unwrap()
    ));

    let reserve = |world: &mut World, random: &mut GameRandom| {
        world
            .create_transport_actor(
                &assets,
                owner,
                FieldKind::from_id(0).unwrap(),
                UnitLocation::Reserve,
                Heading::from_byte(87),
                random,
            )
            .unwrap()
            .unwrap()
    };
    // Advance past the courier's page while keeping the live population fixed.
    for _ in 0..32 {
        let retired = reserve(&mut world, &mut random);
        world.release_unit_slot(&assets, retired).unwrap();
    }
    let unrelated = reserve(&mut world, &mut random);
    let shared = world.clone();

    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(refinery), &mut random),
        Ok(true)
    );
    let second = world.structure_child(yard).unwrap();
    assert_ne!(first, second);
    assert_eq!(world.building_operand_rank(second), Some(rank));
    assert_eq!(world.remembered_facility(first).unwrap().id, second);
    assert_eq!(world.building_operand_geometry(first).unwrap().0, refinery);
    let updated = Some(Target::Building(second));
    let actor = world.unit(courier).unwrap();
    assert_eq!(actor.movement_target, updated);
    assert_eq!(actor.attack_target, updated);
    assert_eq!(actor.transport.link, updated);
    assert_eq!(actor.home, old);
    assert!(!std::ptr::eq(actor, shared.unit(courier).unwrap()));
    assert!(std::ptr::eq(
        world.unit(unrelated).unwrap(),
        shared.unit(unrelated).unwrap()
    ));
    assert_eq!(
        world.remembered_structure_record(first),
        Some((owner, refinery, Some(second)))
    );
}

#[test]
fn building_cursor_skips_retained_terrain_and_distinguishes_reserved_children() {
    use crate::{
        mission::Cell,
        world::{construction::Product, scripts::GameRandom},
    };

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let terrain = BuildingKind::from_id(14).unwrap();
    world.begin_terrain_placement(owner, terrain, 87);
    let mut retained = ActiveRosterCursor::default();
    assert_eq!(
        retained.next_build_visit(&world, BuildingPresence::Placed, Some(owner), Some(terrain)),
        Some(BuildVisit::RetainedTerrain {
            owner,
            kind: terrain
        })
    );
    let mut genuine = ActiveRosterCursor::default();
    assert_eq!(
        genuine.next_matching_building(
            &world,
            BuildingPresence::Allocated,
            Some(owner),
            Some(terrain)
        ),
        None
    );

    let kind = BuildingKind::from_id(9).unwrap();
    let mut random = GameRandom::new([53, 128, 209]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(kind), &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    let placed = world.map.at(Cell { x: 30, y: 27 }).building.unwrap();
    for (presence, expected) in [
        (BuildingPresence::Placed, None),
        (BuildingPresence::Allocated, Some(child)),
    ] {
        let mut cursor = ActiveRosterCursor::default();
        assert_eq!(
            cursor.next_matching_building(&world, presence, Some(owner), Some(kind)),
            Some(placed)
        );
        assert_eq!(
            cursor.next_matching_building(&world, presence, Some(owner), Some(kind)),
            expected
        );
        assert_eq!(
            cursor.next_matching_building(&world, presence, Some(owner), Some(kind)),
            None
        );
    }
}

#[test]
fn staggered_build_scripts_count_retired_nonrefineries_without_interrupting_refineries() {
    use crate::mission::Cell;

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let power = world.map.at(Cell { x: 30, y: 27 }).building.unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let turret = world.map.at(Cell { x: 34, y: 27 }).building.unwrap();
    let rank = world.building_operand_rank(power).unwrap();
    world.scripts.buildings.get_mut(&refinery).unwrap().delay = 7;
    world.stagger_build_scripts(owner);
    let baseline = world.scripts.buildings[&turret].delay;
    assert_eq!(world.scripts.buildings[&refinery].delay, 7);

    world.demolish_building(&assets, power).unwrap();
    world.initialize_unplaced_admission(rank, owner, BuildingKind::from_id(9).unwrap(), 33);
    world.stagger_build_scripts(owner);
    assert_eq!(world.scripts.buildings[&turret].delay, baseline);
    assert_eq!(world.scripts.buildings[&refinery].delay, 7);

    world.initialize_unplaced_admission(rank, owner, BuildingKind::from_id(12).unwrap(), 69);
    world.stagger_build_scripts(owner);
    assert_eq!(world.scripts.buildings[&turret].delay, baseline - 16);
    assert_eq!(world.scripts.buildings[&refinery].delay, 7);

    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let product = crate::world::construction::Product::Structure(BuildingKind::from_id(9).unwrap());
    let mut random = crate::world::scripts::GameRandom::new([17, 124, 191]);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    assert_eq!(
        world.building_operand_rank(world.structure_child(yard).unwrap()),
        Some(rank)
    );
    world.stagger_build_scripts(owner);
    assert_eq!(world.scripts.buildings[&turret].delay, baseline);
}

#[test]
fn vacant_building_operands_fall_back_to_the_first_unissued_admission() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mission = crate::test_fixtures::mission(owner, 5, vec![crate::mission::Setup::Map(1)]);
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let first = BuildingId::dormant_admission(0);
    assert_eq!(world.retained_structure_target(0), Some(first));
    assert_eq!(world.retained_structure_target(7), Some(first));
    assert!(world.building(first).is_none());
}

#[test]
fn unissued_admissions_are_addressable_without_allocating_backing_records() {
    let mut fields = FieldAllocations::default();
    let ground = FieldKind::from_id(9).unwrap();
    let first = UnitId(12);
    let second = UnitId(13);
    let rank = Category::Ground.admission_offset();
    assert!(fields.seats.iter().all(Vec::is_empty));
    assert!(fields.has_admission_index(rank));
    assert_eq!(fields.retained_field_at_index(rank), None);

    assert_eq!(fields.reserve(ground, first), Ok(None));
    assert_eq!(fields.global_rank(first), Some(rank));
    assert_eq!(fields.seats[Category::Ground as usize].len(), 1);
    assert!(fields.release(ground, first));
    assert_eq!(fields.retained_field_at_index(rank), Some(first));
    assert_eq!(fields.reserve(ground, second), Ok(Some(first)));
    assert_eq!(fields.global_rank(second), Some(rank));
    assert_eq!(fields.retained_field_for_issued(first), Some(second));

    let mut structures = MapAdmissions::default();
    assert!(structures.records.is_empty());
    assert_eq!(structures.iter().count(), BUILD_ADMISSION_COUNT);
    assert!(structures[BUILD_ADMISSION_COUNT - 1].is_none());
    structures[BUILD_ADMISSION_COUNT - 1] = Some(MapAdmission::HitBeforeIssue { health: 10 });
    assert_eq!(structures.records.len(), 1);
    assert!(structures[0].is_none());
}

#[test]
fn legacy_structure_counts_preserve_conversion_offsets_and_widen_on_save() {
    use crate::save::{Input, Save};
    use crate::world::StructureCounts;

    let mut legacy = Vec::new();
    [[0u8; TERRAIN_ADMISSION_COUNT]; 6].write(&mut legacy);
    let mut adjustments = [[0u8; 19]; 6];
    adjustments[0][3] = 1;
    adjustments[0][4] = 255;
    adjustments.write(&mut legacy);
    let mut input = Input::new(&legacy);
    input.legacy_counts = true;
    let mut counts = StructureCounts::read(&mut input).unwrap();
    assert!(input.bytes.is_empty());
    assert_eq!(counts.adjustments[0][3], 1);
    assert_eq!(counts.adjustments[0][4].wrapping_add(1), 0);

    counts.terrain[0][0] = 512;
    counts.adjustments[0][3] = 1024;
    let mut bytes = Vec::new();
    counts.write(&mut bytes);
    let restored = StructureCounts::read(&mut Input::new(&bytes)).unwrap();
    assert_eq!(restored.terrain, counts.terrain);
    assert_eq!(restored.adjustments, counts.adjustments);
}

#[test]
fn expanded_admissions_preserve_legacy_dormant_ids_and_terrain_ranks() {
    for rank in 0..BUILD_ADMISSION_COUNT {
        let id = BuildingId::dormant_admission(rank);
        assert_eq!(id.dormant_admission_rank(), Some(rank));
        if rank < 73 {
            assert_eq!(id.0, usize::MAX - 72 + rank);
        }
    }
    assert_eq!(general_ranks().count(), 1024);
    assert_eq!(general_ranks().nth(70), Some(73));
    for (kind, rank) in [(14, 70), (1, 71), (0, 72)] {
        assert_eq!(
            terrain_admission(BuildingKind::from_id(kind).unwrap()),
            Some(rank)
        );
    }
}
