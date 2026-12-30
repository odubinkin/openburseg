//! Drive actor and HUD changes through the ordinary publication boundary.
use super::{observe, Battle, Surface};
use openburseg::{
    assets::GameAssets,
    mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, House, MissionDefinition, Order,
        Region, Setup, UnitSpawn,
    },
    presentation::live::{
        navigation::Navigation,
        projection::{DescriptorId, UiRole},
        view::{Mode, ViewPreferences},
        Camera, MissionFrames,
    },
    world::{
        allocation::FieldPresence,
        combat::Shot,
        construction::Product,
        control::{Control, Selection},
        geometry::Position,
        live::RouteProgress,
        scripts::GameRandom,
        traversal::Target,
        UnitId, World,
    },
};
use std::collections::BTreeSet;

/// Verify staged actor, building and HUD changes on a synthetic map.
/// - `assets` Authored resources and selected map size.
pub(crate) async fn run(mut assets: GameAssets) {
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    assets.world_rules.terrain[0].rough = true;
    assets.catalog.fields[10].movement_flags |= 0x10;
    let region = mission.region;
    let margin = region.margin();
    let cell = |x, y| Cell {
        x: x + margin,
        y: y + margin,
    };
    for (owner, kind, at) in [
        (house, 0, cell(20, 23)),
        (house, 26, cell(25, 22)),
        (House::Harkonnen, 9, cell(25, 25)),
    ] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: at,
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
    }
    let frigate = &mut assets.battlefield.animations.fields[26];
    frigate.mode = 1;
    let initial = assets.battlefield.sprites.frigate_variants[0].first;
    assets.battlefield.sprites.slots[usize::from(frigate.base)]
        .frame
        .as_mut()
        .unwrap()
        .pieces[0]
        .tile
        .0 = initial;
    let sprites = &mut assets.battlefield.sprites.slots;
    let mut hostile_marker = sprites[6].graphic.clone().unwrap();
    hostile_marker.bytes.rotate_left(3);
    sprites[29].kind = sprites[6].kind;
    sprites[29].frame = sprites[6].frame.clone();
    sprites[29].graphic = Some(hostile_marker);
    for (i, direction) in assets
        .battlefield
        .animations
        .directions
        .octants
        .iter_mut()
        .enumerate()
    {
        direction.flips = if i.is_multiple_of(2) { 0 } else { 1 };
    }
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.hide_shroud = true;
    let mut rng = GameRandom::new([107, 163, 11]);
    let actor = |kind, owner| {
        world
            .units()
            .iter()
            .find(|u| u.owner == owner && u.kind.id() == kind)
            .unwrap()
            .id
    };
    let (carryall, frigate) = (actor(0, house), actor(26, house));
    let hostile = world
        .units()
        .iter()
        .find(|u| u.owner == House::Harkonnen && u.cell() == Some(cell(25, 25)))
        .unwrap()
        .id;
    let harvester = world
        .create_positioned_ground(
            &assets,
            house,
            FieldKind::from_id(16).unwrap(),
            cell(21, 22),
            Heading::from_byte(0),
            FieldPresence::Deployed,
            &mut rng,
        )
        .unwrap()
        .unwrap();
    world
        .request_combat_order(&assets, harvester, Order::Return as u16)
        .unwrap();
    let tank = world.map.at(cell(23, 26)).unit.unwrap();
    let rough_unit = world.map.at(cell(24, 26)).unit.unwrap();
    let rough_start = world.unit(rough_unit).unwrap().position().unwrap();
    let h = world.unit(harvester).unwrap();
    assert_eq!(h.cell(), Some(cell(21, 22)));
    assert_eq!(world.map.spice_class(&assets, cell(21, 22)), 8);
    assert_eq!(h.order, Order::Return);
    assert!(world
        .map
        .sprite_publication(openburseg::world::map::MissionSprite::Secondary(harvester))
        .is_some());
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner == house && b.kind.id() == 8)
        .unwrap()
        .id;
    let camera = Camera {
        x: i32::from(margin + 19) * 32,
        y: i32::from(margin + 20) * 32,
    };
    let options = ViewPreferences {
        window: (480., 352.),
        dpi: 1.,
        mode: Mode::Extended(1.),
        integer: false,
        ui: 1.,
    };
    let navigation = Navigation::new((52, 62));
    let mut control = Control::default();
    let mut frames = MissionFrames::default();
    frames.request_view(Some(options));
    frames.seed_battlefield(&assets, &world, camera, &control, &navigation, 100, 0);
    let target = Surface::new((480, 352)).unwrap();
    let mut classic = Battle::new(&assets).unwrap();
    let mut wide = Battle::new(&assets).unwrap();
    let mut travel = BTreeSet::new();
    let mut facing = BTreeSet::new();
    let mut forms = BTreeSet::new();
    let mut harvest_cycle = Vec::new();
    let mut hud = BTreeSet::new();
    let mut selection_hud = [0; 2];
    let mut ship_images = BTreeSet::new();
    let mut marker = [false; 64];
    let mut selection = [false; 64];
    let mut notice = [false; 64];
    let mut rough_offsets = BTreeSet::new();
    let mut projectile_visible = false;
    let mut projectile: Option<UnitId> = None;
    let mut dead = false;
    let mut credits = 100;
    for n in 0..64 {
        let previous = control.selection;
        match n {
            1 => {
                control.selection = Some(Selection::Unit(tank));
                world
                    .request_turn(&assets, tank, Heading::from_byte(104), false)
                    .unwrap();
                world
                    .request_turn(&assets, frigate, Heading::from_byte(104), false)
                    .unwrap();
            }
            2 => {
                assert_eq!(
                    world
                        .prepare_live_step(&assets, rough_unit, Some(Target::Cell(cell(25, 26))))
                        .unwrap(),
                    RouteProgress::Started
                );
                assert!(world.unit(rough_unit).unwrap().motion.rough);
            }
            3 => {
                credits = 20;
                let shot = Shot {
                    kind: FieldKind::from_id(20).unwrap(),
                    owner: house,
                    strength: 17,
                    origin: Position::center(cell(23, 24)),
                    target: Target::Cell(cell(28, 24)),
                    source: Some(Target::Unit(tank)),
                    heavy_bullet: false,
                };
                projectile = world.spawn_projectile(&assets, shot, &mut rng).unwrap();
                assert!(projectile.is_some());
            }
            15 => {
                world.reveal_unit(&assets, tank).unwrap();
                world
                    .observe_ground_contact(&assets, hostile, house)
                    .unwrap();
                assert!(world.combat_visible(house, Target::Unit(hostile)));
                control.selection = Some(Selection::Unit(hostile));
            }
            12 => world
                .request_combat_order(&assets, harvester, Order::Guard as u16)
                .unwrap(),
            24 => {
                control.selection = None;
                world.hide_shroud = false;
            }
            25 => world.hide_shroud = true,
            26 => control.selection = Some(Selection::Unit(tank)),
            32 => {
                control.selection = Some(Selection::Unit(tank));
                let health = world.unit(tank).unwrap().health;
                dead = world
                    .damage_unit(&assets, tank, health, false, &mut rng)
                    .unwrap();
            }
            36 => {
                assert!(world.unit(tank).is_some());
                world.finish_unit_death(&assets, tank, &mut rng).unwrap();
            }
            38 => {
                control.selection = Some(Selection::Building(yard));
                assert!(world
                    .request_production(
                        &assets,
                        yard,
                        Product::Structure(BuildingKind::from_id(9).unwrap()),
                        &mut rng
                    )
                    .unwrap());
            }
            40 => {
                assert!(!world.damage_building(&assets, yard, 36).unwrap());
                world.set_building_repair(&assets, yard, true).unwrap();
            }
            58 => {
                let health = world.building(yard).unwrap().health;
                assert!(world.damage_building(&assets, yard, health).unwrap());
                world.demolish_building(&assets, yard).unwrap();
            }
            _ => {}
        }
        if n < 14 {
            world.move_unit(&assets, carryall, 20, &mut rng).unwrap();
            world.turn_unit(&assets, tank).unwrap();
            world.turn_unit(&assets, frigate).unwrap();
        }
        if (2..10).contains(&n) {
            world.move_unit(&assets, rough_unit, 20, &mut rng).unwrap();
            rough_offsets.insert(world.unit(rough_unit).unwrap().motion.rough_offset);
        }
        world.tick_unit_animation(&assets, harvester).unwrap();
        if let Some(id) = projectile.filter(|&id| n > 3 && world.unit(id).is_some()) {
            world.tick_projectile(&assets, id, &mut rng).unwrap();
        }
        if (38..58).contains(&n) {
            world
                .tick_building_state(&assets, yard, 1, camera.viewport(), &mut rng)
                .unwrap();
            world
                .building_economy_tick(&assets, yard, &mut rng)
                .unwrap();
        }
        let elapsed = if n == 31 { 91 } else { 1 };
        world.credit_warning.observe(credits, credits, elapsed);
        world.advance_visual_animations(&assets, 1);
        control.observe_idle_gameplay(&assets, &mut world);
        if previous != control.selection {
            frames.observe_cursor_action(previous, control.selection);
        }
        frames.refresh_cursor(&assets, &world, camera, &control, &navigation);
        frames.finish_input_hud(&assets, &world, &mut control);
        frames.prepare_observed_battlefield(
            &assets,
            &mut world,
            camera,
            &control,
            &navigation,
            credits,
            n,
        );
        frames.observe_battlefield(&assets, &mut world, credits);
        let scene = frames.scene(1).unwrap();
        let view = ViewPreferences {
            ui: if n % 2 == 0 { 0.5 } else { 1.5 },
            ..options
        }
        .project(camera, region)
        .unwrap();
        observe(
            u64::from(n),
            &assets,
            &scene,
            &mut classic,
            &mut wide,
            &target,
            view,
        );
        let has_role = |role| {
            scene
                .sprites()
                .pieces()
                .iter()
                .any(|item| item.id == DescriptorId::Ui(role))
        };
        if has_role(UiRole::Primary) && has_role(UiRole::PrimaryBar) {
            selection_hud[0] += usize::from((4..14).contains(&n));
            selection_hud[1] += usize::from((42..58).contains(&n));
        }
        for (i, item) in scene.sprites().pieces().iter().enumerate() {
            match item.id {
                DescriptorId::UnitBody(id) if id == tank => {
                    facing.insert(item.piece.tile.0);
                }
                DescriptorId::UnitBody(id) if id == carryall => {
                    travel.insert(item.position);
                }
                DescriptorId::UnitBody(id) if Some(id) == projectile => projectile_visible = true,
                DescriptorId::UnitBody(id) if id == frigate => {
                    if let Some(tile) = scene.sprite_tile(&assets, i, 0) {
                        ship_images.insert(*tile.pixels);
                    }
                }
                DescriptorId::UnitSecondary(id) if id == harvester => {
                    let tile = item.piece.tile.0;
                    forms.insert(tile);
                    if harvest_cycle.last() != Some(&tile) {
                        harvest_cycle.push(tile);
                    }
                }
                DescriptorId::BuildingMarker(id, _) if id == yard => marker[n as usize] = true,
                DescriptorId::Ui(UiRole::Selection) => selection[n as usize] = true,
                DescriptorId::Ui(UiRole::Notice) => notice[n as usize] = true,
                DescriptorId::Ui(role) => {
                    hud.insert(role);
                }
                _ => {}
            }
        }
        if n % 12 == 0 {
            macroquad::prelude::next_frame().await;
        }
    }
    assert!(
        dead && world.unit(tank).is_none(),
        "lethal hit followed by release"
    );
    assert!(
        world.building(yard).is_none(),
        "building demolition completed"
    );
    assert!(
        projectile_visible
            && facing.len() >= 2
            && travel.len() >= 2
            && forms.len() == 3
            && !ship_images.is_empty(),
        "actor evidence (projectile, facing, travel, secondary, frigate) = {:?}",
        (
            projectile_visible,
            facing.len(),
            travel.len(),
            forms.len(),
            ship_images.len()
        )
    );
    assert!(harvest_cycle.len() >= 4 && harvest_cycle[0] == harvest_cycle[3]);
    assert!(
        rough_offsets.len() >= 2 && world.unit(rough_unit).unwrap().position() != Some(rough_start)
    );
    assert!(
        marker[40..58].contains(&true) && marker[40..58].contains(&false) && !marker[63],
        "repair marker did not blink and retire"
    );
    assert_eq!(
        [
            selection[1..15].contains(&true),
            selection[15..24].contains(&true),
            selection[25]
        ],
        [true, true, false],
        "friendly, hostile and cleared selection"
    );
    assert!(
        notice[5..31].contains(&true) && !notice[63],
        "low credit pulse and expiry"
    );
    assert!(
        selection_hud[0] > 0 && selection_hud[1] > 0,
        "missing selected unit or building HUD"
    );
    let label = if region == Region::Full {
        "full"
    } else {
        "centered"
    };
    macroquad::prelude::info!("audit actors region={label} observations=64 distinct_facing={} travel={} rough_offsets={} harvester_secondary={} frigate={} hud_roles={}", facing.len(), travel.len(), rough_offsets.len(), forms.len(), ship_images.len(), hud.len());
}
