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
    use crate::world::{construction::Product, scripts::GameRandom};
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
        for (i, entry) in trial.map_admissions.iter_mut().enumerate() {
            if i != rank {
                *entry = None;
            }
        }
        trial
    };
    assert!(matches!(
        world.map_admissions[rank],
        Some(MapAdmission::Reserved { .. })
    ));
    assert!(isolate(&world).has_rival_structure_record(House::Atreides));
    world.cancel_production(&assets, yard).unwrap();
    assert!(matches!(
        world.map_admissions[rank],
        Some(MapAdmission::Retired { .. })
    ));
    assert!(isolate(&world).has_rival_structure_record(House::Atreides));
    world.initialize_unplaced_admission(
        rank,
        House::Ordos,
        kind,
        assets.catalog.buildings[kind.id()].stats.max_health,
    );
    let replaced = isolate(&world);
    assert!(!replaced.has_rival_structure_record(House::Atreides));
    assert!(replaced.has_rival_structure_record(House::Ordos));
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
