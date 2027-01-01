use super::*;
use crate::{
    audio::dispatch::Cue,
    mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, MissionDefinition, Order, Setup,
        StructureMode, StructureSpawn, UnitSpawn,
    },
    presentation::live::hud::{Bar, BarKind, SelectedHud},
    world::{
        construction::Upgrade,
        control::{Control, Input, InputResult, Selection},
        refinery::CargoStatus,
        scripts::{GameRandom, Viewport},
        UnitLocation,
    },
};

#[test]
fn native_hud_dynamic_selection_and_quick_commands() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 9).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (kind, x, y, owner) in [
        (8, 20, 20, house),
        (3, 25, 20, house),
        (5, 30, 20, house),
        (9, 35, 20, house),
        (12, 40, 20, house),
        (13, 45, 20, house),
        (2, 20, 26, house),
        (11, 25, 26, house),
        (17, 30, 26, house),
        (12, 35, 26, House::Harkonnen),
    ] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: u16::from(kind),
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    for (kind, owner, x) in [(16, house, 20), (9, house, 25), (3, House::Fremen, 30)] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(128),
            cell: Cell { x, y: 40 },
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
    let ids: Vec<_> = world.buildings().iter().map(|b| b.id).collect();
    let [yard, factory, hightech, windtrap, refinery, repair, palace, starport, silo, enemy] =
        ids[..]
    else {
        panic!("fixture buildings") // coverage-exclude: This diagnostic runs only when the test fails.
    };
    let actors: Vec<_> = world.units().iter().map(|u| u.id).collect();
    let [harvester, tank, fremen] = actors[..] else {
        panic!("fixture units") // coverage-exclude: This diagnostic runs only when the test fails.
    };
    let selected = |w: &World, s| {
        assets.live.selected_hud(
            &assets,
            w,
            &Control {
                selection: Some(s),
                ..Default::default()
            },
        )
    };
    let building = |w: &World, id| selected(w, Selection::Building(id));
    let view = Viewport {
        origin: Cell { x: 16, y: 16 },
    };
    let mut rng = GameRandom::new([1, 2, 3]);
    let h = house.id();
    world.houses[h].technology = u32::MAX;
    world.houses[h].credits = 20000;
    world.houses[h].unit_limit = 77;
    assert_eq!(
        assets
            .live
            .selected_hud(&assets, &world, &Control::default()),
        SelectedHud::default()
    );
    let hostile = building(&world, enemy);
    assert!(hostile.primary_icon.is_some() && hostile.health.is_some());
    assert!(
        hostile.secondary_icon.is_none() && hostile.secondary_bar.is_none() && !hostile.restricted
    );
    world.units[harvester.0].spice.load = 73;
    let cargo = selected(&world, Selection::Unit(harvester));
    assert_eq!(cargo.secondary_bar, Bar::new(73, 100, BarKind::Cargo));
    assert!(cargo.secondary_icon.is_none());
    world.units[harvester.0].spice.load = 0;
    let empty_cargo = selected(&world, Selection::Unit(harvester));
    assert_eq!(empty_cargo.primary_icon, cargo.primary_icon);
    assert_eq!(empty_cargo.health, cargo.health);
    assert!(empty_cargo.secondary_bar.is_none());
    world.units[harvester.0].spice.load = 73;
    assert_eq!(
        selected(&world, Selection::Unit(fremen)).primary_icon,
        Some(94)
    );
    let dead = world.clone();
    world.units[harvester.0].health = 0;
    assert_eq!(
        selected(&world, Selection::Unit(harvester)),
        SelectedHud::default()
    );
    world = dead;

    // Both the selected restriction indicator and B dispatch must
    // use historical category signals before attempting allocation.
    let mut control = Control {
        selection: Some(Selection::Building(factory)),
        ..Default::default()
    };
    let choice = world
        .production_mask(&assets, factory)
        .unwrap()
        .trailing_zeros() as u16;
    assert!(choice < 27);
    world.buildings[factory.0].construction.choice = choice;
    world.houses[h].unit_limit = 0;
    world.tick_building_indicator(&assets, factory);
    let before = world.units().len();
    let before_rng = rng;
    world.sound_cues.clear();
    assert!(building(&world, factory).restricted);
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(world.sound_cues, [Cue::Effect(47)]);
    assert_eq!(world.units().len(), before);
    assert_eq!(rng, before_rng);
    assert!(world
        .building(factory)
        .unwrap()
        .construction
        .production
        .is_none());
    world.houses[h].unit_limit = 77;
    world.field_allocations.availability.ground_blocked = true;
    world.tick_building_indicator(&assets, factory);
    assert!(building(&world, factory).restricted);
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(world.units().len(), before);
    control.refresh_production_gate(&assets, &world);
    assert_eq!(control.production_gate, Some(true));
    world.field_allocations.availability.ground_blocked = false;
    assert!(building(&world, factory).restricted);
    world.tick_building_indicator(&assets, factory);
    assert!(!building(&world, factory).restricted);
    // A capacity change after the input tail must not retroactively
    // change the B gate or the already retained status indicator.
    assert!(control.quick_production_blocked(&assets, &world, factory));
    let before_rng = rng;
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(rng, before_rng);
    assert_eq!(world.units().len(), before);
    control.refresh_production_gate(&assets, &world);
    assert_eq!(control.production_gate, Some(false));
    assert!(!control.quick_production_blocked(&assets, &world, factory));
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Changed
    );
    let duration = assets.catalog.fields[choice as usize].stats.build_duration;
    assert!(building(&world, factory).secondary_bar.is_none());
    world
        .building_economy_tick(&assets, factory, &mut rng)
        .unwrap();
    assert_eq!(
        building(&world, factory).secondary_bar,
        Bar::new(1, duration, BarKind::Production)
    );
    world.buildings[factory.0].construction.credit_blocked = true;
    assert_eq!(
        building(&world, factory).message,
        Some(Message::InsufficientCredits)
    );
    assert_eq!(
        building(&world, factory).secondary_bar,
        Bar::new(1, duration, BarKind::Production)
    );
    world.buildings[factory.0].construction.credit_blocked = false;
    world.buildings[factory.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 0;
    world.buildings[factory.0].cargo_status = CargoStatus::Ready;
    assert_eq!(
        building(&world, factory).message,
        Some(Message::ReadyToDeploy)
    );
    assert!(building(&world, factory).secondary_bar.is_none());
    assert!(building(&world, factory).secondary_icon.is_some());
    world.cancel_production(&assets, factory).unwrap();
    control.production_gate = None;
    world.buildings[factory.0].construction.upgrade = Some(Upgrade {
        remaining: 60,
        paid: 0,
        prior_choice: choice,
    });
    assert_eq!(building(&world, factory).secondary_icon, Some(64));
    assert_eq!(
        building(&world, factory).secondary_bar,
        Bar::new(40, 100, BarKind::Production)
    );
    world.buildings[factory.0].construction.upgrade = None;

    control.selection = Some(Selection::Building(hightech));
    world.field_allocations.availability.aircraft_open = false;
    world.buildings[hightech.0].construction.choice = 0;
    world.sound_cues.clear();
    assert!(building(&world, hightech).restricted);
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(world.sound_cues, [Cue::Effect(47)]);
    assert!(world
        .building(hightech)
        .unwrap()
        .construction
        .production
        .is_none());
    world.field_allocations.availability.aircraft_open = true;

    // Economy widgets preserve source minimum-one and storage scaling.
    world.houses[h].power_used = 0;
    world.houses[h].power_produced = 300;
    assert_eq!(
        building(&world, windtrap).secondary_bar,
        Bar::new(1, 300, BarKind::Countdown)
    );
    world.houses[h].power_used = 500;
    assert_eq!(
        building(&world, windtrap).secondary_bar,
        Bar::new(500, 300, BarKind::Countdown)
    );
    let mut large = world.clone();
    large.houses[h].power_used = 10_000;
    large.houses[h].power_produced = 40_000;
    large.tick_building_indicator(&assets, windtrap);
    assert_ne!(large.building_marker(windtrap), Some(Marker::PowerShortage));
    large.houses[h].power_produced = 70_000;
    assert_eq!(
        building(&large, windtrap).secondary_bar,
        Bar::new(5_000, 35_000, BarKind::Countdown)
    );
    large.power_degradation(&assets, house).unwrap();
    assert_eq!(
        large.buildings[windtrap.0].construction.health_limit,
        assets.catalog.buildings[9].stats.max_health
    );
    world.houses[h].storage = 8000;
    world.houses[h].credits = 4000;
    for id in [refinery, silo] {
        assert_eq!(
            building(&world, id).secondary_bar,
            Bar::new(1000, 2000, BarKind::Cargo)
        );
        assert!(building(&world, id).secondary_icon.is_none());
    }
    world.houses[h].credits = 0;
    assert_eq!(
        building(&world, refinery).secondary_bar,
        Bar::new(1, 2000, BarKind::Cargo)
    );
    world.houses[h].credits = 10000;
    world.enter_repair_bay(&assets, tank, repair).unwrap();
    assert!(matches!(
        world.unit(tank).unwrap().location,
        UnitLocation::InBuilding(_)
    ));
    assert_eq!(
        selected(&world, Selection::Unit(tank)),
        SelectedHud::default()
    );
    assert!(building(&world, repair).secondary_icon.is_some());
    assert!(building(&world, repair).secondary_bar.is_none());
    let total = world.building(repair).unwrap().construction.repair_total;
    world
        .building_economy_tick(&assets, repair, &mut rng)
        .unwrap();
    let remaining = world
        .building(repair)
        .unwrap()
        .construction
        .repair_remaining;
    assert_eq!(
        building(&world, repair).secondary_bar,
        Bar::new(total - remaining, total, BarKind::Production)
    );
    world.release_unit(&assets, tank).unwrap();
    assert!(building(&world, repair).secondary_icon.is_none());
    assert!(building(&world, repair).secondary_bar.is_none());

    // Palace delay covers the icon; the recharge uses the house table.
    let max = assets.world_rules.palace_cooldown[h];
    world.buildings[palace.0].construction.palace.cooldown = max - 1;
    world.buildings[palace.0].construction.palace.delay = 1;
    let hud = building(&world, palace);
    assert_eq!(hud.secondary_icon, Some(94));
    assert!(hud.restricted && hud.secondary_bar.is_none());
    world.palace_tick(&assets, palace, view, &mut rng).unwrap();
    assert_eq!(
        building(&world, palace).secondary_bar,
        Bar::new(1, max, BarKind::Production)
    );
    assert!(!building(&world, palace).restricted);

    let k = FieldKind::from_id(9).unwrap();
    assert_eq!(
        world
            .starport_order_batch(&assets, starport, &[(k, 1, 0)], &mut rng)
            .unwrap(),
        1
    );
    let delay = assets.world_rules.starport_delay[h];
    world.starport.delivery_timer[h] = delay - 10;
    assert_eq!(
        building(&world, starport).secondary_bar,
        Bar::new(10, delay, BarKind::Countdown)
    );
    assert!(building(&world, starport).secondary_icon.is_none());
    assert!(building(&world, yard).primary_icon.is_some());
    // The source relation budget excludes dedicated terrain reservations.
    // Populate only the active relation count; no placement is exercised here.
    while world.map_allocation_budget() > 0 {
        let mut occupied = world.building(enemy).unwrap().clone();
        occupied.id = BuildingId(world.buildings.len());
        world.buildings.push(occupied);
    }
    assert_eq!(world.map_allocation_budget(), 0);
    world.tick_building_indicator(&assets, yard);
    world.houses[h].technology = u32::MAX;
    world.houses[h].credits = 20000;
    control.selection = Some(Selection::Building(yard));
    world.buildings[yard.0].construction.choice = 9;
    world.sound_cues.clear();
    assert!(building(&world, yard).restricted);
    assert_eq!(
        control
            .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(world.sound_cues, [Cue::Effect(47)]);
    for choice in [1, 14] {
        world.buildings[yard.0].construction.choice = choice;
        assert!(!building(&world, yard).restricted);
        assert_eq!(
            control
                .apply_with_panel_entry(&assets, &mut world, &mut rng, Input::B, view, true)
                .unwrap(),
            InputResult::Changed
        );
        assert_eq!(
            world
                .building(yard)
                .unwrap()
                .construction
                .production
                .unwrap()
                .product,
            Product::Structure(BuildingKind::from_id(choice).unwrap())
        );
        assert_eq!(world.map_allocation_budget(), 0);
        world.cancel_production(&assets, yard).unwrap();
    }
    assert_eq!(
        assets
            .live
            .selected_hud(&assets, &world, &Control::default()),
        SelectedHud::default()
    );
}

#[test]
fn restricted_upgrade_keeps_the_prior_indicator_until_an_input_gate_overrides_it() {
    use crate::presentation::live::hud::HudBarHistory;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let construction = &mut world.buildings[yard.0].construction;
    construction.upgrade = Some(Upgrade {
        remaining: 57,
        paid: 0,
        prior_choice: construction.choice,
    });
    construction.restriction = Some(Restriction::Structures);
    let mut control = Control {
        selection: Some(Selection::Building(yard)),
        ..Control::default()
    };
    let mut hud = HudBarHistory::default();
    assert!(
        assets
            .live
            .selected_hud(&assets, &world, &control)
            .restricted
    );
    hud.refresh_world(&assets, &world, &control, false);
    assert!(!hud.restricted());
    assert_eq!(hud.visible()[1], Bar::new(43, 100, BarKind::Production));

    control.production_gate = Some(true);
    hud.refresh_world(&assets, &world, &control, false);
    assert!(hud.restricted());
    control.production_gate = None;
    hud.refresh_world(&assets, &world, &control, false);
    assert!(hud.restricted());
    world.buildings[yard.0].construction.restriction = None;
    hud.refresh_world(&assets, &world, &control, false);
    assert!(!hud.restricted());

    control.selection = Some(Selection::Building(crate::world::BuildingId(
        world.buildings.len(),
    )));
    assert_eq!(
        assets.live.selected_hud(&assets, &world, &control),
        SelectedHud::default()
    );
    hud.refresh_world(&assets, &world, &control, true);
    assert_eq!(hud.visible(), [None; 2]);
}
