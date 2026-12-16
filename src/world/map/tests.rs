use super::*;

#[test]
fn cell_and_tile_distances_preserve_their_separate_rounding() {
    use crate::world::geometry::{cell_distance, Position};

    let origin = Cell { x: 0, y: 0 };
    for x in 0..=u8::MAX {
        for y in 0..=u8::MAX {
            let end = Cell { x, y };
            let expected_floor = u32::from(x.max(y)) + u32::from(x.min(y)) / 2;
            let expected_ceiling = Position::center(origin).rounded_cells(Position::center(end));
            assert_eq!(u32::from(cell_distance(origin, end)), expected_floor);
            assert_eq!(u32::from(tile_distance(end, origin)), expected_ceiling);
        }
    }
}

#[test]
fn native_visual_tile_elapsed_uses_head_timer_without_affecting_banks() {
    let b = &crate::test_fixtures::battlefield();
    let m = crate::test_fixtures::mission(House::Atreides, 5, vec![]);
    let rules = WorldRules::synthetic();
    let mut map = WorldMap::from_template(&m, b, &rules).unwrap();
    let (clip, frames) = (0..64)
        .find_map(|i| {
            let frames = b.animations.tile_variant(i, 0)?;
            (frames.len() > 2 && frames[1].duration > 0).then_some((i, frames))
        })
        .unwrap();
    let old = Cell { x: 20, y: 20 };
    let head = Cell { x: 25, y: 25 };
    let frame = |duration| crate::battlefield::animation::Keyframe {
        id: frames[0].id,
        duration,
    };
    map.start_tile_animation(b, old, vec![old], clip, frame(9));
    map.start_tile_animation(b, head, vec![head], clip, frame(3));
    map.periodic_tiles[0].remaining = 7;
    map.periodic_tiles[1].remaining = 8;
    map.advance_construction_animations(b, 0);
    assert_eq!(map.construction_animations[0].remaining, 6);
    assert_eq!(map.construction_animations[0].next_frame, 1);
    assert_eq!(map.construction_animations[1].remaining, frames[1].duration);
    assert_eq!(map.construction_animations[1].next_frame, 2);
    assert_eq!(map.periodic_tiles[0].remaining, 7);
    assert_eq!(map.periodic_tiles[1].remaining, 8);
    let delta = map.construction_animations[1].remaining;
    let mut positive = map.clone();
    positive.advance_construction_animations(b, delta as u16);
    map.advance_construction_animations(b, u16::MAX);
    assert_eq!(
        map.construction_animations,
        positive.construction_animations
    );
    assert_eq!(map.periodic_tiles[0].remaining, 8);
    assert_eq!(map.periodic_tiles[1].remaining, 9);
}

#[test]
fn native_building_tile_effects_are_rooted_independently_of_occupancy() {
    let mut battlefield = crate::test_fixtures::battlefield();
    let m = crate::test_fixtures::mission(House::Atreides, 5, vec![]);
    let rules = WorldRules::synthetic();
    let mut map = WorldMap::from_template(&m, &battlefield, &rules).unwrap();
    let b = &mut battlefield;
    let origin = Cell { x: 24, y: 24 };
    let neighbor = Cell { x: 25, y: 24 };
    let clip = usize::from(rules.rubble_animations[3]);
    let frames = b.animations.tile_variant(clip, 0).unwrap();
    assert!(frames[0].duration > 0 && frames[1].duration > 0);
    assert!(!b.animations.is_overlay(frames[1].id));
    let footprint = b.animations.footprints[3]
        .cells
        .iter()
        .take(usize::from(b.animations.footprints[3].animation_count))
        .map(|&(x, y)| Cell {
            x: origin.x + x,
            y: origin.y + y,
        })
        .collect();
    map.start_tile_animation(b, origin, footprint, clip, frames[0]);
    map.start_tile_animation(b, neighbor, vec![neighbor], clip, frames[0]);
    map.remove_animations_at(neighbor);
    map.at_mut(neighbor).building = Some(BuildingId(0));
    let ground = map.at(neighbor).ground;
    map.advance_construction_animations(b, frames[0].duration as u16);
    assert_eq!(map.construction_animations.len(), 1);
    assert_eq!(map.construction_animations[0].origin, origin);
    assert_eq!(map.construction_animations[0].next_frame, 2);
    assert_eq!(map.at(neighbor).ground, frames[1].id + 1);
    assert_ne!(map.at(neighbor).ground, ground);
    assert_eq!(map.at(neighbor).building, Some(BuildingId(0)));
    // An explicit replacement at the original root cancels the old clip.
    map.start_tile_animation(b, origin, vec![origin], clip, frames[0]);
    assert_eq!(map.construction_animations.len(), 1);
    assert_eq!(map.construction_animations[0].next_frame, 1);
    map.remove_animations_at(origin);
    assert!(map.construction_animations.is_empty());

    let ground = map.at(neighbor).ground;
    map.paint_owner_marker(neighbor, House::Fremen);
    assert!(map.owner_marker_stamp(neighbor).is_some());
    let overlay = 22 + House::Fremen.id() as u16;
    b.animations.overlay_flags[usize::from(overlay)] = 0;
    map.paint_construction_frame(b, neighbor, &[neighbor], overlay);
    assert_eq!(map.at(neighbor).ground, ground);
    assert_eq!(map.at(neighbor).overlay, 22 + House::Fremen.id() as u8);
    assert!(map.owner_marker_stamp(neighbor).is_none());
}

#[test]
fn native_building_marker_release_gate_preserves_fog_and_ground() {
    use super::super::World;
    let a = crate::test_fixtures::assets();
    let world = World::from_assets(&a, House::Atreides, 5).unwrap();
    let building = world
        .buildings()
        .iter()
        .find(|b| b.owner == House::Atreides && b.kind.id() == 8)
        .unwrap()
        .clone();
    let shape = usize::from(a.catalog.buildings[building.kind.id()].footprint_id);
    let release_cell = packed_neighbor(
        building.origin,
        a.world_rules.building_marker_offsets[shape],
    )
    .unwrap();
    let fog = a.world_rules.fog[15];
    for painted in [false, true] {
        for overlay in [0, 1, 19, 20, 33, fog - 1, fog, fog + 1, 127] {
            let mut w = world.clone();
            w.buildings[building.id.0]
                .construction
                .visual
                .marker_painted = painted;
            w.map.at_mut(release_cell).overlay = overlay;
            let ground = w.map.at(release_cell).ground;
            let revealed = w.map.at(release_cell).revealed;
            w.demolish_building(&a, building.id).unwrap();
            let t = w.map.at(release_cell);
            assert_eq!(
                t.overlay,
                if painted && overlay > 0 && overlay < fog {
                    0
                } else {
                    overlay
                }
            );
            assert_eq!(t.ground, ground);
            assert_eq!(t.revealed, revealed);
            assert_eq!(t.building, None);
        }
    }
}

#[test]
fn gameplay_distance_uses_rounded_half_of_short_axis() {
    let a = Cell { x: 20, y: 20 };
    // provenance: Authored cell deltas and distances cover both half-axis rounding cases.
    for (x, y, d) in [
        (20, 20, 0),
        (21, 20, 1),
        (21, 21, 2),
        (23, 21, 4),
        (22, 24, 5),
        (16, 16, 6),
    ] {
        assert_eq!(tile_distance(a, Cell { x, y }), d);
    }
}
