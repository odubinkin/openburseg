use super::*;

#[test]
#[ignore = "requires locally extracted campaign, settings, and mission artwork and a native audio device"]
fn choosing_another_house_defers_mission_load_until_after_the_briefing() {
    use openburseg::pause::{Confirmation, Screen};

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            ..idle
        },
    );
    for _ in 0..70 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.pause_menu.is_some());
    let frozen = host.simulation.tick();
    for _ in 0..4 {
        observe(
            &mut host,
            graphics::Frame {
                keys: &[KeyCode::Down],
                ..idle
            },
        );
        for _ in 0..8 {
            observe(&mut host, idle);
        }
    }
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 5);
    observe(&mut host, accept);
    observe(&mut host, idle);
    assert_eq!(
        host.pause_menu.as_ref().unwrap().screen,
        Screen::Confirmation(Confirmation::AnotherHouse)
    );
    observe(&mut host, idle);
    observe(&mut host, accept);
    for _ in 0..80 {
        observe(&mut host, idle);
        if host
            .house_chooser
            .as_ref()
            .is_some_and(|chooser| chooser.tick > 0)
        {
            break;
        }
    }
    let chooser = host.house_chooser.as_ref().unwrap();
    assert_eq!(chooser.x, HouseChooser::FIRST_X);
    assert_eq!(host.simulation.tick(), frozen);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Right],
            ..idle
        },
    );
    for _ in 0..22 {
        observe(&mut host, idle);
    }
    assert_eq!(host.house_chooser.as_ref().unwrap().x, 120);
    observe(&mut host, accept);
    assert!(host.house_chooser.is_none());
    assert_eq!(host.briefing_flow.as_ref().unwrap().house, House::Ordos);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);

    for tick in 0..1000 {
        observe(
            &mut host,
            graphics::Frame {
                elapsed: 0.080,
                ..if tick % 2 == 0 { idle } else { accept }
            },
        );
        if host.briefing_flow.is_none() {
            break;
        }
        assert_eq!(host.simulation.tick(), frozen);
    }
    assert!(host.briefing_flow.is_none());
    assert_eq!(host.simulation.world().mission.house, House::Ordos);
    assert_eq!(host.simulation.world().mission.stage, 1);
    assert_eq!(host.simulation.tick(), 0);
    assert!(host.mission_entry.as_ref().unwrap().loading());
    for _ in 0..80 {
        if host.simulation.tick() > 0 {
            break;
        }
        observe(
            &mut host,
            graphics::Frame {
                elapsed: 0.080,
                ..idle
            },
        );
    }
    assert!(host.mission_entry.is_none());
    assert!(host.simulation.tick() > 0);
}

#[test]
#[ignore = "requires locally extracted campaign results and finale graphics and a native audio device"]
fn campaign_results_route_a_regular_victory_to_briefing_and_the_final_victory_to_credits() {
    for stage in [2, 9] {
        let (assets, simulation, audio) = won_mission(stage);
        let idle = graphics::Frame {
            elapsed: 0.080,
            ..Default::default()
        };
        let acknowledge = graphics::Frame {
            keys: &[KeyCode::Backspace, KeyCode::C],
            ..idle
        };
        let mut startup = pin!(start(
            assets,
            simulation,
            audio,
            true,
            settings::Settings::default()
        ));
        let Poll::Ready(host) = graphics::step(startup.as_mut(), idle).0 else {
            panic!("victory did not initialize the battlefield"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        let mut host = host.unwrap();
        let (mut saw_banner, mut saw_message, mut saw_statistics) = (false, false, false);
        for tick in 0..2000 {
            if host.briefing_flow.is_some() || host.finale.is_some() {
                break;
            }
            if let Some(ending) = &host.ending {
                assert_eq!(ending.report.house, House::Atreides);
                saw_banner |= matches!(ending.phase, ResultPhase::Banner(_));
                saw_message |= matches!(ending.phase, ResultPhase::Message(_));
                saw_statistics |= matches!(ending.phase, ResultPhase::Statistics(_));
            }
            observe(&mut host, if tick % 2 == 0 { idle } else { acknowledge });
        }
        assert!(saw_banner && saw_message);
        assert!(host.ending.is_none());
        if stage < 9 {
            assert!(saw_statistics);
            assert_eq!(host.briefing_flow.as_ref().unwrap().stage, 3);
            assert_eq!(host.simulation.world().mission.stage, 2);
        } else {
            assert!(host.briefing_flow.is_none());
            assert_eq!(host.finale.as_ref().unwrap().origin, Origin::Victory);
            for _ in 0..1500 {
                if host.finale.as_ref().unwrap().phase == FinalePhase::Credits {
                    break;
                }
                observe(&mut host, idle);
            }
            assert_eq!(host.finale.as_ref().unwrap().phase, FinalePhase::Credits);
            assert_eq!(host.simulation.world().mission.stage, 9);
        }
    }
}

#[test]
#[ignore = "requires the local campaign passwords, password and briefing graphics, and a native audio device"]
fn password_cancel_returns_to_settings_and_an_accepted_password_opens_its_briefing() {
    use openburseg::pause::Screen;

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let start = graphics::Frame {
        keys: &[KeyCode::P],
        ..idle
    };
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    let down = graphics::Frame {
        keys: &[KeyCode::Down],
        ..idle
    };
    observe(&mut host, start);
    for _ in 0..70 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    let frozen = host.simulation.tick();
    let open_password = |host: &mut Host| {
        assert_eq!(host.pause_menu.as_ref().unwrap().option, 1);
        for option in 2..=3 {
            observe(host, down);
            observe(host, idle);
            for _ in 0..32 {
                if !host.pause_menu.as_ref().unwrap().moving() {
                    break;
                }
                observe(host, idle);
            }
            assert_eq!(host.pause_menu.as_ref().unwrap().option, option);
        }
        observe(host, accept);
        for _ in 0..100 {
            let menu = host.pause_menu.as_ref().unwrap();
            if menu.screen == Screen::Password && !menu.moving() {
                return;
            }
            observe(host, idle);
        }
        panic!("password screen never finished opening"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    open_password(&mut host);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Escape],
            ..idle
        },
    );
    for _ in 0..120 {
        let menu = host.pause_menu.as_ref().unwrap();
        if menu.screen == Screen::Options && !menu.moving() {
            break;
        }
        observe(&mut host, idle);
    }
    assert_eq!(host.pause_menu.as_ref().unwrap().screen, Screen::Options);
    assert_eq!(host.simulation.tick(), frozen);
    assert!(host.briefing_flow.is_none());

    open_password(&mut host);
    let code = host.assets.campaign.password(House::Ordos, 2).unwrap();
    let editor = &mut host.pause_menu.as_mut().unwrap().password;
    assert!(code.into_iter().all(|letter| editor.edit(letter)));
    observe(&mut host, accept);
    assert_eq!(host.pause_menu.as_ref().unwrap().password.accepted_wait, 50);
    for _ in 0..50 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), frozen);
        assert!(host.briefing_flow.is_none());
    }
    for _ in 0..32 {
        if host.briefing_flow.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    let briefing = host.briefing_flow.as_ref().unwrap();
    assert_eq!((briefing.house, briefing.stage), (House::Ordos, 2));
    assert!(briefing.retains_gameplay_callback());
    let published = host.simulation.display_tick();
    observe(&mut host, idle);
    assert!(host.simulation.display_tick() > published);
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}

#[test]
#[ignore = "requires locally extracted credits, title, and house selection graphics and a native audio device"]
fn exiting_the_credits_cold_restarts_the_host_and_returns_to_house_selection() {
    let mut host = direct_mission();
    let idle = graphics::Frame {
        elapsed: 0.100,
        ..Default::default()
    };
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    host.finale = Some(Finale::begin(House::Atreides, Origin::Password, 0).unwrap());
    let frozen = host.simulation.tick();
    for _ in 0..4000 {
        let finale = host.finale.as_ref().unwrap();
        if finale
            .credits
            .as_ref()
            .is_some_and(|credits| credits.can_exit)
        {
            break;
        }
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), frozen);
    }
    assert!(
        host.finale
            .as_ref()
            .unwrap()
            .credits
            .as_ref()
            .unwrap()
            .can_exit
    );
    observe(&mut host, accept);
    for _ in 0..50 {
        if host.finale.as_ref().unwrap().phase == FinalePhase::ResetRequested {
            break;
        }
        observe(&mut host, idle);
    }
    assert_eq!(
        host.finale.as_ref().unwrap().phase,
        FinalePhase::ResetRequested
    );

    {
        let mut restart = pin!(host.step_frame());
        let flow = (0..1600)
            .find_map(|tick| {
                let input = if tick % 4 == 0 { accept } else { idle };
                match graphics::step(restart.as_mut(), input).0 {
                    Poll::Ready(flow) => Some(flow),
                    Poll::Pending => None,
                }
            })
            .unwrap();
        assert!(matches!(flow, FrameFlow::Next));
    }
    assert!(host.finale.is_none());
    assert!(host.cold_entry);
    assert!(host.house_chooser.is_some());
    assert_eq!(host.simulation.tick(), 0);
}
