//! Host behavior when a frame cannot advance an actor pass.

use super::*;

#[test]
#[ignore = "requires locally extracted radar, title, and briefing artwork and a native audio device"]
fn interrupted_radar_restarts_the_session_before_cold_entry_into_a_new_mission() {
    use openburseg::world::geometry::Position;

    let mut host = direct_mission();
    let world = host.simulation.world_mut().unwrap();
    let owner = world.mission.house.id();
    world.houses[owner].technology |= 1 << 18;
    world.houses[owner].power_used = 31;
    world.houses[owner].power_produced = 35;
    assert!(world.update_radar());
    for _ in 0..3 {
        assert!(!world.advance_radar(&host.assets.radar, i16::MAX as u16));
    }
    world
        .impact(
            &host.assets,
            1,
            Position {
                x: 53 * 256 + 128,
                y: 65 * 256 + 128,
            },
            host.assets.catalog.buildings[14].stats.max_health,
            None,
            &mut GameRandom::new([61, 89, 177]),
        )
        .unwrap();
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    let tick = host.simulation.tick();
    {
        let mut interrupted = pin!(host.step_frame());
        let (flow, draw) = graphics::step(interrupted.as_mut(), idle);
        assert!(matches!(flow, Poll::Ready(FrameFlow::Next)));
        assert!(draw.is_none());
    }
    assert!(host.simulation.restart_requested());
    assert_eq!(host.simulation.tick(), tick);
    {
        let mut restart = pin!(host.step_frame());
        let flow = (0..1600).find_map(|tick| {
            let input = if tick % 4 == 0 { accept } else { idle };
            match graphics::step(restart.as_mut(), input).0 {
                Poll::Ready(flow) => Some(flow),
                Poll::Pending => None,
            }
        });
        assert!(matches!(flow, Some(FrameFlow::Next)));
    }
    assert!(!host.simulation.restart_requested());
    assert!(host.cold_entry);
    assert!(host.house_chooser.is_some());
    for tick in 0..1200 {
        if host.mission_entry.is_some() {
            break;
        }
        observe(&mut host, if tick % 3 == 0 { accept } else { idle });
        assert_eq!(host.simulation.tick(), 0);
    }
    assert!(host.house_chooser.is_none());
    assert!(host.briefing_flow.is_none());
    assert!(host.mission_entry.as_ref().unwrap().loading());
    assert_eq!(host.simulation.world().mission.stage, 1);
    for _ in 0..80 {
        if host.simulation.tick() > 0 {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(!host.cold_entry);
    assert!(host.mission_entry.is_none());
    assert!(host.simulation.tick() > 0);
}

#[test]
#[ignore = "requires locally extracted battlefield and campaign artwork and a native audio device"]
fn a_victory_discovered_during_gameplay_suspends_the_next_actor_pass() {
    use openburseg::world::economy::MissionOutcome;

    let mut host = direct_mission();
    let world = host.simulation.world_mut().unwrap();
    world.mission.conditions.ending_flags = 4;
    world.mission.conditions.victory_flags = 4;
    world.houses[world.mission.house.id()].credit_goal = 0;
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    let initial_tick = host.simulation.tick();
    assert_eq!(host.simulation.outcome(), MissionOutcome::Running);
    for _ in 0..200 {
        observe(&mut host, idle);
        if host.ending.is_some() {
            break;
        }
    }
    assert_eq!(host.simulation.outcome(), MissionOutcome::Victory);
    assert!(host.ending.is_some());
    let ended_at = host.simulation.tick();
    assert!(ended_at > initial_tick);
    for _ in 0..4 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), ended_at);
    }
    let mut finished = host.simulation.clone();
    let (mut control, mut navigation, mut tick) = (host.control, host.navigation, host.tick);
    assert!(finish_input_pass(
        &host.assets,
        &mut finished,
        &mut control,
        &mut host.sprite_frames.clone(),
        host.camera,
        &mut navigation,
        &mut tick,
        false,
    ));
    assert_eq!(finished.tick(), ended_at);
    assert_eq!(finished.outcome(), MissionOutcome::Victory);
}

#[test]
#[ignore = "requires locally extracted battlefield art and a native audio device"]
fn only_a_right_click_inside_the_picture_queues_selection_restore() {
    use openburseg::world::control::Selection;

    let mut host = direct_mission();
    let world = host.simulation.world();
    let unit = world
        .units()
        .iter()
        .find(|unit| unit.owner == House::Atreides && unit.position().is_some())
        .unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let selected = Some(Selection::Unit(unit.id));
    let restored = Some(Selection::Building(yard.id));
    host.control.selection = selected;
    host.control.retained_building = Some(yard.id);
    host.control.previous_building = Some(yard.id);
    host.clock.clear();
    let tick = host.simulation.tick();
    let inside = graphics::Frame {
        elapsed: 0.0,
        mouse: (450.0, 275.0),
        ..Default::default()
    };
    let outside = graphics::Frame { mouse: (-30.0, 19.0), ..inside };
    for buttons in [&[MouseButton::Left][..], &[MouseButton::Right][..]] {
        observe(&mut host, inside);
        observe(&mut host, graphics::Frame { buttons, ..outside });
        assert!(host.pending_mouse.is_none());
    }
    observe(&mut host, inside);
    observe(
        &mut host,
        graphics::Frame {
            buttons: &[MouseButton::Right],
            ..inside
        },
    );
    assert_eq!(host.pending_mouse, Some(Input::B));
    assert_eq!(host.control.selection, selected);
    assert_eq!(host.simulation.tick(), tick);

    let idle = graphics::Frame {
        elapsed: 0.080,
        ..outside
    };
    let mut frames = 0;
    while frames < 4 && host.control.selection != restored {
        observe(&mut host, idle);
        frames += 1;
    }
    assert_eq!(host.control.selection, restored);
    assert!(host.pending_mouse.is_none());
    assert!(host.simulation.tick() > tick);
}

#[test]
#[ignore = "requires locally extracted battlefield art and a native audio device"]
fn blocked_actor_pass_freezes_the_mission_and_keeps_the_small_window_drawable() {
    use openburseg::emc::Module;

    let mut host = direct_mission();
    let visual = graphics::Frame {
        window: (160.0, 112.0),
        elapsed: 0.080,
        ..Default::default()
    };
    assert!(host.assets.programs.remove(&Module::Unit).is_some());
    let mut drew_scaled_frame = false;
    for _ in 0..16 {
        if host.halted {
            break;
        }
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(task.as_mut(), visual);
        assert!(result.is_pending());
        let frame = draw.expect("blocked gameplay must still present its latest scene");
        assert_eq!(frame.size, (160.0, 112.0));
        assert_eq!(frame.position, (0.0, 0.0));
        drew_scaled_frame = true;
        assert!(matches!(
            graphics::step(task.as_mut(), visual).0,
            Poll::Ready(FrameFlow::Next)
        ));
    }
    assert!(drew_scaled_frame);
    assert!(host.halted);
    assert!(host.simulation.world_mut().is_none());
    let frozen = host.simulation.tick();
    let random = host.simulation.random();
    for _ in 0..3 {
        observe(&mut host, visual);
        assert_eq!(host.simulation.tick(), frozen);
        assert_eq!(host.simulation.random(), random);
    }
    let quit = graphics::Frame {
        keys: &[KeyCode::Escape],
        ..visual
    };
    {
        let mut task = pin!(host.step_frame());
        assert!(matches!(
            graphics::step(task.as_mut(), quit).0,
            Poll::Ready(FrameFlow::Stop)
        ));
    }
    observe(&mut host, visual);
    let mut run = pin!(host.run());
    assert!(matches!(
        graphics::step(run.as_mut(), quit).0,
        Poll::Ready(())
    ));
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn failed_initial_battlefield_projection_closes_before_the_first_host_frame() {
    let missing_terrain = || {
        let (mut assets, audio) = stock_graphics_with_silent_audio();
        let simulation =
            MissionSimulation::load_scenario(&assets, House::Atreides, 5, GameRandom::cold_start())
                .unwrap();
        assets.battlefield.metatiles.clear();
        (assets, simulation, audio)
    };
    let (assets, simulation, audio) = missing_terrain();
    let mut boot = pin!(start(assets, simulation, audio, true));
    let (outcome, draw) = graphics::step(boot.as_mut(), graphics::Frame::default());
    assert!(matches!(outcome, Poll::Ready(None)));
    assert!(draw.is_none());

    let (assets, simulation, audio) = missing_terrain();
    let mut launch = pin!(run(assets, simulation, audio, true));
    let (outcome, draw) = graphics::step(launch.as_mut(), graphics::Frame::default());
    assert!(matches!(outcome, Poll::Ready(())));
    assert!(draw.is_none());
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn unreadable_battlefield_stops_both_directions_of_the_panel_transition() {
    for direction in [FadeDirection::Black, FadeDirection::Reveal] {
        let mut host = direct_mission();
        if direction == FadeDirection::Black {
            let yard = host
                .simulation
                .world()
                .buildings()
                .iter()
                .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
                .unwrap();
            let (id, origin) = (yard.id, yard.origin);
            open_panel(&mut host, id, origin);
        }
        host.panel_fade = Some(panel_transition::PanelFade {
            phase: match direction {
                FadeDirection::Black => panel_transition::PanelFadePhase::Opening { waits: 0 },
                FadeDirection::Reveal => panel_transition::PanelFadePhase::Revealing,
            },
            fade: RasterFade::new(host.last_live.clone(), host.last_palette, direction),
        });
        host.assets.battlefield.metatiles.clear();
        let tick = host.simulation.tick();
        let input = graphics::Frame {
            elapsed: if direction == FadeDirection::Black {
                0.022
            } else {
                0.0
            },
            ..Default::default()
        };
        {
            let mut task = pin!(host.step_frame());
            let (outcome, drawn) = graphics::step(task.as_mut(), input);
            assert!(
                matches!(outcome, Poll::Ready(FrameFlow::Stop)),
                "fade direction {direction:?} left the frame running" // coverage-exclude: This diagnostic runs only when the test fails.
            );
            assert!(drawn.is_none());
        }
        assert_eq!(host.simulation.tick(), tick);
    }
}

#[test]
#[ignore = "requires locally extracted settings and finale graphics and a native audio device"]
fn submitting_a_practice_finale_password_leaves_the_mission_paused() {
    use openburseg::{
        assets::{AssetSource, FileAssets, Result, sha256_hex},
        campaign::CampaignAssets,
        pause::Screen,
    };
    use std::{fmt::Write, path::Path};

    struct PracticePasswords<'a> {
        stock: FileAssets<'a>,
        table: Vec<u8>,
    }

    impl AssetSource for PracticePasswords<'_> {
        fn resource(&self, name: &str) -> Result<Vec<u8>> {
            if name == "campaign/statistics/passwords.tsv" {
                Ok(self.table.clone())
            } else {
                self.stock.resource(name)
            }
        }
    }

    let mut table = String::from("password\taction\thouse\tstage\n");
    for house in 0..3 {
        for stage in 2..=9 {
            let prefix = char::from(b'Q' + house);
            let suffix = char::from(b'C' + stage);
            writeln!(
                table,
                "TRIALKEY{prefix}{suffix}\tcampaign\t{house}\t{stage}"
            )
            .unwrap();
        }
    }
    for (index, effect) in ["finale", "reveal", "credits", "debug", "version"]
        .into_iter()
        .enumerate()
    {
        let letter = char::from(b'Q' + index as u8);
        writeln!(table, "PRACTICEX{letter}\t{effect}\t-\t-").unwrap();
    }
    let stock = FileAssets(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")));
    let manifest = String::from_utf8(stock.resource("asset-manifest.tsv").unwrap()).unwrap();
    let hash = sha256_hex(table.as_bytes());
    assert!(!manifest.lines().any(|line| line.ends_with(&hash)));
    let stock_passwords = stock.resource("campaign/statistics/passwords.tsv").unwrap();
    for row in table.lines().skip(1) {
        let (code, _) = row.split_once('\t').unwrap();
        assert!(
            !stock_passwords
                .windows(code.len())
                .any(|bytes| bytes == code.as_bytes())
        );
    }
    let mut host = direct_mission();
    host.assets.campaign = CampaignAssets::load(&PracticePasswords {
        stock,
        table: table.into_bytes(),
    })
    .unwrap();
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            ..Default::default()
        },
    );
    for _ in 0..80 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, graphics::Frame::default());
    }
    let menu = host.pause_menu.as_mut().unwrap();
    menu.screen = Screen::Password;
    for byte in *b"PRACTICEXQ" {
        assert!(menu.password.edit(byte));
    }
    let tick = host.simulation.tick();
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            ..Default::default()
        },
    );
    assert_eq!(host.pause_menu.as_ref().unwrap().password.accepted_wait, 50);
    for _ in 0..140 {
        if host.finale.is_some() {
            break;
        }
        observe(&mut host, graphics::Frame::default());
        assert_eq!(host.simulation.tick(), tick);
    }
    assert_eq!(host.finale.as_ref().unwrap().origin, Origin::Password);
    assert!(host.pause_menu.is_none());
    assert!(host.briefing_flow.is_none());
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}

#[test]
#[ignore = "requires locally extracted construction and battlefield graphics and a native audio device"]
fn mouse_confirmation_ends_placement_after_the_yard_delivers_its_structure() {
    use openburseg::{
        mission::BuildingKind,
        world::construction::{EconomyTick, Product},
    };

    let mut host = direct_mission();
    let house = House::Atreides;
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == house && building.kind.id() == 8)
        .unwrap();
    let (yard, origin) = (yard.id, yard.origin);
    assert_eq!(
        host.simulation.apply_input(
            &host.assets,
            &mut host.control,
            Input::A(origin),
            host.camera.viewport(),
        ),
        Ok(InputResult::Changed)
    );
    let kind = BuildingKind::from_id(9).unwrap();
    let mut random = host.simulation.random();
    let world = host.simulation.world_mut().unwrap();
    assert_eq!(
        world.request_production(&host.assets, yard, Product::Structure(kind), &mut random),
        Ok(true)
    );
    for _ in 0..1000 {
        let tick = world
            .building_economy_tick(&host.assets, yard, &mut random)
            .unwrap();
        if matches!(tick, EconomyTick::Production { complete: true, .. }) {
            break;
        }
        assert!(matches!(
            tick,
            EconomyTick::Production {
                complete: false,
                ..
            }
        ));
    }
    let child = world.structure_child(yard).unwrap();
    assert_eq!(host.control.ready_placement(world), Some((yard, kind)));
    let (point, site) = (16..HEIGHT as i32)
        .step_by(16)
        .flat_map(|y| (16..WIDTH as i32).step_by(16).map(move |x| (x, y)))
        .find_map(|point| {
            let site = host
                .camera
                .placement_cell(&host.assets, world, &host.control, point)?;
            world
                .placement(&host.assets, house, kind, site)
                .valid
                .then_some((point, site))
        })
        .expect("eligible construction site must be inside the viewport");
    let hover = graphics::Frame {
        mouse: (3.0 * point.0 as f32, 3.0 * point.1 as f32),
        ..Default::default()
    };
    for _ in 0..6 {
        observe(&mut host, hover);
    }
    assert!(!graphics::mouse_visible() && graphics::white_pointer_tip().is_none());
    assert_eq!(
        host.control.ready_placement(host.simulation.world()),
        Some((yard, kind))
    );
    observe(
        &mut host,
        graphics::Frame {
            buttons: &[MouseButton::Left],
            ..hover
        },
    );
    observe(&mut host, hover);
    let world = host.simulation.world();
    assert_eq!(host.control.ready_placement(world), None);
    assert_eq!(world.map.at(site).building, Some(child));
    assert_eq!(world.building(child).unwrap().kind, kind);
    assert_eq!(world.building(child).unwrap().owner, house);
}

#[test]
#[ignore = "requires locally extracted construction and battlefield graphics and a native audio device"]
fn an_unconfirmed_panel_reveal_halts_without_resuming_the_actor_pass() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (yard, origin) = (yard.id, yard.origin);
    let tick = open_panel(&mut host, yard, origin);
    let random = host.simulation.random();
    host.control.panel = None;
    host.shown_panel = None;
    host.panel_fade = Some(panel_transition::PanelFade {
        phase: panel_transition::PanelFadePhase::Revealing,
        fade: RasterFade::with_delay(host.last_live.clone(), host.last_palette, FadeDirection::Reveal, 1),
    });
    let frame = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    for _ in 0..20 {
        if host.halted {
            break;
        }
        observe(&mut host, frame);
        assert_eq!(host.simulation.tick(), tick);
    }
    assert!(host.halted);
    assert!(host.panel_fade.is_none());
    assert_eq!(host.simulation.random(), random);
    assert!(host.simulation.world_mut().is_none());
    let mut task = pin!(host.step_frame());
    let escape = graphics::Frame {
        keys: &[KeyCode::Escape],
        ..frame
    };
    assert!(matches!(
        graphics::step(task.as_mut(), escape).0,
        Poll::Ready(FrameFlow::Stop)
    ));
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn an_invalid_pending_card_selection_halts_panel_observations() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (yard, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, yard, origin);
    let projection = host.modal_projection.take().unwrap();
    assert_eq!(projection.producer(), yard);
    let previous_card = host.selection;
    let pending = host.ordinary_panel.as_mut().unwrap();
    pending.selection = host
        .assets
        .live
        .product_grid(&host.assets, host.simulation.world(), yard)
        .len();
    let before = host.simulation.random();

    observe(&mut host, graphics::Frame::default());

    assert!(host.halted);
    assert_eq!(host.control.panel, Some(yard));
    assert_eq!(host.selection, previous_card);
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(host.simulation.random(), before);
    assert!(host.simulation.world_mut().is_none());
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn an_invalid_window_animation_stops_presentation_without_advancing_actors() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (yard, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, yard, origin);
    let last = host.last_live.clone();
    let random = host.simulation.random();
    host.ordinary_panel.as_mut().unwrap().map_frames[0] = Some(usize::MAX);
    {
        let mut task = pin!(host.step_frame());
        let input = graphics::Frame {
            elapsed: 0.0,
            ..Default::default()
        };
        let (result, frame) = graphics::step(task.as_mut(), input);
        assert!(matches!(result, Poll::Ready(FrameFlow::Stop)));
        assert!(frame.is_none());
    }
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(host.simulation.random(), random);
    assert_eq!(host.last_live, last);
    assert_eq!(host.shown_panel, Some(yard));
    assert!(host.simulation.world_mut().is_none());
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn a_nonconverging_music_selector_freezes_the_gameplay_display() {
    let mut host = mission_with_repeating_music(33);
    assert!(!host.halted);
    let idle = graphics::Frame::default();
    for _ in 0..80 {
        let before = (host.simulation.tick(), host.simulation.display_tick());
        observe(&mut host, idle);
        if host.halted {
            assert_eq!(
                (host.simulation.tick(), host.simulation.display_tick()),
                before
            );
            assert!(host.simulation.world_mut().is_some());
            return;
        }
    }
    panic!("the repeated music selector did not stop gameplay"); // coverage-exclude: This diagnostic runs only when the test fails.
}

fn mission_with_repeating_music(deadline: u16) -> Host {
    let (mut assets, audio) = stock_graphics_with_silent_audio();
    let world = openburseg::world::World::from_assets(&assets, House::Atreides, 1).unwrap();
    let seed = GameRandom::controlled(0, 0, 0);
    assets.audio.maps.music[8].sequence = Some(0);
    assets.audio.maps.music[8].deadline = Some(deadline);
    let simulation = MissionSimulation::new(world, seed, 0, u64::MAX);
    enter_directly(assets, simulation, audio)
}

#[test]
#[ignore = "requires locally extracted mission art and a native audio device"]
fn a_reload_aborts_the_frame_before_gameplay_if_the_music_selector_cannot_advance() {
    let mut host = mission_with_repeating_music(132);
    host.simulation = host
        .simulation
        .reload_scenario(&host.assets, House::Ordos, 2)
        .unwrap();
    host.camera = Camera::new(host.simulation.world());
    host.mission_entry = Some(MissionEntry::after_briefing(&host.assets, false));
    let tick = host.simulation.tick();
    let random = host.simulation.random();
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    let mut aborted = false;
    for _ in 0..160 {
        let mut task = pin!(host.step_frame());
        let (flow, draw) = graphics::step(task.as_mut(), idle);
        if matches!(flow, Poll::Ready(FrameFlow::Abort)) {
            assert!(draw.is_none());
            aborted = true;
            break;
        }
        assert!(flow.is_pending());
        assert!(matches!(
            graphics::step(task.as_mut(), idle).0,
            Poll::Ready(FrameFlow::Next)
        ));
    }
    assert!(aborted);
    assert!(host.mission_entry.is_some());
    assert_eq!(host.simulation.world().mission.house, House::Ordos);
    assert_eq!(host.simulation.world().mission.stage, 2);
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.random(), random);
}

#[test]
#[ignore = "requires locally extracted mission art and a native audio device"]
fn restart_returns_before_drawing_when_the_initial_scenario_is_unavailable() {
    let mut host = direct_mission();
    let mut finale = Finale::begin(House::Atreides, Origin::Password, 0).unwrap();
    finale.phase = FinalePhase::ResetRequested;
    host.finale = Some(finale);
    let name = openburseg::assets::scenario_name('A', 1).unwrap();
    host.assets.scenarios.remove(&name).unwrap();
    let tick = host.simulation.tick();
    let random = host.simulation.random();

    {
        let mut restart = pin!(host.step_frame());
        let (flow, draw) = graphics::step(restart.as_mut(), graphics::Frame::default());
        assert!(matches!(flow, Poll::Ready(FrameFlow::Abort)));
        assert!(draw.is_none());
    }
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.random(), random);
    assert!(host.house_chooser.is_none());
}

#[test]
#[ignore = "requires locally extracted settings and battlefield graphics and a native audio device"]
fn settings_aborts_the_reveal_when_mission_music_cannot_be_reselected() {
    let mut host = mission_with_repeating_music(132);
    let idle = graphics::Frame::default();
    let start = graphics::Frame {
        keys: &[KeyCode::P],
        ..idle
    };
    observe(&mut host, start);
    for _ in 0..120 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.pause_menu.is_some());
    let frozen = host.simulation.tick();
    observe(&mut host, idle);
    observe(&mut host, start);
    for _ in 0..160 {
        let aborted = {
            let mut task = pin!(host.step_frame());
            match graphics::step(task.as_mut(), idle).0 {
                Poll::Ready(FrameFlow::Abort) => true,
                Poll::Pending => {
                    assert!(matches!(
                        graphics::step(task.as_mut(), idle).0,
                        Poll::Ready(FrameFlow::Next)
                    ));
                    false
                }
                _ => panic!("expected an active or aborted settings reveal"), // coverage-exclude: This diagnostic runs only when the test fails.
            }
        };
        assert_eq!(host.simulation.tick(), frozen);
        if aborted {
            assert!(host.pause_menu.is_some());
            return;
        }
    }
    panic!("settings never observed the blocked music selection"); // coverage-exclude: This diagnostic runs only when the test fails.
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn a_blocked_panel_music_poll_preserves_the_open_window_and_suspended_actors() {
    let mut host = mission_with_repeating_music(240);
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (yard, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, yard, origin);
    assert!(!host.halted);
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    for _ in 0..100 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), frozen);
        if host.halted {
            assert_eq!(host.control.panel, Some(yard));
            assert_eq!(host.shown_panel, Some(yard));
            assert!(host.simulation.world_mut().is_none());
            assert!(host.modal_projection.is_some());
            return;
        }
    }
    panic!("the panel continued observing an exhausted music selector"); // coverage-exclude: This diagnostic runs only when the test fails.
}

#[test]
#[ignore = "requires locally extracted campaign and battlefield graphics and a native audio device"]
fn a_missing_chooser_cursor_aborts_before_opening_the_selected_briefing() {
    let mut host = direct_mission();
    host.house_chooser = Some(HouseChooser::begin_from_mission(0));
    let frozen = host.simulation.tick();
    let idle = graphics::Frame {
        elapsed: 0.060,
        ..Default::default()
    };
    for _ in 0..80 {
        if host.house_chooser.as_ref().unwrap().tick > 0 {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.house_chooser.as_ref().unwrap().tick > 0);
    assert!(
        host.assets.battlefield.sprites.slots[27]
            .graphic
            .take()
            .is_some()
    );
    {
        let mut task = pin!(host.step_frame());
        let choose = graphics::Frame {
            keys: &[KeyCode::Enter],
            ..idle
        };
        let (outcome, draw) = graphics::step(task.as_mut(), choose);
        assert!(matches!(outcome, Poll::Ready(FrameFlow::Abort)));
        assert!(draw.is_none());
    }
    assert!(host.house_chooser.is_some());
    assert!(host.briefing_flow.is_none());
    assert_eq!(host.simulation.tick(), frozen);
}

#[test]
#[ignore = "requires locally extracted finale and battlefield graphics and a native audio device"]
fn the_finale_aborts_on_broken_scene_assets_and_keeps_the_mission_suspended() {
    let mut host = direct_mission();
    let frozen = host.simulation.tick();
    let input = graphics::Frame {
        elapsed: 0.08,
        ..Default::default()
    };
    for missing_palette in [true, false] {
        host.finale = Some(Finale::begin(House::Atreides, Origin::Password, 0).unwrap());
        let palette = host.assets.screens.palettes.remove(&7).unwrap();
        if !missing_palette {
            host.assets.screens.palettes.insert(7, palette.clone());
            let bank = host.assets.screens.screens[8].tile_bank;
            host.assets
                .screens
                .tiles
                .get_mut(&bank)
                .unwrap()
                .bytes
                .clear();
        }
        let mut aborted = false;
        for _ in 0..35 {
            let mut task = pin!(host.step_frame());
            let (outcome, draw) = graphics::step(task.as_mut(), input);
            if matches!(outcome, Poll::Ready(FrameFlow::Abort)) {
                assert!(draw.is_none());
                aborted = true;
                break;
            }
            assert!(outcome.is_pending());
            assert!(matches!(
                graphics::step(task.as_mut(), input).0,
                Poll::Ready(FrameFlow::Next)
            ));
        }
        assert!(aborted);
        assert_eq!(
            host.finale.as_ref().unwrap().scene_visible,
            !missing_palette
        );
        assert_eq!(host.simulation.tick(), frozen);
        host.assets.screens.palettes.insert(7, palette);
    }

    {
        let mut run = pin!(host.run());
        let returned =
            (0..35).any(|_| matches!(graphics::step(run.as_mut(), input).0, Poll::Ready(())));
        assert!(returned);
    }
    assert_eq!(host.simulation.tick(), frozen);
}

#[test]
#[ignore = "requires locally extracted campaign and battlefield graphics and a native audio device"]
fn gameplay_stops_if_the_completed_mission_score_has_no_rank() {
    let (assets, simulation, audio) = crate::tests::won_mission_with_score(2, u16::MAX);
    let initial = simulation.tick();
    let frame = graphics::Frame::default();
    let mut host = {
        let mut task = pin!(start(assets, simulation, audio, true));
        let Poll::Ready(host) = graphics::step(task.as_mut(), frame).0 else {
            panic!("direct entry did not initialize the completed mission"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        host.unwrap()
    };
    let view = FrameView {
        left: 0.0,
        top: 0.0,
        scale: 1.0,
        mouse: None,
        window_mouse: None,
        mouse_inside: false,
    };
    {
        let mut task = pin!(host.step_gameplay(0.0, view, 0));
        let (flow, draw) = graphics::step(task.as_mut(), frame);
        assert!(matches!(flow, Poll::Ready(FrameFlow::Stop)));
        assert!(draw.is_none());
    }
    assert!(host.ending.is_none());
    assert_eq!(host.simulation.tick(), initial);
}

#[test]
#[ignore = "requires locally extracted campaign and battlefield graphics and a native audio device"]
fn results_reject_an_invalid_campaign_handoff_without_loading_another_mission() {
    use openburseg::{campaign::briefing::ResultMessage, presentation::palette::MISSION_FADE_DELAY};

    let (assets, simulation, audio) = won_mission(2);
    let frame = graphics::Frame::default();
    let mut host = {
        let mut task = pin!(start(assets, simulation, audio, true));
        let Poll::Ready(host) = graphics::step(task.as_mut(), frame).0 else {
            panic!("the finished mission must initialize its host"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        host.unwrap()
    };
    let frozen = host.simulation.tick();
    let result = CampaignEnding::begin_at_with_control(
        &host.assets,
        &mut host.simulation,
        host.camera.viewport(),
        &mut host.control,
    )
    .unwrap();
    let view = FrameView {
        left: 0.0,
        top: 0.0,
        scale: 1.0,
        mouse: None,
        window_mouse: None,
        mouse_inside: false,
    };
    for invalid_finale in [false, true] {
        let mut invalid = result.clone();
        invalid.phase = ResultPhase::Returned(if invalid_finale {
            invalid.report.house = House::Fremen;
            Transition::EnterFinale
        } else {
            Transition::Reload(0)
        });
        host.ending = Some(invalid);
        {
            let mut task = pin!(host.step_results(frame.elapsed, view));
            let (outcome, draw) = graphics::step(task.as_mut(), frame);
            assert!(if invalid_finale {
                matches!(outcome, Poll::Ready(FrameFlow::Abort))
            } else {
                matches!(outcome, Poll::Ready(FrameFlow::Stop))
            });
            assert!(draw.is_none());
        }
        assert!(host.briefing_flow.is_none());
        assert!(host.finale.is_none());
        assert_eq!(host.simulation.tick(), frozen);
        assert_eq!(host.simulation.world().mission.stage, 2);
    }

    let data = &host.assets.campaign.briefing;
    let mut message = ResultMessage::begin(data, result.report.house, 2, true, 0).unwrap();
    let mut random = GameRandom::new([117, 47, 183]);
    for _ in 0..2 * MISSION_FADE_DELAY + 13 {
        message.step(data, &mut random, false).unwrap();
    }
    message.view.house = House::Fremen;
    for (elapsed, advance) in [(0.0, false), (0.080, true)] {
        let mut invalid = result.clone();
        invalid.phase = ResultPhase::Message(Box::new(message.clone()));
        host.ending = Some(invalid);
        host.result_clock.clear();
        let frame = graphics::Frame { elapsed, ..frame };
        let mut task = pin!(host.step_results(elapsed, view));
        let (outcome, draw) = graphics::step(task.as_mut(), frame);
        if advance {
            assert!(matches!(outcome, Poll::Ready(FrameFlow::Abort)));
        } else {
            assert!(matches!(outcome, Poll::Ready(FrameFlow::Stop)));
        }
        assert!(draw.is_none());
    }
    assert_eq!(host.simulation.tick(), frozen);
}
