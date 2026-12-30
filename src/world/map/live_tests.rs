use super::*;

#[test]
fn native_visibility_contact_callbacks_preserve_source_order_and_gates() {
    let assets = crate::test_fixtures::assets();
    let rules = &assets.world_rules;
    let c = Cell { x: 20, y: 20 };
    let mut map = WorldMap {
        construction_animations: Vec::new(),
        sprite_animations: Vec::new(),
        next_sprite_animation: 0,
        sprite_residency: Default::default(),
        periodic_tiles: Default::default(),
        marker_display_ticks: 0,
        marker_base_image: false,
        owner_marker_revision: 0,
        owner_marker_stamps: BTreeMap::new(),
        pending_contacts: Vec::new(),
        replay_contacts: None,
        retired_terrain_writes: RetiredTerrainWrites,
        region: Region::Full,
        original_ground: vec![127; CELL_COUNT].into(),
        cells: vec![
            TerrainCell {
                ground: 127,
                overlay: rules.fog[15],
                revealed: false,
                owner: None,
                building: None,
                unit: None,
                shared: None,
            };
            CELL_COUNT
        ]
        .into(),
    };
    map.at_mut(c).unit = Some(UnitId(0));
    map.at_mut(c).building = Some(BuildingId(0));
    // East, west and north are marked, but retain shroud edges.
    for (i, (dx, dy)) in [(1, 0), (-1, 0), (0, -1), (0, 1)].into_iter().enumerate() {
        let t = map.at_mut(offset(c, dx, dy).unwrap());
        t.revealed = i != 3;
        t.overlay = rules.fog[15];
        t.unit = Some(UnitId(i + 1));
        t.building = Some(BuildingId(i + 1));
    }
    assert!(!map.has_pending_contacts());
    map.reveal_cell(c, rules, None);
    assert!(map.has_pending_contacts());
    assert_eq!(
        map.take_contacts(),
        vec![
            MapContact::Field(FieldMarker::Issued(UnitId(0))),
            MapContact::BuildingAt(c),
            MapContact::Field(FieldMarker::Issued(UnitId(0))),
            MapContact::Field(FieldMarker::Issued(UnitId(1))),
            MapContact::Field(FieldMarker::Issued(UnitId(2))),
            MapContact::Field(FieldMarker::Issued(UnitId(3))),
        ]
    );
    assert!(!map.has_pending_contacts());
    assert!(map.take_contacts().is_empty());
    // An already exposed/crater cell is not a new contact.
    let east = offset(c, 1, 0).unwrap();
    map.at_mut(east).overlay = 9;
    map.reveal_cell(east, rules, None);
    assert!(map.take_contacts().is_empty());
    assert_eq!(map.at(east).overlay, 9);
}

#[test]
fn native_terrain_impact_reveal_preserves_craters_and_refreshes_shroud_edges() {
    let assets = crate::test_fixtures::assets();
    let rules = &assets.world_rules;
    let mut map = WorldMap {
        construction_animations: Vec::new(),
        sprite_animations: Vec::new(),
        next_sprite_animation: 0,
        sprite_residency: Default::default(),
        periodic_tiles: Default::default(),
        marker_display_ticks: 0,
        marker_base_image: false,
        owner_marker_revision: 0,
        owner_marker_stamps: BTreeMap::new(),
        pending_contacts: Vec::new(),
        replay_contacts: None,
        retired_terrain_writes: RetiredTerrainWrites,
        region: Region::Full,
        original_ground: vec![127; CELL_COUNT].into(),
        cells: vec![
            TerrainCell {
                ground: 127,
                overlay: 0,
                revealed: true,
                owner: None,
                building: None,
                unit: None,
                shared: None,
            };
            CELL_COUNT
        ]
        .into(),
    };
    let c = Cell { x: 20, y: 20 };
    let crater = Cell { x: 19, y: 20 };
    let shroud = Cell { x: 21, y: 20 };
    map.at_mut(c).revealed = false;
    map.at_mut(c).overlay = rules.fog[15];
    map.at_mut(crater).overlay = 9;
    map.at_mut(shroud).overlay = rules.fog[8];
    map.reveal_cell(c, rules, None);
    assert!(map.at(c).revealed);
    assert_eq!(map.at(c).overlay, 0);
    assert_eq!(map.at(crater).overlay, 9);
    assert_eq!(map.at(shroud).overlay, 0);
}

#[test]
fn field_skips_registration_reveal_for_unissued_shared_slot_without_build() {
    use crate::world::{
        live::FieldClock,
        scripts::{GameRandom, Viewport},
        traversal::Target,
        World,
    };

    let assets = crate::test_fixtures::assets();
    let house = House::Ordos;
    let mut world = World::from_assets(&assets, house, 3).unwrap();
    let actor = world
        .units()
        .iter()
        .find(|unit| unit.owner == house && unit.cell().is_some())
        .unwrap();
    let id = actor.id;
    let cell = actor.cell().unwrap();
    let seat = 13;
    assert!(world.field_allocations.has_admission_index(seat));
    assert_eq!(world.field_allocations.retained_field_at_index(seat), None);
    assert_eq!(world.structure_at_admission(seat), None);
    let tile = world.map.at_mut(cell);
    tile.shared = Some(SharedRegistration::Both(seat));
    tile.unit = None;
    tile.building = None;
    tile.revealed = false;
    tile.overlay = assets.world_rules.fog[15];
    let before = *tile;
    let mut clock = FieldClock::default();
    clock.advance(0);
    let due = clock.advance(1);
    let viewport = Viewport { origin: cell };
    let mut random = GameRandom::cold_start();
    world
        .field_unit_pass_elapsed(&assets, id, due, viewport, &mut random, 0)
        .unwrap();
    assert_eq!(
        *world.map.at(cell),
        before,
        "the occupied selector must skip mode-one reveal" // coverage-exclude: The diagnostic is evaluated only if the test fails.
    );

    world.map.clear_registration_target(cell);
    world
        .field_unit_pass_elapsed(&assets, id, due, viewport, &mut random, 0)
        .unwrap();
    assert!(world.map.at(cell).revealed);
    assert_eq!(world.map.object_at(cell), Some(Target::Unit(id)));
}

#[test]
fn release_clears_only_the_owner_and_preserves_reservation_unless_forced() {
    let unit = UnitId(0);
    let other = UnitId(1);
    let c = Cell { x: 16, y: 16 };
    let mut map = WorldMap {
        construction_animations: Vec::new(),
        sprite_animations: Vec::new(),
        next_sprite_animation: 0,
        sprite_residency: Default::default(),
        periodic_tiles: Default::default(),
        marker_display_ticks: 0,
        marker_base_image: false,
        owner_marker_revision: 0,
        owner_marker_stamps: BTreeMap::new(),
        pending_contacts: Vec::new(),
        replay_contacts: None,
        retired_terrain_writes: RetiredTerrainWrites,
        region: Region::Full,
        original_ground: vec![127; CELL_COUNT].into(),
        cells: vec![
            TerrainCell {
                ground: 127,
                overlay: 0,
                revealed: true,
                owner: None,
                building: None,
                unit: None,
                shared: None,
            };
            CELL_COUNT
        ]
        .into(),
    };
    map.at_mut(c).unit = Some(other);
    map.clear_unit_cell(c, unit, None);
    assert_eq!(map.at(c).unit, Some(other));
    map.at_mut(c).unit = Some(unit);
    map.clear_unit_cell(c, unit, Some(c));
    assert_eq!(map.at(c).unit, Some(unit));
    let before = *map.at(c);
    map.clear_unit_cell(c, unit, None);
    assert_eq!(
        *map.at(c),
        TerrainCell {
            unit: None,
            ..before
        }
    );
    map.clear_unit_cell(c, unit, None);
    assert!(map.at(c).unit.is_none());

    // A FIELD clear leaves BUILD without a shared target. Registration
    // into that cell then resolves both classes using the new admission.
    let building = BuildingId(3);
    let replacement = BuildingId(4);
    map.at_mut(c).shared = Some(SharedRegistration::Both(25));
    map.at_mut(c).building = Some(building);
    map.at_mut(c).unit = Some(unit);
    map.clear_unit_cell(c, other, None);
    map.clear_unit_cell(c, unit, Some(c));
    assert_eq!(
        map.object_at(c),
        Some(super::super::traversal::Target::Unit(unit))
    );
    map.clear_unit_cell(c, unit, None);
    assert!(map.at(c).has_building_registration());
    assert!(!map.at(c).has_field_registration());
    assert!(!map.at(c).has_registered_object());
    assert_eq!(map.building_at(c), None);
    map.place_field_marker(c, other, Some((26, Some(replacement))));
    assert_eq!(map.field_at(c), Some(other));
    assert_eq!(map.building_at(c), Some(replacement));
    map.rebind_structure_markers(26, Some(building));
    assert_eq!(map.building_at(c), Some(building));
    map.rebind_field_markers(Some(other), 26, unit);
    assert_eq!(map.field_at(c), Some(unit));
    map.clear_building_cell(c);
    assert!(map.at(c).has_field_registration());
    assert!(!map.at(c).has_registered_object());
    map.place_field_marker(c, other, Some((26, Some(replacement))));
    assert_eq!(map.field_at(c), Some(other));
    assert!(!map.at(c).has_building_registration());

    // Even a never-used FIELD admission blocks a second registration.
    map.at_mut(c).shared = Some(SharedRegistration::Both(24));
    map.at_mut(c).unit = None;
    map.at_mut(c).building = Some(building);
    assert!(map.at(c).has_registered_object());
    assert_eq!(map.object_at(c), None);
    map.place_field_marker(c, other, Some((26, Some(replacement))));
    assert_eq!(map.field_at(c), None);
    map.rebind_field_markers(None, 24, unit);
    assert_eq!(map.field_at(c), Some(unit));
    // A temporary MCV validation clears only the target.
    map.clear_registration_target(c);
    assert!(map.at(c).has_building_registration());
    assert!(map.at(c).has_field_registration());
    assert!(!map.at(c).has_registered_object());
    map.restore_registration_target(c, 25, other, Some(replacement));
    map.finish_mcv_registration(c);
    assert_eq!(map.building_at(c), Some(replacement));
    assert!(!map.at(c).has_field_registration());
}
