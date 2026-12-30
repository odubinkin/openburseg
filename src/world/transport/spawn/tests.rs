//! Delivery admission and reinforcement timing with generated scenario records.

use super::*;
use crate::mission::{MissionDefinition, Reinforcement, Setup};

#[test]
fn transport_rolls_back_an_edge_spawn_when_the_actor_cannot_be_constructed() {
    let mut assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let mut random = GameRandom::new([131, 62, 177]);
    let seed = random;
    let before = world.units().len();
    let carryall = FieldKind::from_id(0).unwrap();
    let shell = FieldKind::from_id(23).unwrap();
    let tank = FieldKind::from_id(9).unwrap();
    let origin = Cell { x: 26, y: 33 };
    let view = Viewport { origin };
    let pending = LiveError::Pending(PendingEffect::Transport);

    assert_eq!(
        world.create_transport_actor(
            &assets,
            owner,
            tank,
            UnitLocation::Deployed(Position::center(origin)),
            Heading::from_byte(61),
            &mut random,
        ),
        Err(pending)
    );
    assert_eq!(
        world.spawn_transport(&assets, owner, shell, None, view, &mut random),
        Err(pending)
    );
    assert_eq!(world.units().len(), before);
    assert_eq!(random, seed);

    let unit_scripts = assets.programs.remove(&Module::Unit).unwrap();
    assert_eq!(
        world.create_rescue_carrier(&assets, owner, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.spawn_transport(&assets, owner, tank, None, view, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.units().len(), before);
    assert_eq!(random, seed);
    world.houses[owner.id()].harvester_retry = 1;
    assert_eq!(
        world.retry_harvester(&assets, owner, view, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.houses[owner.id()].harvester_retry, 1);
    assert_eq!(world.units().len(), before);
    assert_eq!(random, seed);
    assets.programs.insert(Module::Unit, unit_scripts);

    let payload = world
        .spawn_transport(&assets, owner, tank, None, view, &mut random)
        .unwrap()
        .unwrap();
    let UnitLocation::InCarrier(carrier) = world.unit(payload).unwrap().location else {
        panic!("the restored transport must admit ground cargo"); // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    let actor = world.unit(carrier).unwrap();
    assert_eq!(actor.kind, carryall);
    assert_eq!(actor.transport.cargo, [payload]);
    assert_eq!(world.units().len(), before + 2);
}

#[test]
fn reinforcement_repeats_its_timer_and_defers_a_second_house_until_the_next_pass() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
    let kind = FieldKind::from_id(7).unwrap();
    for (slot, owner, repeat) in [(0, owner, true), (1, House::Harkonnen, false)] {
        mission.setup.push(Setup::Reinforcement(Reinforcement {
            slot,
            owner,
            kind,
            location_code: 73,
            delay_passes: 3,
            repeat,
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
    let initial = world.reinforcements.clone();
    assert_eq!(initial.len(), 2);
    let view = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    let mut random = GameRandom::new([147, 91, 130]);
    let start = random;
    for remaining in [2, 1] {
        let progress = world
            .reinforcement_pass(&assets, view, &mut random)
            .unwrap();
        assert_eq!(progress.visited, 2);
        assert_eq!(progress.loaded, 0);
        assert!(world
            .reinforcements
            .iter()
            .all(|record| record.remaining_passes == remaining));
    }
    assert_eq!(random, start);
    let first = world
        .reinforcement_pass(&assets, view, &mut random)
        .unwrap();
    assert_eq!((first.loaded, first.repeated, first.deferred), (1, 1, 1));
    let repeated = world
        .reinforcements
        .iter()
        .find(|record| record.slot == 0)
        .unwrap();
    assert_ne!(repeated.unit, initial[0].unit);
    assert_eq!(repeated.remaining_passes, 3);
    assert_eq!(
        world.unit(repeated.unit).unwrap().location,
        UnitLocation::Reserve
    );
    let original = world.unit(initial[0].unit).unwrap();
    let UnitLocation::InCarrier(carrier) = original.location else {
        panic!("first payload must be loaded") // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    assert_eq!(world.unit(carrier).unwrap().owner, owner);

    let second = world
        .reinforcement_pass(&assets, view, &mut random)
        .unwrap();
    assert_eq!((second.loaded, second.repeated, second.deferred), (1, 0, 0));
    let other = world.unit(initial[1].unit).unwrap();
    let UnitLocation::InCarrier(carrier) = other.location else {
        panic!("deferred payload must be loaded") // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    assert_eq!(world.unit(carrier).unwrap().owner, House::Harkonnen);
    assert_eq!(world.reinforcements[0].remaining_passes, 2);
}

#[test]
fn reinforcement_loads_retained_operands_without_moving_a_reused_field() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let kind = FieldKind::from_id(9).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
    mission.setup.push(Setup::Reinforcement(Reinforcement {
        slot: 11,
        owner,
        kind,
        location_code: 37,
        delay_passes: 1,
        repeat: false,
    }));
    mission.setup.push(Setup::Reinforcement(Reinforcement {
        slot: 12,
        owner,
        kind,
        location_code: 43,
        delay_passes: 0,
        repeat: false,
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let retired = world.reinforcements[0].unit;
    let dormant = world.reinforcements[1].unit;
    let view = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let cell = Cell { x: 24, y: 24 };

    for reuse in [false, true] {
        let mut world = world.clone();
        let mut random = GameRandom::new([69, 181, 111]);
        world.release_unit(&assets, retired).unwrap();
        let expected = if reuse {
            let actor = world
                .create_positioned_ground(
                    &assets,
                    owner,
                    kind,
                    cell,
                    Heading::from_byte(32),
                    FieldPresence::Allocated,
                    &mut random,
                )
                .unwrap()
                .unwrap();
            assert_ne!(actor, retired);
            assert_eq!(world.field_operand_record(retired).unwrap().id, actor);
            actor
        } else {
            assert_eq!(world.field_operand_record(retired).unwrap().id, retired);
            retired
        };
        let before = world.issued_unit(expected).unwrap().location;

        let progress = world
            .reinforcement_pass(&assets, view, &mut random)
            .unwrap();

        assert_eq!(
            (progress.visited, progress.loaded, progress.repeated),
            (2, 1, 0)
        );
        assert_eq!(world.reinforcements.len(), 1);
        assert_eq!(world.reinforcements[0].unit, dormant);
        assert_eq!(world.reinforcements[0].remaining_passes, 0);
        assert_eq!(world.unit(dormant).unwrap().location, UnitLocation::Reserve);
        let carrier = world.units().last().unwrap();
        assert_eq!(carrier.kind, FieldKind::from_id(0).unwrap());
        assert_eq!(carrier.transport.cargo, [expected]);
        assert_eq!(world.issued_unit(expected).unwrap().location, before);
        assert_eq!(world.map.at(cell).unit, reuse.then_some(expected));
        assert!(world.unit(retired).is_none());
    }
}

#[test]
fn a_full_edge_rejects_spawn_without_consuming_rng_and_an_invalid_selector_does_not_search() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let view = Viewport {
        origin: Cell { x: 22, y: 24 },
    };
    let mut random = GameRandom::new([36, 182, 59]);
    assert_eq!(world.map.region, Region::Full);
    let x_max = 62;
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let top = world
        .spawn_cell(&assets, 0, view, &mut random)
        .unwrap()
        .unwrap();
    assert_eq!(top.y, 1);
    assert!((1..=x_max).contains(&top.x));
    let before = random;
    assert_eq!(world.spawn_cell(&assets, 9, view, &mut random), Ok(None));
    for x in 1..=x_max {
        world.map.at_mut(Cell { x, y: 1 }).unit = Some(actor);
    }
    assert_eq!(
        world.spawn_cell(&assets, 0, view, &mut random),
        Err(LiveError::Pending(PendingEffect::Transport))
    );
    assert_eq!(random, before);
}

#[test]
fn transport_scan_wraps_after_the_last_reject_and_consumes_no_extra_draws() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    world.map.region = Region::Full;
    let view = Viewport {
        origin: Cell { x: 28, y: 33 },
    };
    let occupant = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let free = Cell { x: 2, y: 1 };
    for x in 1..=62 {
        let cell = Cell { x, y: 1 };
        if cell != free {
            world.map.at_mut(cell).unit = Some(occupant);
        }
    }
    let mut random = GameRandom::controlled(61, 0, 61);
    assert_eq!(
        world.spawn_cell(&assets, 0, view, &mut random),
        Ok(Some(free))
    );
    assert_eq!(random.controlled_draws(), 32);
    let mut last_draw = GameRandom::controlled(0, 31, 1);
    let mut probe = last_draw;
    assert_eq!(
        world
            .transport_region(0)
            .unwrap()
            .probe(&world.map, &mut probe),
        Ok(free)
    );
    assert_eq!(
        world.spawn_cell(&assets, 0, view, &mut last_draw),
        Ok(Some(free))
    );
    assert_eq!(last_draw.controlled_draws(), 32);

    world.map.at_mut(free).unit = Some(occupant);
    let before = random;
    assert_eq!(
        world.spawn_cell(&assets, 0, view, &mut random),
        Err(LiveError::Pending(PendingEffect::Transport))
    );
    assert_eq!(random, before);
    world.map.at_mut(free).unit = None;
    assert_eq!(
        world.spawn_cell(&assets, 0, view, &mut random),
        Ok(Some(free))
    );
    assert_eq!(random.controlled_draws(), 64);
}

#[test]
fn coordinate_modes_carry_their_axis_draw_counts_to_the_scan() {
    let assets = crate::test_fixtures::assets();
    let base = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let occupant = base.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let view = Viewport {
        origin: Cell { x: 24, y: 25 },
    };
    for mode in 0..=5 {
        let mut world = base.clone();
        let region = world.transport_region(mode).unwrap();
        let x = *region.x.start();
        let y = *region.y.start();
        let packed = region.base + 64 * u16::from(y) + u16::from(x);
        let first = Cell {
            x: (packed % 64) as u8,
            y: (packed / 64) as u8,
        };
        world.map.at_mut(first).unit = Some(occupant);
        let expected = region.scan(&world.map, Some((x, y)), |_| true).unwrap();
        let mut random = GameRandom::controlled(0, 0, 0);
        assert_eq!(
            world.spawn_cell(&assets, mode, view, &mut random),
            Ok(Some(expected))
        );
        assert_eq!(random.controlled_draws(), if mode < 4 { 32 } else { 64 });
        assert_ne!(expected, first);
    }
}

#[test]
fn nearby_building_modes_keep_their_five_pass_budget_and_rng_commit() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let view = Viewport {
        origin: Cell { x: 24, y: 25 },
    };
    let occupant = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let count = world.related_buildings(&assets.world_rules, true).count();
    let first = world
        .related_buildings(&assets.world_rules, true)
        .next()
        .unwrap()
        .origin;
    for y in 0..64 {
        for x in 0..64 {
            world.map.at_mut(Cell { x, y }).unit = Some(occupant);
        }
    }
    for mode in [6, 7] {
        let mut random = GameRandom::controlled(0, 0, 0);
        assert_eq!(world.spawn_cell(&assets, mode, view, &mut random), Ok(None));
        assert_eq!(random.controlled_draws(), (5 * 4 * count) as u32);
    }
    world.map.clear_registration_target(first);
    for mode in [6, 7] {
        let mut random = GameRandom::controlled(0, 0, 0);
        assert_eq!(
            world.spawn_cell(&assets, mode, view, &mut random),
            Ok(Some(first))
        );
        assert_eq!(random.controlled_draws(), 4);
    }
}

#[test]
fn sparse_edge_probe_accounts_for_draws_and_the_fallback_scan() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    world.map.region = Region::Full;
    let region = world.transport_region(0).unwrap();
    let occupant = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    for vacant in [&[17u8][..], &[17, 18][..], &[][..]] {
        for x in 1..=62 {
            world.map.at_mut(Cell { x, y: 1 }).unit = (!vacant.contains(&x)).then_some(occupant);
        }
        let mut fallback = 0;
        let mut rejected = 0;
        let mut scanned = 0;
        let mut chosen = [0u32; 2];
        for index in 0..8192u32 {
            let mixed = index.wrapping_mul(185171).wrapping_add(3109);
            let mut random = GameRandom::new([index as u8, (index >> 8) as u8, (mixed >> 7) as u8]);
            let result = match region.probe(&world.map, &mut random) {
                Ok(cell) => Some(cell),
                Err(last) => {
                    fallback += 1;
                    let result = region.scan(&world.map, Some(last), |_| true);
                    scanned += result.map_or(62, |cell| {
                        (i32::from(cell.x) - i32::from(last.0) - 1).rem_euclid(62) + 1
                    });
                    result
                }
            };
            if let Some(cell) = result {
                assert_eq!(cell.y, 1);
                chosen[vacant.iter().position(|&x| x == cell.x).unwrap()] += 1;
            } else {
                rejected += 1;
                assert!(vacant.is_empty());
            }
        }
        assert_eq!(chosen.into_iter().sum::<u32>() + rejected, 8192);
        assert!(scanned <= fallback * 62);
        eprintln!("vacant={vacant:?}, fallback={fallback}, rejected={rejected}, scanned={scanned}, chosen={chosen:?}");
    }
}

#[test]
fn a_single_source_scan_matches_every_combination_on_small_rectangles() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    world.map.region = Region::Full;
    let region = SpawnRegion {
        x: 1..=3,
        y: 1..=3,
        base: 0,
        require_active: true,
    };
    let occupant = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let grid: Vec<_> = (1..=3)
        .flat_map(|y| (1..=3).map(move |x| Cell { x, y }))
        .collect();
    for mask in 0..(1u16 << grid.len()) {
        for (index, &cell) in grid.iter().enumerate() {
            world.map.at_mut(cell).unit = (mask & (1 << index) == 0).then_some(occupant);
        }
        let eligible: Vec<_> = grid
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(index, cell)| (mask & (1 << index) != 0).then_some(cell))
            .collect();
        for x0 in 1..=3 {
            for x1 in x0..=3 {
                for y0 in 1..=3 {
                    for y1 in y0..=3 {
                        let inside =
                            |cell: Cell| (x0..=x1).contains(&cell.x) && (y0..=y1).contains(&cell.y);
                        let paired = eligible
                            .iter()
                            .any(|x| eligible.iter().any(|y| !inside(Cell { x: x.x, y: y.y })));
                        let source = region.scan(&world.map, None, |cell| !inside(cell));
                        assert_eq!(source.is_some(), paired);
                        assert!(source.is_none_or(|cell| !inside(cell) && eligible.contains(&cell)));
                    }
                }
            }
        }
    }
}

#[test]
fn spawn_rectangle_uses_scenario_focus_even_when_the_viewport_moves() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, owner, 3).unwrap();
    mission.initial_cells[0] = Cell { x: 35, y: 32 };
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let initial = GameRandom::new([53, 97, 219]);
    let mut left = initial;
    let mut right = initial;
    let west = Viewport {
        origin: Cell { x: 13, y: 22 },
    };
    let east = Viewport {
        origin: Cell { x: 39, y: 31 },
    };
    let site = world
        .spawn_cell(&assets, 5, west, &mut left)
        .unwrap()
        .unwrap();
    assert_eq!(
        world.spawn_cell(&assets, 5, east, &mut right),
        Ok(Some(site))
    );
    assert_eq!(left, right);
    assert_ne!(left, initial);
    assert!((31..=37).contains(&site.x));
    assert!((29..=33).contains(&site.y));
    assert!(!world.map.at(site).has_registered_object());

    world.mission.initial_cells[0] = Cell { x: 4, y: 3 };
    assert_eq!(world.mission.initial_map_origin(), (0, 0));
    let edge = world
        .spawn_cell(&assets, 5, east, &mut right)
        .unwrap()
        .unwrap();
    assert!((1..=6).contains(&edge.x));
    assert!((1..=4).contains(&edge.y));
    assert!(world.map.active(edge));
}

#[test]
fn sardaukar_reinforcement_reschedules_without_rng_when_the_tally_or_map_blocks_delivery() {
    let assets = crate::test_fixtures::assets();
    let selected = House::Atreides;
    let owner = House::Sardaukar;
    let kind = FieldKind::from_id(3).unwrap();
    let view = Viewport {
        origin: Cell { x: 22, y: 24 },
    };
    for (stage, tally) in [(5, 10), (9, 0)] {
        let mission = crate::test_fixtures::mission(
            selected,
            stage,
            vec![
                Setup::Map(1),
                Setup::Reinforcement(Reinforcement {
                    slot: 7,
                    owner,
                    kind,
                    location_code: 73,
                    delay_passes: 1,
                    repeat: false,
                }),
            ],
        );
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        world.adjust_field_type_tally(owner, kind, tally);
        let initial = GameRandom::new([37, 91, 199]);
        let mut rng = initial;
        let pending = world.reinforcements[0].unit;
        let report = world.reinforcement_pass(&assets, view, &mut rng).unwrap();
        assert_eq!(
            report,
            ReinforcementReport {
                visited: 1,
                deferred: 1,
                ..Default::default()
            }
        );
        assert_eq!(world.reinforcements[0].remaining_passes, 10);
        assert_eq!(world.reinforcements[0].unit, pending);
        assert_eq!(world.unit(pending).unwrap().location, UnitLocation::Reserve);
        assert_eq!(rng, initial);
    }
}

#[test]
fn harvester_replacement_needs_a_refinery_and_reuses_an_existing_delivery() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let view = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let mut random = GameRandom::new([147, 91, 130]);
    let mut early = World::from_assets(&assets, owner, 1).unwrap();
    let before = random;
    assert_eq!(
        early.ensure_harvester(&assets, owner, view, &mut random),
        Ok(false)
    );
    assert_eq!(random, before);

    let mut late = World::from_assets(&assets, owner, 5).unwrap();
    let buildings = late.buildings();
    let refinery = buildings
        .iter()
        .find(|b| b.owner == owner && b.kind.id() == 12)
        .unwrap()
        .id;
    assert_eq!(
        late.ensure_harvester(&assets, owner, view, &mut random),
        Ok(true)
    );
    let harvester = late
        .units()
        .iter()
        .find(|u| u.kind.id() == 16 && u.owner == owner)
        .unwrap();
    assert_eq!(harvester.spice.load, 1);
    let UnitLocation::InCarrier(carrier) = harvester.location else {
        panic!("replacement should be airlifted") // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    let carryall = late.unit(carrier).unwrap();
    assert_eq!(carryall.movement_target, Some(Target::Building(refinery)));
    assert_eq!(carryall.transport.cargo, [harvester.id]);
    let seeded = random;
    assert_eq!(
        late.ensure_harvester(&assets, owner, view, &mut random),
        Ok(true)
    );
    assert_eq!(seeded, random);
}

#[test]
fn harvester_retry_waits_for_an_aircraft_slot_and_only_debits_an_actual_delivery() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let carrier = FieldKind::from_id(0).unwrap();
    let harvester = FieldKind::from_id(16).unwrap();
    let mut random = GameRandom::new([19, 137, 73]);
    let mut reservations = Vec::new();
    while world.category_space(carrier) {
        reservations.push(
            world
                .create_transport_actor(
                    &assets,
                    owner,
                    carrier,
                    UnitLocation::Reserve,
                    Heading::from_byte(23),
                    &mut random,
                )
                .unwrap()
                .unwrap(),
        );
    }
    let view = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let before = world.units().len();
    assert_eq!(
        world.spawn_transport(&assets, owner, harvester, None, view, &mut random),
        Ok(None)
    );
    assert_eq!(world.houses[owner.id()].harvester_retry, 1);
    world
        .retry_harvester(&assets, owner, view, &mut random)
        .unwrap();
    assert_eq!(world.houses[owner.id()].harvester_retry, 1);
    assert_eq!(world.units().len(), before);

    world
        .release_unit(&assets, reservations.pop().unwrap())
        .unwrap();
    world
        .retry_harvester(&assets, owner, view, &mut random)
        .unwrap();
    assert_eq!(world.houses[owner.id()].harvester_retry, 0);
    let payload = world
        .units()
        .iter()
        .find(|unit| unit.kind == harvester)
        .unwrap();
    let UnitLocation::InCarrier(delivery) = payload.location else {
        panic!("retried harvester should be in transit"); // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    assert_eq!(world.unit(delivery).unwrap().transport.cargo, [payload.id]);
    assert_eq!(payload.spice.load, 1);
    let last = random;
    world
        .retry_harvester(&assets, owner, view, &mut random)
        .unwrap();
    assert_eq!(random, last);
}

#[test]
fn transport_entry_reselects_the_edge_when_the_first_spawn_is_on_screen() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let mut random = GameRandom::new([51, 131, 199]);
    let mut expected = random;
    let mode = u16::from(expected.next_byte() & 3);
    let neutral = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let first = world
        .edge_position(&assets, mode, neutral, &mut expected)
        .unwrap();
    let view = Viewport {
        origin: first.cell().unwrap(),
    };
    let alternate = world
        .edge_position(&assets, mode ^ 3, view, &mut expected)
        .unwrap();
    assert_ne!(first, alternate);
    let aircraft = world
        .spawn_transport(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            None,
            view,
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert_eq!(world.unit(aircraft).unwrap().position(), Some(alternate));
    assert_eq!(random, expected);
}
