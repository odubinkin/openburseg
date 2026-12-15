use super::*;
#[test]
fn wrap_keeps_phrases_separate_from_lines() {
    assert_eq!(
        wrap_text(b"Alpha beta gamma. Delta!", 12).unwrap(),
        vec![b"Alpha beta\rgamma.".to_vec(), b" Delta!".to_vec()]
    );
    assert!(wrap_text(b"Unterminated", 36).is_err());
}
#[test]
fn choice_motion_consumes_twelve_waits_and_blocks_input() {
    let mut c = Choice::default();
    assert_eq!(c.step(2), ChoiceEvent::None);
    assert_eq!(c.marker_offset, 2);
    for _ in 0..11 {
        assert_eq!(c.step(64), ChoiceEvent::None);
    }
    assert_eq!(c.marker_offset, 24);
    assert_eq!(c.step(64), ChoiceEvent::Arrived);
    assert_eq!(c.option, 1);
    assert_eq!(c.step(64), ChoiceEvent::Accepted(1));
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn stock_briefing_flow_renders_and_suspends_mission() {
    use crate::{audio::dispatch::Preferences, presentation::briefing::briefing, world::World};
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let mut sim = MissionSimulation::new(
        World::from_assets(&assets, House::Atreides, 1).unwrap(),
        GameRandom::new([0, 6, 0]),
        0,
        u64::MAX,
    );
    sim.enable_sound(Preferences::default());
    fn to_choice(assets: &GameAssets, sim: &mut MissionSimulation, flow: &mut BriefingFlow) {
        for i in 0..500 {
            if matches!(flow.phase, Phase::Choice(_)) {
                return;
            }
            assert_eq!(
                flow.step(assets, sim, if i % 2 == 0 { 0 } else { 64 })
                    .unwrap(),
                Outcome::Active
            );
            if i % 3 == 0 {
                briefing(assets, flow).unwrap();
            }
        }
        panic!("briefing did not reach choice");
    }
    for house in [House::Harkonnen, House::Atreides, House::Ordos] {
        let mut flow = BriefingFlow::begin(&assets, &mut sim, house, 1, true, 0).unwrap();
        let initial = briefing(&assets, &flow).unwrap();
        to_choice(&assets, &mut sim, &mut flow);
        assert_ne!(initial, briefing(&assets, &flow).unwrap());
        flow.step(&assets, &mut sim, 0).unwrap();
        assert_eq!(flow.step(&assets, &mut sim, 64).unwrap(), Outcome::Active);
        for _ in 0..24 {
            if flow.kind != TextKind::Introduction {
                break;
            }
            assert_eq!(flow.step(&assets, &mut sim, 0).unwrap(), Outcome::Active);
        }
        assert_eq!(flow.kind, TextKind::Briefing);
        to_choice(&assets, &mut sim, &mut flow);
        flow.step(&assets, &mut sim, 0).unwrap();
        flow.step(&assets, &mut sim, 2).unwrap();
        for _ in 0..12 {
            flow.step(&assets, &mut sim, 0).unwrap();
        }
        briefing(&assets, &flow).unwrap();
        flow.step(&assets, &mut sim, 64).unwrap();
        assert_eq!(flow.kind, TextKind::Details);
        to_choice(&assets, &mut sim, &mut flow);
        flow.step(&assets, &mut sim, 0).unwrap();
        flow.step(&assets, &mut sim, 64).unwrap();
        for _ in 0..159 {
            assert_eq!(flow.step(&assets, &mut sim, 0).unwrap(), Outcome::Active);
        }
        assert_eq!(flow.step(&assets, &mut sim, 0).unwrap(), Outcome::Active);
        assert_eq!(flow.phase, Phase::Territory);
        let mut finished = false;
        for i in 0..1500 {
            if i % 8 == 0 {
                briefing(&assets, &flow).unwrap();
            }
            if flow.step(&assets, &mut sim, 64).unwrap()
                == (Outcome::BeginMission { house, stage: 1 })
            {
                finished = true;
                break;
            }
        }
        assert!(finished);
        assert_eq!(
            flow.deployment.as_ref().unwrap().phase,
            DeploymentPhase::Returned
        );
        assert_eq!(sim.tick(), 0);
        briefing(&assets, &flow).unwrap();
    }
}
