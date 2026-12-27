use super::*;

#[test]
fn legacy_terrain_writes_are_consumed_without_reintroducing_paint() {
    let cell = Cell { x: 9, y: 11 };
    let legacy = vec![
        TerrainDisplayChange::EdgeImpact(EdgeImpactRedraw {
            cell,
            previous: (23, 7),
            replacement: (46, 5),
        }),
        TerrainDisplayChange::GroundRestored {
            cell,
            previous: 42,
            restored: 31,
            overlay: 9,
        },
    ];
    let mut saved = Vec::new();
    legacy.write(&mut saved);
    let sentinel = 215u16;
    sentinel.write(&mut saved);
    use crate::save::Input;
    let mut remaining = Input::new(&saved);
    let restored = RetiredTerrainWrites::read(&mut remaining).unwrap();
    assert_eq!(u16::read(&mut remaining), Some(sentinel));
    assert!(remaining.bytes.is_empty());
    let mut rewritten = Vec::new();
    restored.write(&mut rewritten);
    assert!(
        Vec::<TerrainDisplayChange>::read(&mut Input::new(&rewritten))
            .unwrap()
            .is_empty()
    );
    assert!(RetiredTerrainWrites::read(&mut Input::new(&saved[..saved.len() - 3])).is_none());
}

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
fn map_snapshots_share_layers_until_a_marker_spice_or_reveal_changes_them() {
    let assets = crate::test_fixtures::assets();
    let mission = crate::test_fixtures::mission(House::Atreides, 5, vec![]);
    let mut base =
        WorldMap::from_template(&mission, &assets.battlefield, &assets.world_rules).unwrap();
    let cell = (0..CELL_COUNT)
        .map(|index| Cell {
            x: (index % SIDE) as u8,
            y: (index / SIDE) as u8,
        })
        .find(|&cell| base.active(cell) && base.spice_class(&assets, cell) == 0)
        .unwrap();
    let rank = 51;
    base.at_mut(cell).shared = Some(SharedRegistration::Both(rank));
    base.at_mut(cell).unit = Some(UnitId(82));
    let mut trial = base.clone();
    assert!(Arc::ptr_eq(&trial.cells, &base.cells));
    assert!(Arc::ptr_eq(&trial.original_ground, &base.original_ground));

    trial.rebind_field_markers(None, rank + 1, UnitId(83));
    trial.rebind_field_markers(None, rank, UnitId(82));
    trial.rebind_structure_markers(rank, None);
    trial.place_field_marker(cell, UnitId(83), None);
    assert!(Arc::ptr_eq(&trial.cells, &base.cells));
    trial.rebind_field_markers(Some(UnitId(82)), rank, UnitId(83));
    trial.rebind_structure_markers(rank, Some(BuildingId(12)));
    assert!(!Arc::ptr_eq(&trial.cells, &base.cells));
    assert!(Arc::ptr_eq(&trial.original_ground, &base.original_ground));
    assert_eq!(trial.at(cell).unit, Some(UnitId(83)));
    assert_eq!(base.at(cell).unit, Some(UnitId(82)));
    assert_eq!(trial.at(cell).building, Some(BuildingId(12)));
    assert_eq!(base.at(cell).building, None);

    let mut spice = base.clone();
    assert!(spice.change_spice(&assets, cell, 1));
    assert!(!Arc::ptr_eq(&spice.cells, &base.cells));
    assert!(!Arc::ptr_eq(&spice.original_ground, &base.original_ground));
    assert_ne!(spice.original_ground(cell), base.original_ground(cell));
    let mut revealed = base.clone();
    revealed.reveal(cell, 6, &assets.world_rules, None);
    assert!(!Arc::ptr_eq(&revealed.cells, &base.cells));
    assert!(Arc::ptr_eq(
        &revealed.original_ground,
        &base.original_ground
    ));
    assert!(
        revealed
            .cells()
            .iter()
            .zip(base.cells())
            .filter(|(a, b)| a.revealed != b.revealed)
            .count()
            > 1
    );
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

#[test]
fn saves_with_active_effects_accept_both_animation_layouts() {
    use crate::{
        presentation::live::{navigation::Navigation, Camera},
        save::Snapshot,
        world::{
            control::Control, geometry::Position, scheduler::MissionSimulation,
            scripts::GameRandom, World,
        },
    };
    use std::io::Write;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let effect = SpriteAnimation {
        victim: Some(House::Ordos),
        id: 0x1234_5601,
        publication: None,
        effect: 0,
        position: Position::default(),
        owner: House::Atreides,
        slot: 0,
        remaining: 2,
        frame_index: 0,
        counts_for_terrain: true,
    };
    world.map.sprite_animations.push(effect);
    let camera = Camera::new(&world);
    let mut snap = Snapshot {
        navigation: Navigation::new(camera.initial_cursor(&world)),
        control: Control::for_mission(&world),
        camera,
        simulation: MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX),
        tick: 12,
        selection: 2,
    };
    assert!(snap.simulation.begin_pause(&assets));
    let canonical = snap.encode(123).unwrap();
    let restored = Snapshot::decode(&assets, &canonical).unwrap();
    assert_eq!(
        restored.simulation.world().map.sprite_animations(),
        &[SpriteAnimation {
            victim: None,
            ..effect
        }]
    );

    // Recreate the network build's prefix before the animation ID.
    let mut raw = Vec::new();
    snap.write(&mut raw);
    let id = effect.id.to_le_bytes();
    let offset = raw.windows(id.len()).position(|w| w == id).unwrap();
    for victim in [None, effect.victim] {
        let mut encoder =
            flate2::write::ZlibEncoder::new(canonical[..14].to_vec(), flate2::Compression::fast());
        encoder.write_all(&raw[..offset]).unwrap();
        let mut prefix = Vec::new();
        victim.write(&mut prefix);
        encoder.write_all(&prefix).unwrap();
        encoder.write_all(&raw[offset..]).unwrap();
        let mut bytes = encoder.finish().unwrap();
        crc32fast::hash(&bytes).write(&mut bytes);
        let restored = Snapshot::decode(&assets, &bytes).unwrap();
        assert_eq!(
            restored.simulation.world().map.sprite_animations(),
            &[SpriteAnimation { victim, ..effect }]
        );
        assert_eq!(restored.encode(123).unwrap(), canonical);
    }
}
