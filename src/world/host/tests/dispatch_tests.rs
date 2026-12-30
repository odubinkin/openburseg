//! BUILD and UNIT dispatch against authored production and targeting state.

use super::*;
use crate::{
    mission::{FieldKind, Heading},
    test_fixtures,
    world::{construction::Product, refinery::CargoStatus, UnitLocation},
};

#[test]
fn revealing_a_reserved_aircraft_leaves_the_map_unchanged() {
    let mut assets = test_fixtures::assets();
    let kind = FieldKind::from_id(0).unwrap();
    assets.world_rules.fields[kind.id()].sight = 3;
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let mut random = GameRandom::new([67, 113, 197]);
    let aircraft = world
        .create_transport_actor(
            &assets,
            owner,
            kind,
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let map = world.map.clone();
    assert_eq!(world.reveal_unit(&assets, aircraft), Ok(()));
    assert_eq!(world.map, map);
}

#[test]
fn absent_order_targets_leave_the_current_movement_untouched() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let target = Target::Cell(Cell { x: 27, y: 30 });
    let waypoint = Target::Cell(Cell { x: 26, y: 28 }).inline_position();
    let invalid = Target::Unit(UnitId(usize::MAX));
    assert_eq!(
        world.approach_target(&assets, actor),
        Ok(HostReply::value(0))
    );
    world.units[actor.0].movement_target = Some(invalid);
    assert_eq!(
        world.approach_target(&assets, actor),
        Ok(HostReply::value(0))
    );
    world.units[actor.0].motion.destination = waypoint;
    let heading = world.unit(actor).unwrap().motion.primary.desired;
    assert_eq!(world.track_target(&assets, actor, Some(invalid)), Ok(()));
    assert_eq!(world.unit(actor).unwrap().motion.primary.desired, heading);
    assert_eq!(world.unit(actor).unwrap().motion.destination, waypoint);
    assert_eq!(
        world.route_to_idle_facility(&assets, actor, u16::MAX - 1),
        Ok(false)
    );
    assert_eq!(world.unit(actor).unwrap().movement_target, Some(invalid));

    let kind = world.unit(actor).unwrap().kind;
    assets.catalog.fields[kind.id()].movement_flags &= !0x8000;
    assert_eq!(world.track_target(&assets, actor, Some(target)), Ok(()));
    assert_eq!(world.unit(actor).unwrap().motion.destination, waypoint);
}

#[test]
fn build_dispatch_reads_work_remaining_and_uses_the_turrets_stored_aim() {
    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let turret = world.map.at(Cell { x: 34, y: 27 }).building.unwrap();
    let target = Target::Cell(Cell { x: 35, y: 30 });
    let mut random = GameRandom::new([67, 113, 197]);
    let product = Product::Structure(BuildingKind::from_id(9).unwrap());
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    for status in [CargoStatus::Reserved, CargoStatus::Ready] {
        if status == CargoStatus::Ready {
            world.buildings[yard.0]
                .construction
                .production
                .as_mut()
                .unwrap()
                .remaining = 0;
        }
        world
            .building_callback_with_words(
                &assets,
                yard,
                CallbackRequest {
                    module: Module::Build,
                    slot: 4,
                },
                &vm_with_argument(Module::Build, 0xfffe),
                &mut random,
                OperandWords::Admission,
                None,
            )
            .unwrap()
            .unwrap();
        assert_eq!(world.building(yard).unwrap().cargo_status, status);
    }
    let mut vm = vm_with_argument(Module::Build, 3000);
    vm.registers[2] = world.script_target_word(target).unwrap() as i16;
    let request = |slot| CallbackRequest {
        module: Module::Build,
        slot,
    };
    let delay = world
        .building_callback_with_words(
            &assets,
            turret,
            request(11),
            &vm,
            &mut random,
            OperandWords::Admission,
            None,
        )
        .unwrap()
        .unwrap()
        .reply
        .value;
    assert_eq!(delay, assets.catalog.fields[9].reload_base as i16);
    let projectile = world.units().last().unwrap();
    assert_eq!(projectile.combat.source, Some(Target::Building(turret)));
    assert_eq!(projectile.motion.destination, target.inline_position());
    assert_eq!(
        world.building_callback_with_words(
            &assets,
            turret,
            request(9),
            &Vm::inactive(Module::Unit),
            &mut random,
            OperandWords::Admission,
            None,
        ),
        Err(HostError::WrongModule)
    );
}

#[test]
fn build_callbacks_turn_a_turret_and_clear_only_an_encoded_carrier_reservation() {
    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let origin = Cell { x: 34, y: 27 };
    let turret = world.map.at(origin).building.unwrap();
    let cell = Cell { x: 35, y: 30 };
    let target = Target::Cell(cell);
    let encoded = world.script_target_word(target).unwrap();
    let desired = assets
        .geometry
        .bearing(Position::center(origin), Position::center(cell));
    let desired_sector = u16::from(desired.octant() as u8);
    let base = assets.world_rules.turret_bases[0];
    world.map.at_mut(origin).ground = base + (desired_sector + 1) % 8;
    let mut random = GameRandom::new([33, 143, 219]);
    let call = |world: &mut World, random: &mut GameRandom, slot, argument| {
        world
            .building_callback_with_words(
                &assets,
                turret,
                CallbackRequest {
                    module: Module::Build,
                    slot,
                },
                &vm_with_argument(Module::Build, argument),
                random,
                OperandWords::Admission,
                None,
            )
            .unwrap()
            .unwrap()
            .reply
            .value
    };
    let direction = world
        .turret_direction(&assets, turret, Some(target))
        .unwrap();
    assert_eq!(call(&mut world, &mut random, 10, encoded), direction as i16);
    assert_eq!(call(&mut world, &mut random, 9, encoded), 1);
    assert_eq!(world.map.at(origin).ground, base + desired_sector);
    assert_eq!(call(&mut world, &mut random, 9, encoded), 0);
    assert_eq!(call(&mut world, &mut random, 1, encoded), 0);

    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let carrier = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(32),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.link_facility(&assets, carrier, refinery).unwrap();
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Building(refinery));
    assert_eq!(world.facility_link(refinery), Some(carrier));
    let seed = random;
    assert_eq!(call(&mut world, &mut random, 6, encoded), 0);
    assert_eq!(world.facility_link(refinery), Some(carrier));
    let carrier_word = world.script_target_word(Target::Unit(carrier)).unwrap();
    assert_eq!(call(&mut world, &mut random, 6, carrier_word), 0);
    assert_eq!(world.facility_link(refinery), None);
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    assert_eq!(random, seed);
}

#[test]
fn unit_callbacks_read_the_worm_counter_and_reject_empty_cargo_delivery() {
    use crate::mission::{HealthRatio, MissionDefinition, Order, Setup, UnitSpawn};

    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
    let site = Cell { x: 34, y: 32 };
    let kind = FieldKind::from_id(25).unwrap();
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner,
        kind,
        cell: site,
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(32),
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
    let mut random = GameRandom::new([55, 171, 87]);
    let worm = world
        .units()
        .iter()
        .find(|unit| unit.kind == kind)
        .unwrap()
        .id;
    world.unit_mut(worm).unwrap().combat.worm_meals_remaining = 7;
    world.unit_mut(worm).unwrap().spice.load = 19;
    let seed = random;
    let word = world.script_target_word(Target::Cell(site)).unwrap();
    let vm = vm_with_argument(Module::Unit, word);
    for (slot, value) in [(32, 7), (47, 1)] {
        assert_eq!(
            world
                .unit_callback_with_words::<true>(
                    &assets,
                    worm,
                    CallbackRequest {
                        module: Module::Unit,
                        slot
                    },
                    &vm,
                    &mut random,
                    OperandWords::Admission,
                )
                .unwrap()
                .unwrap()
                .reply
                .value,
            value,
        );
    }
    assert_eq!(random, seed);
    assert!(world.unit(worm).unwrap().transport.cargo.is_empty());
}

#[test]
fn field_dispatch_distinguishes_vacant_and_outside_admission_indices() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let departing = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let admission = world.script_target_word(Target::Unit(departing)).unwrap();
    world.release_unit(&assets, departing).unwrap();
    let mut random = GameRandom::new([49, 117, 207]);
    let before = random;
    let mut invoke = |slot, argument| {
        world
            .unit_callback_with_words::<true>(
                &assets,
                actor,
                CallbackRequest {
                    module: Module::Unit,
                    slot,
                },
                &vm_with_argument(Module::Unit, argument),
                &mut random,
                OperandWords::Admission,
            )
            .unwrap()
            .map(|result| result.reply.value)
    };
    assert_eq!(invoke(59, admission), Some(0));
    assert_eq!(invoke(59, 0x7fff), Some(1));
    assert_eq!(invoke(0, 0x7ffd), Some(0));
    assert_eq!(random, before);
}
