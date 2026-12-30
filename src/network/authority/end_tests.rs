//! Terminal damage must remain visible through the last recorded frame.
use super::*;
use crate::{
    mission::{BuildingKind, Cell},
    presentation::live::{projection::DescriptorId, Camera, MissionFrames},
    world::control::SeatScene,
};

#[test]
fn windtrap_keeps_house_alive_until_recorded_demolition_and_ceremony() {
    let mut assets = crate::test_fixtures::assets();
    let room = RoomState {
        match_id: 8,
        revision: 1,
        phase: lobby::LOADING,
        occupied: 3,
        houses: [0, 1, EMPTY],
        bot: EMPTY,
        credits: 2000,
        fast: false,
        map_id: 18,
        ready: 3,
    };
    let mut game = Authority::prepare(&mut assets, 1, room, [1; 32], [2, 3, 4]).unwrap();
    game.go();
    let mut old = game.view(0).unwrap().clone();
    old.settings.rules = LEGACY_RULES;
    let mut bytes = replay::Replay::new(Snapshot::new(1, 0, old.clone()).unwrap())
        .unwrap()
        .encode();
    bytes[6..8].copy_from_slice(&LEGACY_RULES.to_le_bytes());
    let n = bytes.len() - 32;
    let digest = blake3::hash(&bytes[..n]);
    bytes[n..].copy_from_slice(digest.as_bytes());
    replay::Replay::summary(&bytes).unwrap();
    assert_eq!(
        replay::Replay::parse(&bytes)
            .unwrap()
            .player()
            .unwrap()
            .view(),
        &old
    );
    let mut world = game.host.world().clone();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner.id() == 0)
        .unwrap();
    let (owner, id, hp) = (yard.owner, yard.id, yard.health);
    let kind = BuildingKind::from_id(9).unwrap();
    let site = (0..4096)
        .map(|i| Cell {
            x: (i % 64) as u8,
            y: (i / 64) as u8,
        })
        .find(|&c| world.placement(game.assets(), owner, kind, c).valid)
        .unwrap();
    world.construct(game.assets(), owner, kind, site).unwrap();
    world.damage_building(game.assets(), id, hp).unwrap();
    *game.host.simulation.world_mut().unwrap() = world;
    game.step(20).unwrap();
    assert_eq!(game.status().eliminated, 0);
    assert_eq!(game.status().ending, None);
    let mut recorder = replay::archive::Recorder::new(&game, 20).unwrap();
    let mut world = game.host.world().clone();
    let windtrap = world
        .buildings()
        .iter()
        .find(|b| b.owner == owner && b.kind == kind)
        .unwrap();
    world
        .damage_building(game.assets(), windtrap.id, windtrap.health)
        .unwrap();
    *game.host.simulation.world_mut().unwrap() = world;
    for n in 2..=600 {
        game.step(n * 20).unwrap();
        recorder.step(&game, n * 20).unwrap();
        if n == 2 {
            assert_eq!(game.status().ending, Some(0));
            assert!(game
                .view(0)
                .unwrap()
                .entities
                .keys()
                .any(|id| id.kind == EFFECT));
        }
        if game.status().winner.is_some() {
            break;
        }
    }
    assert_eq!(game.status().winner, Some(1));
    let replay = recorder.finish(game.tick()).unwrap().open().unwrap();
    let mut player = replay.player().unwrap();
    player.seek(2).unwrap();
    assert!(player.view().entities.keys().any(|id| id.kind == EFFECT));
    player.seek(replay.end() - 180).unwrap();
    let v = player.view();
    assert_eq!(v.status.ending, Some(1));
    assert!(v.status.winner.is_none());
    let mut scene = SeatScene::new(game.assets(), v, v.tick).unwrap();
    let camera = Camera::new(scene.world());
    let mut frames = MissionFrames::default();
    assert!(scene
        .prepare_match_ceremony(game.assets(), v, &mut frames, camera, 0)
        .unwrap());
    assert!(frames
        .published()
        .unwrap()
        .pieces()
        .iter()
        .any(|p| p.id == DescriptorId::Flag));
    player.seek(replay.end()).unwrap();
    let v = player.view();
    assert_eq!(v.status.winner, Some(1));
    assert!(!v
        .entities
        .iter()
        .any(|(id, e)| id.kind == EFFECT || (id.kind == BUILDING && e.owner == 0)));
    for house in 0..2 {
        assert!(v
            .entities
            .iter()
            .any(|(id, e)| id.kind == UNIT && e.owner == house));
    }
}
