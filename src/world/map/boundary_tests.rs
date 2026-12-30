//! Map edge, terrain, and shared animation capacity behavior.

use super::*;

#[test]
fn wall_masks_and_shroud_refresh_preserve_distinct_packed_edges() {
    let last = SIDE as u8 - 1;
    let corner = Cell { x: 0, y: 0 };
    let east = Cell { x: 1, y: 0 };
    let south = Cell { x: 0, y: 1 };
    assert_eq!(
        wall_neighbors(corner),
        [None, Some(east), Some(south), None]
    );
    let end_of_first_row = Cell { x: last, y: 0 };
    assert_eq!(wall_neighbors(end_of_first_row)[1], Some(south));

    assert!(WorldMap::shroud_refresh_cells(corner).eq([
        corner,
        east,
        Cell { x: last, y: last },
        Cell { x: 0, y: last },
        south,
    ]));
}
use crate::{
    battlefield::animation::Keyframe,
    mission::{BuildingKind, FieldKind, Heading, HealthRatio, Order, StructureMode, UnitSpawn},
    test_fixtures,
    world::{combat::ImpactCue, geometry::Position, scripts::GameRandom, traversal::Target, World},
};

#[test]
fn map_object_queries_accept_empty_cells_and_reject_off_map_coordinates() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let site = Cell { x: 32, y: 35 };
    let tile = TerrainCell::unoccupied(67, 21, true);
    assert_eq!((tile.ground, tile.overlay, tile.revealed), (67, 21, true));
    assert!(!tile.has_registered_object());
    *world.map.at_mut(site) = tile;
    assert_eq!(world.map.object_at(site), None);
    let yard = Cell { x: 27, y: 24 };
    let id = world.map.building_at(yard).unwrap();
    assert_eq!(world.map.object_at(yard), Some(Target::Building(id)));
    for invalid in [Cell { x: 64, y: 35 }, Cell { x: 32, y: 64 }] {
        assert_eq!(world.map.object_at(invalid), None);
    }
}

#[test]
fn scenario_map_selection_reports_a_missing_template() {
    let battlefield = test_fixtures::battlefield();
    let mut mission = test_fixtures::mission(House::Atreides, 5, vec![]);
    mission.map_id = 2;
    let error =
        WorldMap::from_template(&mission, &battlefield, &WorldRules::synthetic()).unwrap_err();
    assert_eq!(error.to_string(), "world map: missing map template");
}

#[test]
fn a_wide_scenario_unit_reveals_the_corner_without_wrapping_its_footprint() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let kind = FieldKind::from_id(9).unwrap();
    let corner = Cell { x: 0, y: 0 };
    assets.world_rules.fields[kind.id()].width = 15;
    assets.world_rules.fields[kind.id()].sight = 0;
    let mission = test_fixtures::mission(
        owner,
        5,
        vec![Setup::Unit(UnitSpawn {
            owner,
            kind,
            cell: corner,
            health: HealthRatio::from_raw(256),
            heading: Heading::from_byte(80),
            order: Order::Guard,
        })],
    );
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    assert_eq!(world.map.at(corner).unit, Some(world.units()[0].id));
    for inside in [
        corner,
        Cell { x: 1, y: 0 },
        Cell { x: 0, y: 1 },
        Cell { x: 1, y: 1 },
    ] {
        assert!(world.map.at(inside).revealed);
    }
    assert!(!world.map.at(Cell { x: 63, y: 0 }).revealed);
    assert!(!world.map.at(Cell { x: 0, y: 63 }).revealed);
}

#[test]
fn terrain_spice_probes_skip_exterior_rings_and_reject_invalid_spread_radii() {
    let assets = test_fixtures::assets();
    let mission = test_fixtures::mission(House::Atreides, 5, vec![]);
    let mut map =
        WorldMap::from_template(&mission, &assets.battlefield, &assets.world_rules).unwrap();
    map.region = Region::Centered;
    let edge = Cell { x: 16, y: 16 };
    map.at_mut(edge).ground = 83;
    map.at_mut(edge).overlay = 0;
    assert_eq!(
        map.find_spice(&assets, Cell { x: 14, y: 16 }, 3),
        Some(edge)
    );
    let mut random = GameRandom::new([31, 81, 173]);
    let seed = random;
    let before = map.clone();
    for radius in [0, -65, 65] {
        assert!(!map.spread_spice(&assets, edge, radius, &mut random));
    }
    assert_eq!(random, seed);
    assert_eq!(map, before);
    let address = 255 * 64 - 2;
    let bytes = map.original_ground[CELL_COUNT - 4..][..2]
        .try_into()
        .unwrap();
    assert_eq!(
        map.northern_restoration_material(address),
        Some(u16::from_be_bytes(bytes))
    );
    assert_eq!(map.northern_restoration_material(address + 1), None);
    assert_eq!(map.northern_restoration_material(address + 2), None);
}

#[test]
fn scenario_concrete_clips_at_the_map_edge_and_wall_updates_preserve_protected_tiles() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mission = test_fixtures::mission(owner, 5, vec![]);
    let rules = &assets.world_rules;
    let mut map = WorldMap::from_template(&mission, &assets.battlefield, rules).unwrap();
    let origin = Cell { x: 62, y: 31 };
    let mut shape = assets.battlefield.animations.footprints[0].clone();
    shape.cells = vec![(0, 0), (2, 0)];
    let spawn = StructureSpawn {
        owner,
        kind: BuildingKind::from_id(1).unwrap(),
        cell: origin,
        mode: StructureMode::Direct,
    };
    let outside = Cell { x: 0, y: 32 };
    let before = *map.at(outside);
    map.terrain_structure(
        spawn,
        &shape,
        owner,
        &assets.battlefield,
        rules,
        &[[false; SIDE]; 2],
    );
    assert_eq!(map.at(origin).ground, rules.concrete);
    assert_eq!(map.at(origin).owner, Some(owner));
    assert_eq!(map.at(outside).ground, before.ground);
    assert_eq!(map.at(outside).owner, before.owner);

    let wall = Cell { x: 28, y: 28 };
    let terrain = 139;
    map.at_mut(wall).ground = terrain;
    map.at_mut(wall).overlay = 0;
    assets.battlefield.classes[usize::from(terrain)] = 13;
    map.connect_wall(wall, &assets.battlefield, rules);
    assert_eq!(map.at(wall).ground, terrain);
}

#[test]
fn overflow_sprite_animations_keep_terrain_admission_and_use_the_newest_timer() {
    let battlefield = test_fixtures::battlefield();
    let mission = test_fixtures::mission(House::Atreides, 5, vec![]);
    let mut map =
        WorldMap::from_template(&mission, &battlefield, &WorldRules::synthetic()).unwrap();
    let site = Cell { x: 26, y: 24 };
    let mut cue = ImpactCue {
        effect: u16::MAX,
        position: Position::center(site),
        owner: House::Atreides,
        duration: None,
    };
    map.start_sprite_animation(&battlefield, cue);
    assert!(map.sprite_animations().is_empty());
    map.advance_sprite_animations(&battlefield, 0);
    assert!(map.sprite_animations().is_empty());

    cue.effect = 1;
    for _ in 0..TERRAIN_ANIMATION_LIMIT - 1 {
        map.start_sprite_animation(&battlefield, cue);
    }
    assert_eq!(map.terrain_animation_load(), 162);
    let mut replacement = map.clone();
    let other = Cell { x: 25, y: 24 };
    for duration in [7, 11] {
        replacement.start_tile_animation(
            &battlefield,
            other,
            vec![other],
            0,
            Keyframe { id: 17, duration },
        );
        assert_eq!(replacement.terrain_animation_load(), 163);
        assert_eq!(replacement.construction_animations.len(), 1);
        assert_eq!(replacement.construction_animations[0].remaining, duration);
    }
    replacement.remove_animations_at(other);
    assert_eq!(replacement.terrain_animation_load(), 162);

    cue.duration = Some(1);
    map.start_sprite_animation(&battlefield, cue);
    assert_eq!(map.sprite_animations().len(), TERRAIN_ANIMATION_LIMIT);
    assert_eq!(map.terrain_animation_load(), 163);
    cue.duration = Some(4);
    map.start_sprite_animation(&battlefield, cue);
    assert_eq!(map.sprite_animations().len(), 164);
    assert_eq!(map.terrain_animation_load(), 163);
    let before = *map.at(site);
    map.start_tile_animation(
        &battlefield,
        site,
        vec![site],
        0,
        Keyframe {
            id: 17,
            duration: 7,
        },
    );
    assert!(map.construction_animations.is_empty());
    assert_eq!(*map.at(site), before);

    map.advance_sprite_animations(&battlefield, 0);
    assert_eq!(map.sprite_animations()[0].remaining, 2);
    assert_eq!(map.sprite_animations()[0].frame_index, 0);
    let head = &map.sprite_animations()[TERRAIN_ANIMATION_LIMIT - 1];
    assert_eq!(map.sprite_animations().last().unwrap().remaining, 3);
    assert_eq!(head.remaining, 5);
    assert_eq!(head.frame_index, 1);
    assert_eq!(head.owner, House::Harkonnen);
}
