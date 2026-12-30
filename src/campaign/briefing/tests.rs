use super::*;

#[test]
fn hover_uses_briefing_button_geometry_and_accepts_the_selected_row() {
    use crate::{battlefield::TileRef, world::World};

    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let button = |x, y| MentatPiece {
        x,
        y,
        columns: 2,
        rows: 2,
        tile: TileRef(0),
    };
    assets.campaign.briefing.set_test_mentat_pieces(
        house,
        vec![
            button(0, 0),
            button(0, 0),
            button(0, 0),
            button(-104, 40),
            button(-88, 40),
            button(-72, 40),
            button(-104, 64),
            button(-88, 64),
            button(-72, 64),
        ],
    );
    let world = World::from_assets(&assets, house, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut flow = BriefingFlow::begin_campaign(&assets, &mut sim, house, 1).unwrap();
    flow.phase = Phase::Choice(Choice::default());

    assert_eq!(
        flow.step_with_pointer(&assets, &mut sim, 0, Some((230, 198)))
            .unwrap(),
        Outcome::Active
    );
    assert_eq!(flow.choice_published_offset, 24);
    assert!(matches!(
        flow.phase,
        Phase::Choice(Choice { option: 1, .. })
    ));
    flow.step_with_pointer(&assets, &mut sim, 0, Some((215, 171)))
        .unwrap();
    assert_eq!(flow.choice_published_offset, 24);
    flow.step_with_pointer(&assets, &mut sim, 0, Some((230, 171)))
        .unwrap();
    assert_eq!(flow.choice_published_offset, 0);
    flow.step_with_pointer(&assets, &mut sim, 64, Some((230, 198)))
        .unwrap();
    assert_eq!(flow.kind, TextKind::Details);
    assert_eq!(flow.phase, Phase::Loading);
}

fn accept_second_briefing_option(
    assets: &GameAssets,
    sim: &mut MissionSimulation,
    flow: &mut BriefingFlow,
) {
    assert!((0..500).any(|i| {
        if matches!(flow.phase, Phase::Choice(_)) {
            return true;
        }
        assert_eq!(
            flow.step(assets, sim, if i % 2 == 0 { 0 } else { 64 })
                .unwrap(),
            Outcome::Active
        );
        false
    }));
    assert_eq!(flow.step(assets, sim, 0).unwrap(), Outcome::Active);
    assert_eq!(flow.step(assets, sim, 2).unwrap(), Outcome::Active);
    for _ in 0..12 {
        assert_eq!(flow.step(assets, sim, 0).unwrap(), Outcome::Active);
    }
    assert_eq!(flow.step(assets, sim, 64).unwrap(), Outcome::Active);
}

#[test]
fn settings_briefing_retains_the_mission_callback_through_its_black_wait() {
    use crate::world::World;

    let assets = crate::test_fixtures::assets();
    let house = House::Ordos;
    let world = World::from_assets(&assets, house, 4).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut flow = BriefingFlow::begin_from_settings(&assets, &mut sim, house, 4, 0).unwrap();
    let mut ticks = 0;
    while flow.retains_gameplay_callback() && ticks < 2 * MISSION_FADE_DELAY + 1 {
        assert_eq!(flow.step(&assets, &mut sim, 0).unwrap(), Outcome::Active);
        ticks += 1;
    }
    assert_eq!(ticks, 2 * MISSION_FADE_DELAY);
    assert_eq!(sim.session_display_tick(), u32::from(ticks));
    assert!(!flow.retains_gameplay_callback());
    assert!(matches!(
        flow.load,
        Some(MentatLoad::Blanked(MENTAT_UPLOAD_OBSERVATIONS))
    ));

    accept_second_briefing_option(&assets, &mut sim, &mut flow);
    assert_eq!(flow.kind, TextKind::Details);
    assert_eq!(flow.phase, Phase::Loading);
    assert_eq!(sim.tick(), 0);
}

#[test]
fn rejecting_the_introduction_returns_to_the_chooser_and_stays_returned() {
    use crate::world::World;

    let assets = crate::test_fixtures::assets();
    let house = House::Harkonnen;
    let world = World::from_assets(&assets, house, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut flow = BriefingFlow::begin(&assets, &mut sim, house, 1, true, 0).unwrap();
    accept_second_briefing_option(&assets, &mut sim, &mut flow);
    assert_eq!(flow.phase, Phase::IntroductionFade);
    assert!((0..48).any(|_| flow.step(&assets, &mut sim, 0).unwrap() == Outcome::ChooseHouse));
    assert_eq!(flow.phase, Phase::ChooserReturn);
    assert_eq!(flow.colors, [0; 64]);
    let tick = sim.session_display_tick();
    assert_eq!(
        flow.step(&assets, &mut sim, 64).unwrap(),
        Outcome::ChooseHouse
    );
    assert_eq!(sim.session_display_tick(), tick);
}

#[test]
fn acknowledged_result_message_stays_cleared_on_later_observations() {
    let assets = BriefingAssets::synthetic();
    let mut message = ResultMessage::begin(&assets, House::Ordos, 4, false, 29).unwrap();
    let mut rng = GameRandom::new([51, 170, 211]);
    let cleared = (0..1500)
        .any(|_| message.step(&assets, &mut rng, true).unwrap() == ResultMessageStep::Cleared);
    assert!(cleared);
    assert!(!message.awaiting_ack);
    assert_eq!(message.view.colors, [0; 64]);
    let now = message.view.now;
    let before = rng;
    for acknowledge in [false, true] {
        assert_eq!(
            message.step(&assets, &mut rng, acknowledge).unwrap(),
            ResultMessageStep::Cleared
        );
        assert_eq!(message.view.now, now);
        assert_eq!(rng, before);
    }
}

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
    assert_eq!(c.marker_offset, 24);
}

#[test]
fn authored_briefing_scroll_resets_wrap_width_at_a_line_feed() {
    assert_eq!(
        wrap_text(b"Chart\nnew paths?", 11).unwrap(),
        [b"Chart\nnew paths?".to_vec()]
    );
    assert!(wrap_text(b"Counterclockwise.", 6).is_err());
    assert!(wrap_text(b"Chart\tpaths?", 20).is_err());
    assert!(wrap_text(b"Chart paths?", 0).is_err());
    assert!(wrap_text(b"Chart paths?", 81).is_err());
    assert!(MentatText::new(vec![Vec::new()], 10).is_err());
}

#[test]
fn authored_mentat_phrases_advance_on_speech_and_reading_deadlines() {
    let phrases = wrap_text(b"Chart a path. Return safely?", 40).unwrap();
    let mut text = MentatText::new(phrases.clone(), 10).unwrap();
    assert_eq!(text.phrases(), phrases);
    assert_eq!(text.phrase(), b"");
    let mut random = GameRandom::new([53, 87, 143]);
    let mut step =
        |text: &mut MentatText, now, pressed| text.step(House::Ordos, 4, now, pressed, &mut random);
    assert!(!step(&mut text, 40, false));
    assert_eq!(text.phase, TextPhase::Delay);
    assert!(!step(&mut text, 41, false));
    assert!(!step(&mut text, 57, false));
    assert_eq!(text.phase, TextPhase::StartPhrase);
    assert!(!step(&mut text, 58, false));
    assert_eq!(text.phrase(), phrases[0]);
    assert_eq!(text.speech, Speech::Speaking);
    let duration = phrases[0].len() as u32 * 4;
    let speech_end = 58 + duration;
    assert!(!step(&mut text, speech_end, false));
    assert_eq!(text.speech, Speech::Speaking);
    assert!(!step(&mut text, speech_end + 1, false));
    assert_eq!(text.speech, Speech::Reading);
    let reading_end = speech_end + duration + duration / 2;
    assert!(!step(&mut text, reading_end, false));
    assert_eq!(text.phrase(), phrases[0]);
    assert!(!step(&mut text, reading_end + 1, false));
    assert_eq!(text.phrase(), phrases[1]);

    assert!(!step(&mut text, reading_end + 2, true));
    assert_eq!(text.phase, TextPhase::Finish);
    assert!(!step(&mut text, reading_end + 3, false));
    assert!(step(&mut text, reading_end + 4, false));
    assert!(step(&mut text, reading_end + 5, true));
}

#[test]
fn ordos_portrait_reverses_its_oscillation_and_resets_the_speech_pose() {
    let mut portrait = Portrait::default();
    let mut random = GameRandom::new([53, 87, 143]);
    let mut angles = std::collections::BTreeSet::new();
    let mut speech_frames = std::collections::BTreeSet::new();
    let mut primary_frames = std::collections::BTreeSet::new();
    for tick in 1..10_000 {
        let speech = match (tick / 170) % 3 {
            0 => Speech::Speaking,
            1 => Speech::Reading,
            _ => Speech::Idle,
        };
        portrait.step(House::Ordos, 4, speech, tick, &mut random);
        angles.insert(portrait.oscillation);
        if let Some(frame) = portrait.primary_frame {
            primary_frames.insert(frame);
        }
        if speech == Speech::Speaking {
            speech_frames.insert(portrait.speech_frame.unwrap());
        } else {
            assert_eq!(portrait.secondary, 0);
            assert_eq!(portrait.speech_frame, Some(0));
        }
    }
    assert_eq!(angles, [-2, -1, 0, 1, 2, 3].into_iter().collect());
    assert_eq!(primary_frames, (0..=4).collect());
    assert_eq!(speech_frames, (0..=4).collect());
}

#[test]
fn briefing_choice_can_return_to_the_first_option() {
    let mut choice = Choice::default();
    for (direction, option, offset) in [(2, 1, 24), (1, 0, 0)] {
        assert_eq!(choice.step(direction), ChoiceEvent::None);
        for _ in 0..11 {
            assert_eq!(choice.step(64), ChoiceEvent::None);
        }
        assert_eq!(choice.step(64), ChoiceEvent::Arrived);
        assert_eq!(choice.marker_offset, offset);
        assert_eq!(choice.step(64), ChoiceEvent::Accepted(option));
    }
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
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
        panic!("briefing did not reach choice"); // coverage-exclude: This diagnostic runs only when the test fails.
    }
    for house in [House::Harkonnen, House::Atreides, House::Ordos] {
        let mut flow = BriefingFlow::begin(&assets, &mut sim, house, 1, true, 0).unwrap();
        let initial = briefing(&assets, &flow).unwrap();
        to_choice(&assets, &mut sim, &mut flow);
        assert_ne!(initial, briefing(&assets, &flow).unwrap());
        flow.step(&assets, &mut sim, 0).unwrap();
        assert_eq!(flow.step(&assets, &mut sim, 64).unwrap(), Outcome::Active);
        let mut remaining = 24;
        while remaining != 0 && flow.kind == TextKind::Introduction {
            remaining -= 1;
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
