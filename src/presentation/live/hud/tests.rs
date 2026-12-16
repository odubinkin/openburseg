use super::*;
use crate::test_fixtures;

#[test]
fn cargo_bar_matches_the_shift_loop_and_word_wrapping() {
    let storage_boundaries = std::iter::once(0)
        .chain((0..32).flat_map(|bit| {
            let power = 1u32 << bit;
            [power - 1, power, power + 1]
        }))
        .chain(std::iter::once(u32::MAX));
    for storage in storage_boundaries {
        for credits in [i32::MIN, -83179, -1, 0, 1, 2039, 65536, i32::MAX] {
            let (mut expected_credits, mut expected_storage) = (credits as u32, storage);
            while expected_storage > 2047 {
                expected_credits >>= 1;
                expected_storage >>= 1;
            }
            assert_eq!(
                cargo_bar(credits, storage),
                Bar {
                    current: expected_credits.max(1) as u16,
                    maximum: expected_storage as u16,
                    kind: BarKind::Cargo,
                }
            );
        }
    }
}

#[test]
fn invalid_hud_requests_preserve_the_last_image_without_rewriting_it() {
    let assets = test_fixtures::assets();
    let mut hud = HudBarHistory::default();
    let cargo = Bar::new(75, 80, BarKind::Cargo).unwrap();
    let health = Bar::new(112, 170, BarKind::Health).unwrap();
    let original = SelectedHud {
        health: Some(health),
        secondary_bar: Some(cargo),
        ..SelectedHud::default()
    };
    hud.refresh(original, false);
    let initial = hud.images(&assets.live);
    let writes = hud.image_writes();
    let interior = 32 + 3 * 4;
    assert_eq!(initial[1][interior..interior + 4], [0x33; 4]);
    hud.refresh(
        SelectedHud {
            health: Some(Bar {
                current: 0,
                ..health
            }),
            secondary_bar: Some(Bar {
                maximum: 0x8000,
                ..cargo
            }),
            ..original
        },
        false,
    );
    assert_eq!(hud.image_writes(), writes);
    assert_eq!(hud.visible(), [Some(health), Some(cargo)]);
    assert_eq!(hud.images(&assets.live), initial);

    let portrait = assets
        .battlefield
        .sprites
        .slots
        .iter()
        .enumerate()
        .find_map(|(id, _)| assets.live.valid_portrait(&assets, id as u16))
        .unwrap();
    hud.refresh_portrait(&assets, true, Some(portrait));
    hud.refresh_portrait(&assets, true, None);
    let writes = hud.image_writes();
    for invalid in [0, 0x8000] {
        hud.refresh_portrait(&assets, true, Some(invalid));
        assert_eq!(hud.portrait(true), (Some(portrait), false, Some(portrait)));
    }
    let missing = u16::MAX / 2;
    assert!(assets.live.valid_portrait(&assets, missing).is_none());
    hud.refresh_portrait(&assets, true, Some(missing));
    assert_eq!(hud.portrait(true), (Some(portrait), false, Some(missing)));
    hud.refresh_portrait(&assets, true, Some(missing));
    assert_eq!(hud.portrait(true), (Some(portrait), true, Some(missing)));
    assert_eq!(hud.image_writes(), writes);
}

#[test]
fn a_structure_without_facility_hud_keeps_only_its_health_and_portrait() {
    use crate::mission::{
        BuildingKind, Cell, HealthRatio, House, MissionDefinition, Setup, StructureMode,
        StructureSpawn,
    };

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let site = Cell { x: 29, y: 31 };
    let structure = BuildingKind::from_id(6).unwrap();
    assets.catalog.buildings[structure.id()].stats.flags &= !2;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: structure,
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 58,
            declared_health: HealthRatio::from_raw(215),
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
    let id = world.map.at(site).building.unwrap();
    let control = Control {
        selection: Some(Selection::Building(id)),
        ..Control::default()
    };
    let status = assets.live.selected_hud(&assets, &world, &control);
    let health = world.building(id).unwrap().health;
    let maximum = assets.catalog.buildings[structure.id()].stats.max_health;
    assert_eq!(status.health, Bar::new(health, maximum, BarKind::Health));
    assert!(status.primary_icon.is_some());
    assert_eq!(status.secondary_icon, None);
    assert_eq!(status.secondary_bar, None);
}
