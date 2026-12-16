use super::*;
use openburseg::{assets::scenario_name, world::economy::MissionOutcome};

fn complete_mission(mut assets: GameAssets, stage: u8, won: bool) -> Host {
    let name = scenario_name('A', stage).unwrap();
    let scenario = assets.scenarios.get_mut(&name).unwrap();
    scenario.scalars[4] = if won { 4 } else { 0 };
    scenario.scalars[5] = 4;
    let mut simulation =
        MissionSimulation::load_scenario(&assets, House::Atreides, stage, GameRandom::cold_start())
            .unwrap();
    simulation.world_mut().unwrap().houses[House::Atreides.id()].credit_goal = 0;
    let audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
    let mut host = enter_directly(assets, simulation, audio);
    let frame = graphics::Frame {
        elapsed: 0.08,
        ..Default::default()
    };
    for _ in 0..400 {
        observe(&mut host, frame);
        if host.ending.is_some() {
            break;
        }
    }
    assert!(
        host.ending.is_some(),
        "stage={stage} tick={} display={} credits={:?} goal={} outcome={:?} halted={}",
        host.tick,
        host.simulation.display_tick(),
        host.simulation.credit(),
        host.simulation.world().houses[House::Atreides.id()].credit_goal,
        host.simulation.outcome(),
        host.halted,
    );
    assert_eq!(
        host.simulation.outcome(),
        if won {
            MissionOutcome::Victory
        } else {
            MissionOutcome::Defeat
        }
    );
    host
}

#[test]
fn victory_creates_one_checkpoint_that_reopens_the_next_briefing() {
    let mut host = complete_mission(openburseg::authored_host_assets(), 1, true);
    let entries = saves::entries();
    assert_eq!(entries.len(), 1);
    let checkpoint = entries[0];
    assert_eq!((checkpoint.house, checkpoint.stage), (House::Atreides, 2));
    for _ in 0..4 {
        observe(&mut host, graphics::Frame::default());
    }
    assert_eq!(saves::entries(), entries);

    let saved = saves::load(&host.assets, checkpoint.millis).unwrap();
    assert!(host.restore(saved));
    assert!(host.ending.is_none());
    let briefing = host.briefing_flow.as_ref().unwrap();
    assert_eq!((briefing.house, briefing.stage), (House::Atreides, 2));
}

#[test]
#[ignore = "requires locally extracted briefing and battlefield artwork"]
fn loading_a_checkpoint_deploys_the_next_mission() {
    let (assets, _) = stock_graphics_with_silent_audio();
    let mut host = complete_mission(assets, 1, true);
    let entries = saves::entries();
    let saved = saves::load(&host.assets, entries[0].millis).unwrap();
    assert!(host.restore(saved));
    let mut entered = false;
    for frame in 0..1200 {
        observe(
            &mut host,
            graphics::Frame {
                elapsed: 0.08,
                keys: if frame % 5 == 0 {
                    &[KeyCode::Enter]
                } else {
                    &[]
                },
                ..Default::default()
            },
        );
        if host.simulation.world().mission.stage == 2 && host.briefing_flow.is_none() {
            assert_eq!(host.simulation.outcome(), MissionOutcome::Running);
            entered = true;
            break;
        }
    }
    assert!(entered);
    assert_eq!(saves::entries(), entries);
}

#[test]
fn defeats_and_final_victories_leave_saves_unchanged() {
    complete_mission(openburseg::authored_host_assets(), 1, false);
    complete_mission(openburseg::authored_host_assets(), 9, true);
    assert!(saves::entries().is_empty());
}
