//! Mission entry and pause behavior over independently authored assets.

use super::*;
use crate::{
    audio::{dispatch::Command, MusicChoice},
    battlefield::sprites::FieldImage,
    emc::Module,
    mission::{BuildingKind, Cell, FieldKind, HealthRatio, Setup, StructureMode, StructureSpawn},
    presentation::live::Camera,
    test_fixtures,
    world::traversal::Target,
};

const HOUSE: House = House::Atreides;

#[test]
fn loader_retains_the_credit_accumulator_at_the_reserved_balance() {
    let assets = test_fixtures::assets();
    let mut sim =
        MissionSimulation::load_scenario(&assets, HOUSE, 5, GameRandom::cold_start()).unwrap();
    let before = sim.credit;
    sim.world.houses[HOUSE.id()].credits = i32::from(u16::MAX);
    sim.world.sound_cues.clear();
    sim.initialize_loader_credit();
    assert_eq!(sim.credit.displayed, u32::from(u16::MAX));
    assert_eq!(sim.credit.integer, before.integer);
    assert_eq!(sim.credit.fraction, before.fraction);
    assert_eq!(sim.credit.glyphs(), before.glyphs());
    assert!(sim.world.sound_cues.is_empty());
}

#[test]
fn a_pending_actor_pass_rejects_pause_without_queueing_sound() {
    let mut assets = test_fixtures::assets();
    let mut sim =
        MissionSimulation::load_scenario(&assets, HOUSE, 5, GameRandom::cold_start()).unwrap();
    sim.enable_sound(Preferences::default());
    let viewport = Camera::new(sim.world()).viewport();
    assets.programs.remove(&Module::Unit).unwrap();
    assert!(matches!(
        sim.advance(&assets, 1, viewport),
        Progress::Blocked { .. }
    ));
    assert!(sim.frame.is_some());
    sim.take_sound_commands();
    let random = sim.random();
    assert!(!sim.begin_pause(&assets));
    assert!(sim.frame.is_some());
    assert!(sim.take_sound_commands().is_empty());
    assert_eq!(sim.random(), random);
}

#[test]
fn pause_reveal_restores_an_active_frigate_without_restarting_disabled_music() {
    let assets = test_fixtures::mission_return_assets();
    let site = Cell { x: 29, y: 30 };
    let mission = test_fixtures::mission(
        HOUSE,
        5,
        vec![
            Setup::Map(1),
            Setup::Structure(StructureSpawn {
                owner: HOUSE,
                kind: BuildingKind::from_id(11).unwrap(),
                cell: site,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 251,
                    declared_health: HealthRatio::from_raw(256),
                },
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
    let port = world.map.at(site).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([71, 112, 191]);
    let ship = world
        .spawn_transport(
            &assets,
            HOUSE,
            FieldKind::from_id(26).unwrap(),
            Some(Target::Building(port)),
            viewport,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let FieldImage::Frigate { variant, .. } = world.unit(ship).unwrap().sprite.image else {
        panic!("active frigate should publish its image"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_ne!(variant, 3);
    assert_eq!(world.starport.frigate, Some(ship));
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    let mut silent = sim.clone();
    assert!(silent.resume_pause(&assets));
    assert_eq!(silent.world.map.frigate_variant(), Some(variant));
    assert_eq!(silent.random(), random);

    sim.enable_sound(Preferences {
        mode: Default::default(),
        music: false,
        effects: true,
    });
    assert!(sim.begin_pause(&assets));
    sim.world.map.restore_common_frigate_graphics();
    assert_eq!(sim.world.map.frigate_variant(), Some(3));
    sim.take_sound_commands();
    assert!(sim.resume_pause(&assets));
    assert_eq!(sim.world.map.frigate_variant(), Some(variant));
    assert_eq!(sim.random(), random);
    assert!(sim.take_sound_commands().is_empty());
    assert_eq!(sim.tick(), 0);
}

#[test]
fn beginning_house_choice_queues_its_ungated_effect_before_the_music() {
    let mut assets = test_fixtures::assets();
    let track = 63;
    assets.audio.maps.music.resize(
        29,
        MusicChoice {
            sequence: None,
            deadline: None,
        },
    );
    assets.audio.maps.music[28] = MusicChoice {
        sequence: Some(track),
        deadline: Some(87),
    };
    let mut sim =
        MissionSimulation::load_scenario(&assets, HOUSE, 5, GameRandom::cold_start()).unwrap();
    sim.enable_sound(Preferences {
        mode: Default::default(),
        music: true,
        effects: false,
    });
    let before = sim.random();
    sim.begin_house_choice(&assets);
    let sound = sim.sound().unwrap();
    assert_eq!(sound.published_music, u16::from(track));
    assert_eq!(sound.music_deadline, 87);
    let commands = sim.take_sound_commands();
    let effect = commands
        .iter()
        .position(|command| *command == Command::Start(41))
        .unwrap();
    let track = commands
        .iter()
        .position(|command| *command == Command::Start(track))
        .unwrap();
    assert!(effect < track);
    assert!(commands.contains(&Command::Stop(41)));
    assert_eq!(sim.random(), before);
}
