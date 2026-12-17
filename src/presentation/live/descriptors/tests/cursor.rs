use super::*;
use crate::{
    mission::{
        BuildingKind, HealthRatio, House, MissionDefinition, Setup, StructureMode, StructureSpawn,
    },
    test_fixtures,
    world::{
        control::{Input, InputResult},
        scheduler::MissionSimulation,
        scripts::GameRandom,
    },
};

#[test]
fn direct_descriptor_collection_switches_to_the_armed_palace_cursor() {
    let assets = test_fixtures::assets();
    let house = House::Atreides;
    let site = Cell { x: 28, y: 30 };
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(2).unwrap(),
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 55,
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
    let camera = Camera::new(&world);
    let viewport = camera.viewport();
    let palace = world.map.at(site).building.unwrap();
    let point = camera.screen(Position::center(site));
    let mut rng = GameRandom::new([126, 47, 169]);
    assert!(crate::world::control::selectable(&assets, &world, site));
    for _ in 0..=assets.world_rules.palace_cooldown[house.id()] {
        if world.palace_ready(palace) {
            break;
        }
        world
            .palace_tick(&assets, palace, viewport, &mut rng)
            .unwrap();
    }
    assert!(world.palace_ready(palace));
    let mut simulation = MissionSimulation::new(world, rng, 0, u64::MAX);
    let mut control = Control::default();
    let collect = |world: &World, control: &Control| {
        let mut descriptors = Vec::new();
        cursor_descriptors(
            &assets,
            world,
            control,
            camera,
            point,
            None,
            false,
            true,
            &mut descriptors,
        );
        descriptors
            .into_iter()
            .find(|d| d.id == DescriptorId::Ui(UiRole::Cursor))
            .unwrap()
    };

    assert_eq!(
        simulation.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Building(palace)));
    assert_eq!(
        collect(simulation.world(), &control).frame,
        assets.battlefield.sprites.slots[0].frame.as_ref().unwrap()
    );
    assert_eq!(
        simulation.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    let aiming = collect(simulation.world(), &control);
    assert!(aiming.visible);
    assert_eq!(aiming.anchor, point);
    assert_eq!(
        aiming.frame,
        assets.battlefield.sprites.slots[5].frame.as_ref().unwrap()
    );
}

#[test]
fn impact_descriptors_select_the_neutral_or_owner_palette_from_the_effect_class() {
    use crate::battlefield::animation::Keyframe;

    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let site = Position::center(Cell { x: 24, y: 26 });
    let mut rng = GameRandom::new([59, 123, 190]);
    assets.battlefield.sprites.owner_palettes[House::Fremen.id()] = 3;
    for (effect, art, class) in [(1, 160, 0x0b), (3, 161, 0x0c)] {
        let slot = &mut assets.battlefield.sprites.slots[art as usize];
        slot.class = class;
        slot.frame = Some(test_fixtures::sprite_frame(732));
        assets.battlefield.animations.sprite_clips[effect as usize].frames = vec![
            Keyframe {
                id: art,
                duration: 7,
            },
            Keyframe { id: 0, duration: 0 },
        ];
        world
            .impact(&assets, effect, site, 0, None, &mut rng)
            .unwrap();
    }
    let descriptors = mission_descriptors(
        &assets,
        &world,
        camera,
        &Control::default(),
        (18, 51),
        44,
        None,
        None,
        false,
        false,
        None,
    );
    for (effect, palette) in [(1, 0), (3, 3)] {
        let clip = world
            .map
            .sprite_animations()
            .iter()
            .find(|clip| clip.effect == effect)
            .unwrap();
        let descriptor = descriptors
            .iter()
            .find(|d| d.id == DescriptorId::Effect(clip.id, clip.frame_index))
            .unwrap();
        assert!(descriptor.visible);
        assert_eq!(descriptor.palette, palette);
        assert_eq!(descriptor.anchor, camera.screen(site));
    }
}
