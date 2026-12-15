//! Selection history and product panels over an authored campaign.

use super::*;

mod panel_admission;
mod placement_boundaries;
mod unit_actions;

const OWNER: House = House::Atreides;
const YARD: Cell = Cell { x: 27, y: 24 };
const POWER: Cell = Cell { x: 30, y: 27 };

#[test]
fn losing_the_commanded_unit_restores_the_anchor_before_its_death_script_runs() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let mut random = GameRandom::new([44, 173, 92]);
    let mut control = Control::default();
    let view = Viewport { origin: cell };
    let revision = world.field_selection_revision(actor);
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(cell),
            view,
            true
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(world.clicked_cell(), cell);
    assert_eq!(control.selection, Some(Selection::Unit(actor)));
    world.observe_selection_marker(control.selection);
    assert!(world.selection_marker_motion_held());

    control
        .change_mode(&assets, &mut world, ControlMode::CommandTarget)
        .unwrap();
    assert_eq!(world.control_anchor(), cell);
    control
        .change_mode(&assets, &mut world, ControlMode::Inactive)
        .unwrap();
    assert_eq!(control.selection, None);
    assert_eq!(world.selected_cell(), cell);
    control.selection = Some(Selection::Unit(actor));
    control
        .change_mode(&assets, &mut world, ControlMode::CommandTarget)
        .unwrap();
    let health = world.unit(actor).unwrap().health;
    assert_eq!(
        world.damage_unit(&assets, actor, health, false, &mut random),
        Ok(true)
    );
    assert_eq!(world.control_mode(), ControlMode::Normal);
    assert_eq!(world.selected_cell(), cell);
    assert!(world.command_death_cleared_selection(actor));
    assert!(world.field_selection_revision(actor) > revision);
    assert!(world.map.at(cell).unit.is_some());
    control.reconcile(&world);
    assert_eq!(control.selection, None);
}

#[test]
fn restored_building_selection_uses_the_prior_owned_object_and_survives_until_demolition() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let own = world.map.at(YARD).building.unwrap();
    let rival = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
    let mut control = Control {
        selection: Some(Selection::Building(rival)),
        retained_building: Some(rival),
        previous_building: Some(own),
        ..Control::default()
    };
    control.restore(&world);
    assert_eq!(control.selection, Some(Selection::Building(own)));
    assert_eq!(control.reselected_destroying_building, None);

    let health = world.building(own).unwrap().health;
    assert_eq!(world.damage_building(&assets, own, health), Ok(true));
    control.restore(&world);
    control.reconcile(&world);
    assert_eq!(control.reselected_destroying_building, Some(own));
    assert_eq!(control.selection, Some(Selection::Building(own)));

    world.demolish_building(&assets, own).unwrap();
    control.reconcile(&world);
    assert_eq!(control.retained_building, None);
    assert_eq!(control.previous_building, None);
    assert_eq!(control.selection, None);
    control.restore(&world);
    assert_eq!(control.selection, None);
}

#[test]
fn selected_cell_snaps_to_building_origins_except_in_shroud_and_placement_mode() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let footprint = world
        .building(yard)
        .unwrap()
        .footprint
        .iter()
        .copied()
        .find(|&cell| cell != YARD)
        .unwrap();
    world.map.at_mut(footprint).overlay = assets.world_rules.fog[15];
    world.select_control_cell(&assets, footprint);
    assert_eq!(world.selected_cell(), footprint);
    world.map.at_mut(footprint).overlay = 0;
    world.select_control_cell(&assets, footprint);
    assert_eq!(world.selected_cell(), YARD);
    world.select_control_cell(&assets, Cell { x: 64, y: 15 });
    assert_eq!(world.selected_cell(), YARD);

    assert_eq!(
        world.change_control_mode(&assets, ControlMode::CommandTarget, None),
        Ok(false)
    );
    assert_eq!(world.control_mode(), ControlMode::CommandTarget);
    assert_eq!(world.control_anchor(), YARD);
    world.select_control_cell(&assets, POWER);
    assert_eq!(world.selected_cell(), YARD);
    let kind = BuildingKind::from_id(9).unwrap();
    world.check_control_placement(&assets, kind, YARD);
    assert_eq!(
        world.change_control_mode(&assets, ControlMode::BuildingPlacement, None),
        Ok(false)
    );
    assert_eq!(world.control_mode(), ControlMode::BuildingPlacement);
    world.select_control_cell(&assets, footprint);
    assert_eq!(world.selected_cell(), footprint);
    assert_eq!(
        world.checked_placement(),
        Some((kind, world.placement(&assets, OWNER, kind, footprint)))
    );
    assert_eq!(
        world.change_control_mode(&assets, ControlMode::Normal, None),
        Ok(false)
    );
    assert_eq!(world.control_mode(), ControlMode::Normal);
    assert_eq!(world.selected_cell(), YARD);
}

#[test]
fn captured_yard_progress_uses_its_reserved_product_and_hud_observes_completion_once() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let kind = BuildingKind::from_id(9).unwrap();
    let mut random = GameRandom::new([68, 28, 197]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(kind), &mut random),
        Ok(true)
    );
    world.buildings[yard.0].construction.faction = House::Ordos;
    world.buildings[yard.0].construction.choice = 0;
    let control = Control {
        selection: Some(Selection::Building(yard)),
        ..Control::default()
    };
    let power = world.map.at(POWER).building.unwrap();
    world.buildings[power.0].construction.faction = House::Ordos;
    assert_eq!(world.captured_product_kind(world.building(power).unwrap()), None);
    assert_eq!(
        world.captured_product_kind(world.building(yard).unwrap()),
        Some(9)
    );
    let order = world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap();
    order.remaining = 0;
    world.buildings[yard.0].construction.credit_blocked = true;
    world.observe_selected_production_status(&control);
    assert!(!world.building(yard).unwrap().construction.production.unwrap().completion_observed);
    world.buildings[yard.0].construction.credit_blocked = false;
    assert!(world.selected_active_production(&control).is_some());
    world.observe_selected_production_status(&control);
    let producer = world.building(yard).unwrap();
    assert_eq!(producer.construction.choice, 9);
    assert!(
        producer
            .construction
            .production
            .unwrap()
            .completion_observed
    );
    assert!(world.selected_active_production(&control).is_none());
    assert!(world.ordinary_product_grid(&assets, yard).contains(&-3));
}

#[test]
fn damaged_facility_details_and_edge_target_selection_use_their_displayed_state() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let power = world.map.at(POWER).building.unwrap();
    assert!(world
        .ordinary_product_grid(&assets, BuildingId(usize::MAX / 2))
        .is_empty());
    assert_eq!(panel_kind(14), None);
    world.buildings[power.0].health = assets.catalog.buildings[9].stats.max_health - 12;
    assert_eq!(world.ordinary_product_grid(&assets, power), [-1, -2, -5]);
    let detail = world.product_detail(&assets, power, -2).unwrap();
    assert_eq!(detail.family, Family::Building);
    assert_eq!(detail.picture, 9);
    assert!(detail.damage);
    world.set_building_repair(&assets, power, true).unwrap();
    assert_eq!(world.ordinary_product_grid(&assets, power), [-1, -2, -3]);

    let nearby = Cell { x: 22, y: 26 };
    let unit = Cell { x: 23, y: 26 };
    assert_eq!(nearest(&assets, &world, nearby), unit);
    assert_eq!(nearest(&assets, &world, POWER), POWER);
    world.map.at_mut(nearby).ground = 143;
    assert_eq!(nearest(&assets, &world, nearby), nearby);
    assert_eq!(
        nearest(&assets, &world, Cell { x: 0, y: 0 }),
        Cell { x: 0, y: 0 }
    );
}

#[test]
fn fog_blocks_new_selection_but_inspection_switches_between_visible_units_without_orders() {
    use crate::{
        audio::dispatch::Cue, mission::Heading, presentation::live::Camera,
        world::allocation::FieldPresence,
    };

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let mut random = GameRandom::new([77, 113, 161]);
    let infantry_cell = Cell { x: 34, y: 35 };
    let rival_cell = Cell { x: 39, y: 35 };
    let infantry = world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(3).unwrap(),
            infantry_cell,
            Heading::from_byte(88),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let rival = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(9).unwrap(),
            rival_cell,
            Heading::from_byte(72),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.reveal_radius(&assets, rival_cell, 2).unwrap();
    assert!(world.combat_visible(OWNER, Target::Unit(rival)));
    let fog = *assets.world_rules.fog.iter().max().unwrap();
    world.map.at_mut(YARD).overlay = fog;
    world.map.at_mut(infantry_cell).overlay = fog - 3;
    world.map.at_mut(rival_cell).overlay = 0;
    assert!(!selectable(&assets, &world, YARD));
    assert!(selectable(&assets, &world, infantry_cell));
    let viewport = Camera::new(&world).viewport();
    let click = |world: &mut World, control: &mut Control, random: &mut GameRandom, cell| {
        control.apply_with_panel_entry(&assets, world, random, Input::A(cell), viewport, true)
    };

    let mut control = Control::default();
    assert_eq!(
        click(&mut world, &mut control, &mut random, YARD),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.selection, None);
    assert_eq!(
        click(&mut world, &mut control, &mut random, infantry_cell),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Unit(infantry)));
    assert!(world
        .sound_cues
        .ends_with(&[Cue::Effect(38), Cue::Effect(17)]));

    let mut control = Control::default();
    assert_eq!(
        click(&mut world, &mut control, &mut random, rival_cell),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Unit(rival)));
    world.sound_cues.clear();
    assert_eq!(
        click(&mut world, &mut control, &mut random, rival_cell),
        Ok(InputResult::Changed)
    );
    assert!(world.sound_cues.is_empty());
    let infantry_order = world.unit(infantry).unwrap().order;
    let rival_order = world.unit(rival).unwrap().order;
    assert_eq!(
        click(&mut world, &mut control, &mut random, infantry_cell),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Unit(infantry)));
    assert_eq!(world.sound_cues, [Cue::Effect(38)]);
    assert_eq!(world.unit(infantry).unwrap().order, infantry_order);
    assert_eq!(world.unit(rival).unwrap().order, rival_order);
}

#[test]
fn starport_repair_cards_apply_only_when_available_and_leave_the_market_consistent() {
    use crate::{
        mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn},
        presentation::live::Camera,
    };
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.buildings[11].stats.flags |= 2;
    let origin = Cell { x: 26, y: 31 };
    let kind = BuildingKind::from_id(11).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind,
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 35,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    mission.setup.push(Setup::StarportStock {
        kind: FieldKind::from_id(9).unwrap(),
        quantity: Some(3),
    });
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = world.map.at(origin).building.unwrap();
    assert!(world.ordinary_product_grid(&assets, id).is_empty());
    assert!(world.product_detail(&assets, id, 7).is_none());
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([79, 113, 179]);
    let mut control = Control::default();
    let mut apply = |world: &mut World, control: &mut Control, input| {
        control.apply_with_panel_entry(&assets, world, &mut random, input, viewport, true)
    };
    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Ok(InputResult::Panel)
    );
    for invalid in [Input::A(YARD), Input::Product(31), Input::Product(32)] {
        assert_eq!(
            apply(&mut world, &mut control, invalid),
            Ok(InputResult::Rejected)
        );
        assert_eq!(control.panel, Some(id));
    }
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(29)),
        Ok(InputResult::Changed)
    );
    assert!(!world.building(id).unwrap().construction.repairing);
    assert_eq!(control.panel, None);
    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Ok(InputResult::Panel)
    );
    world.buildings[id.0].health -= 11;
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(29)),
        Ok(InputResult::Changed)
    );
    assert!(world.building(id).unwrap().construction.repairing);
    assert_eq!(control.panel, None);
    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(30)),
        Ok(InputResult::Changed)
    );
    assert!(!world.building(id).unwrap().construction.repairing);
    assert_eq!(control.panel, None);
    assert_eq!(
        apply(&mut world, &mut control, Input::B),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.production_gate, Some(true));

    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Ok(InputResult::Panel)
    );
    let account = &mut world.houses[OWNER.id()];
    account.credits = 0;
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(9)),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(id));
    assert_eq!(world.starport_stock[9], Some(3));
    world.houses[OWNER.id()].credits = 2500;
    let price = i32::from(world.starport.row(9).unwrap().price);
    let mut missing_program = crate::test_fixtures::assets();
    assert!(
        missing_program
            .programs
            .remove(&crate::emc::Module::Unit)
            .is_some()
    );
    let mut failed_random = GameRandom::new([81, 173, 91]);
    let saved = failed_random;
    assert_eq!(
        control.apply_with_panel_entry(
            &missing_program,
            &mut world,
            &mut failed_random,
            Input::Product(9),
            viewport,
            true,
        ),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(control.panel, Some(id));
    assert_eq!(world.starport_stock[9], Some(3));
    assert_eq!(world.houses[OWNER.id()].credits, 2500);
    assert_eq!(failed_random, saved);
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(9)),
        Ok(InputResult::Changed)
    );
    assert!(control.panel.is_none());
    assert_eq!(world.starport_stock[9], Some(2));
    assert_eq!(world.houses[OWNER.id()].credits, 2500 - price);
    let order = world.starport.pending[OWNER.id()][0];
    assert!(world.unit(order).unwrap().transport.ordered);

    let health = world.building(id).unwrap().health;
    world.damage_building(&assets, id, health).unwrap();
    control.restore(&world);
    assert_eq!(control.selection, Some(Selection::Building(id)));
    assert_eq!(
        apply(&mut world, &mut control, Input::A(origin)),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(control.panel, None);
}

#[test]
fn a_damaged_facility_can_begin_and_cancel_repairs_from_its_panel() {
    use crate::{audio::dispatch::Cue, presentation::live::Camera};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let id = world.map.at(POWER).building.unwrap();
    let credits = world.houses[OWNER.id()].credits;
    let health = world.building(id).unwrap().health - 13;
    world.buildings[id.0].health = health;
    let viewport = Camera::new(&world).viewport();
    let mut control = Control::default();
    let seed = GameRandom::new([81, 29, 167]);
    let mut random = seed;
    let mut apply = |world: &mut World, control: &mut Control, input| {
        control.apply_with_panel_entry(&assets, world, &mut random, input, viewport, true)
    };
    assert_eq!(
        apply(&mut world, &mut control, Input::A(POWER)),
        Ok(InputResult::Changed)
    );
    for (choice, repairing) in [(-2, true), (-3, false)] {
        assert_eq!(
            apply(&mut world, &mut control, Input::A(POWER)),
            Ok(InputResult::Panel)
        );
        assert_eq!(
            apply(&mut world, &mut control, Input::Product(choice)),
            Ok(InputResult::Changed)
        );
        let facility = world.building(id).unwrap();
        assert_eq!(facility.construction.repairing, repairing);
        assert!(facility.construction.production.is_none());
        assert_eq!(facility.health, health);
        assert_eq!(world.houses[OWNER.id()].credits, credits);
        assert_eq!(control.panel, None);
        assert_eq!(control.selection, Some(Selection::Building(id)));
        assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(38)));
    }
    assert_eq!(random, seed);
}

#[test]
fn building_selection_keeps_unavailable_panels_closed_and_resets_a_unique_yard_choice() {
    use crate::mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn};

    let assets = crate::test_fixtures::assets();
    let outpost = Cell { x: 29, y: 34 };
    let market = Cell { x: 33, y: 39 };
    let hostile = Cell { x: 45, y: 43 };
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    for (kind, cell) in [(6, outpost), (11, market)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: OWNER,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: 60 + kind,
                declared_health: HealthRatio::from_raw(256),
            },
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
    let yard = world.map.at(YARD).building.unwrap();
    let external = world.map.at(hostile).building.unwrap();
    let outpost_id = world.map.at(outpost).building.unwrap();
    world.buildings[yard.0].construction.choice = 11;
    let mut control = Control {
        selection: Some(Selection::Unit(
            world.map.at(Cell { x: 23, y: 26 }).unit.unwrap(),
        )),
        ..Control::default()
    };
    let viewport = Viewport { origin: YARD };
    let mut random = GameRandom::new([82, 113, 207]);
    let mut apply = |world: &mut World, control: &mut Control, input| {
        control.apply_with_panel_entry(&assets, world, &mut random, input, viewport, true)
    };
    assert_eq!(
        apply(&mut world, &mut control, Input::B),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        control.selection,
        control.previous_building.map(Selection::Building)
    );
    control.selection = None;
    control.retained_building = None;
    assert_eq!(
        apply(&mut world, &mut control, Input::A(YARD)),
        Ok(InputResult::Changed)
    );
    assert_eq!(world.building(yard).unwrap().construction.choice, 1);

    for (cell, id) in [(hostile, external), (outpost, outpost_id)] {
        world.map.at_mut(cell).overlay = 0;
        assert_eq!(
            apply(&mut world, &mut control, Input::A(cell)),
            Ok(InputResult::Changed)
        );
        assert_eq!(
            apply(&mut world, &mut control, Input::A(cell)),
            Ok(InputResult::Changed)
        );
        assert_eq!(control.selection, Some(Selection::Building(id)));
        assert_eq!(control.panel, None);
    }
    assert!(control.clear_secondary_hud);
    assert!(world.ordinary_product_grid(&assets, outpost_id).is_empty());
    assert!(!world.product_accepts(&assets, external, -1));
    assert!(!world.product_accepts(&assets, BuildingId(usize::MAX), -1));
}

#[test]
fn a_factory_without_unlocked_products_resets_its_previous_choice() {
    use crate::{
        mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn},
        presentation::live::Camera,
    };

    let assets = crate::test_fixtures::assets();
    let origin = Cell { x: 34, y: 37 };
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 1).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(5).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 41,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let factory = world.map.at(origin).building.unwrap();
    assert_eq!(world.production_mask(&assets, factory), Some(0));
    world.buildings[factory.0].construction.choice = 1;
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([57, 131, 89]);
    let mut control = Control::default();
    let mut select = |control: &mut Control, world: &mut World| {
        control.apply_with_panel_entry(
            &assets,
            world,
            &mut random,
            Input::A(origin),
            viewport,
            true,
        )
    };
    assert_eq!(select(&mut control, &mut world), Ok(InputResult::Changed));
    assert_eq!(world.building(factory).unwrap().construction.choice, 1);
    assert_eq!(select(&mut control, &mut world), Ok(InputResult::Panel));
    assert_eq!(control.panel, Some(factory));
    assert_eq!(world.building(factory).unwrap().construction.choice, 0);
    assert_eq!(world.ordinary_product_grid(&assets, factory), [-1, -4, -5]);
}

#[test]
fn detached_construction_cannot_be_placed_again_or_discarded_by_deselecting() {
    use crate::presentation::live::Camera;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let kind = BuildingKind::from_id(9).unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([79, 113, 179]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(kind), &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    let order = world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap();
    order.remaining = 0;
    order.structure = None;
    let mut control = Control {
        selection: Some(Selection::Building(yard)),
        retained_building: Some(yard),
        ..Control::default()
    };
    let site = (0..4096)
        .map(|index| Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        })
        .find(|&cell| world.placement(&assets, OWNER, kind, cell).valid)
        .unwrap();
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(site),
            viewport,
            true
        ),
        Ok(InputResult::PlacementRejected)
    );
    assert!(world.map.at(site).building.is_none());
    assert!(
        world
            .allocated_building(child)
            .unwrap()
            .construction
            .deferred
    );
    let retained = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert!(retained.completion_observed);
    assert_eq!(retained.structure, None);
    assert_eq!(control.ready_placement(&world), Some((yard, kind)));
    assert_eq!(
        control.apply_with_panel_entry(&assets, &mut world, &mut random, Input::B, viewport, true),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, None);
    assert_eq!(control.retained_building, None);
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_some());
}

#[test]
fn control_restores_the_owned_yard_and_checks_product_commands_at_the_input_boundary() {
    use crate::{audio::dispatch::Cue, presentation::live::Camera};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let enemy = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([51, 91, 217]);
    let mut control = Control {
        selection: Some(Selection::Building(enemy)),
        retained_building: Some(enemy),
        previous_building: Some(yard),
        ..Control::default()
    };
    let mut apply = |world: &mut World, control: &mut Control, input| {
        control.apply_with_panel_entry(&assets, world, &mut random, input, viewport, true)
    };
    assert_eq!(
        apply(&mut world, &mut control, Input::B),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Building(yard)));
    assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(38)));
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(7)),
        Ok(InputResult::Rejected)
    );
    assert_eq!(
        apply(&mut world, &mut control, Input::A(Cell { x: 0, y: 0 })),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.selection, Some(Selection::Building(yard)));
    world.buildings[yard.0].construction.choice = 9;
    control.set_production_gate(true);
    assert_eq!(
        apply(&mut world, &mut control, Input::B),
        Ok(InputResult::Rejected)
    );
    assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(47)));
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());

    assert_eq!(
        apply(&mut world, &mut control, Input::A(YARD)),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        apply(&mut world, &mut control, Input::Product(-4)),
        Ok(InputResult::Rejected)
    );
    assert_eq!(
        apply(&mut world, &mut control, Input::A(POWER)),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(yard));
    assert_eq!(
        apply(&mut world, &mut control, Input::B),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.panel, None);
}

#[test]
fn placing_a_finished_refinery_dispatches_a_harvester_with_the_new_facility_as_home() {
    use crate::{mission::Heading, presentation::live::Camera, world::UnitLocation};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let refinery = BuildingKind::from_id(12).unwrap();
    let viewport = Camera::new(&world).viewport();
    let site = (0..4096)
        .map(|index| Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        })
        .find(|&cell| world.placement(&assets, OWNER, refinery, cell).valid)
        .unwrap();
    let mut random = GameRandom::new([57, 81, 209]);
    let before = world.units().len();
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(refinery), &mut random),
        Ok(true),
    );
    world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 0;
    let mut control = Control {
        selection: Some(Selection::Building(yard)),
        retained_building: Some(yard),
        ..Control::default()
    };
    let mut no_aircraft = world.clone();
    let mut blocked_control = control.clone();
    let mut blocked_random = random;
    let carryall = FieldKind::from_id(0).unwrap();
    while no_aircraft.field_capacity_available(carryall) {
        assert!(
            no_aircraft
                .create_transport_actor(
                    &assets,
                    OWNER,
                    carryall,
                    UnitLocation::Reserve,
                    Heading::from_byte(0),
                    &mut blocked_random,
                )
                .unwrap()
                .is_some()
        );
    }
    let count = no_aircraft.units().len();
    assert_eq!(
        blocked_control.apply_with_panel_entry(
            &assets,
            &mut no_aircraft,
            &mut blocked_random,
            Input::A(site),
            viewport,
            true,
        ),
        Ok(InputResult::Changed)
    );
    let placed = no_aircraft.map.at(site).building.unwrap();
    assert_eq!(no_aircraft.building(placed).unwrap().kind, refinery);
    assert_eq!(no_aircraft.units().len(), count);
    assert_eq!(no_aircraft.houses[OWNER.id()].harvester_retry, 1);

    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(site),
            viewport,
            true,
        ),
        Ok(InputResult::Changed)
    );
    let id = world.map.at(site).building.unwrap();
    assert_eq!(world.building(id).unwrap().kind, refinery);
    assert!(control.ready_placement(&world).is_none());
    let cargo = world.units()[before..]
        .iter()
        .find(|unit| unit.kind.id() == 16)
        .unwrap();
    assert_eq!(cargo.home, Some(Target::Building(id)));
    let UnitLocation::InCarrier(carrier) = cargo.location else {
        panic!("the refinery's first harvester must be travelling as cargo"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_eq!(
        world.unit(carrier).unwrap().movement_target,
        Some(Target::Cell(Cell {
            x: site.x + 2,
            y: site.y + 1
        })),
    );
}

#[test]
fn captured_vehicle_factory_reads_the_child_in_its_cargo_slot() {
    use crate::mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn};

    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 33, y: 34 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(4).unwrap(),
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 49,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = world.map.at(site).building.unwrap();
    let product = Product::Field(FieldKind::from_id(9).unwrap());
    let mut rng = GameRandom::new([53, 83, 207]);
    assert_eq!(
        world.request_production(&assets, id, product, &mut rng),
        Ok(true)
    );
    let child = world.building(id).unwrap().access.occupant.unwrap();
    let factory = &mut world.buildings[id.0];
    factory.construction.faction = House::Ordos;
    factory.construction.choice = 11;
    let control = Control {
        selection: Some(Selection::Building(id)),
        ..Control::default()
    };
    world.observe_selected_production_status(&control);
    assert_eq!(world.building(id).unwrap().construction.choice, 9);

    world.release_unit(&assets, child).unwrap();
    assert_eq!(
        world.captured_product_kind(world.building(id).unwrap()),
        None
    );
}

#[test]
fn vehicle_click_distinguishes_an_available_repair_bay_a_busy_bay_and_an_enemy_structure() {
    use crate::{
        mission::{HealthRatio, MissionDefinition, Order, Setup, StructureMode, StructureSpawn},
        presentation::live::Camera,
    };

    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    let bay_cell = Cell { x: 39, y: 33 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(13).unwrap(),
        cell: bay_cell,
        mode: StructureMode::FindOrCreate {
            scenario_id: 63,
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
    let tank = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let blocker = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let bay = world.map.at(bay_cell).building.unwrap();
    let enemy_cell = Cell { x: 45, y: 43 };
    let enemy = world.map.at(enemy_cell).building.unwrap();
    let viewport = Camera::new(&world).viewport();

    for (occupied, cell, order, building) in [
        (false, bay_cell, Order::Retreat, bay),
        (true, bay_cell, Order::AreaGuard, bay),
        (false, enemy_cell, Order::Move, enemy),
    ] {
        let mut world = world.clone();
        if occupied {
            world.buildings[bay.0].access.occupant = Some(blocker);
        }
        let mut rng = GameRandom::new([83, 97, 209]);
        let mut control = Control {
            selection: Some(Selection::Unit(tank)),
            retained_building: Some(bay),
            ..Control::default()
        };
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut rng,
                Input::A(cell),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
        let actor = world.unit(tank).unwrap();
        assert_eq!(actor.order, order);
        assert_eq!(actor.movement_target, Some(Target::Building(building)));
        if order == Order::Retreat {
            assert_eq!(world.building(bay).unwrap().access.reserved_for, Some(tank));
            assert_eq!(actor.attack_target, None);
        } else {
            assert_eq!(actor.attack_target, Some(Target::Building(building)));
            assert_eq!(world.building(bay).unwrap().access.reserved_for, None);
        }
        assert_eq!(control.selection, Some(Selection::Building(bay)));
    }
}
