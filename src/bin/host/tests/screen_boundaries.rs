//! Native screen transitions with pending sound and malformed campaign data.

use super::*;

#[test]
#[ignore = "requires locally extracted settings and battlefield graphics and a native audio device"]
fn settings_fade_drains_the_deferred_sound_on_its_display_interrupt() {
    use openburseg::audio::{dispatch::Cue, Delivery};

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            ..idle
        },
    );
    for _ in 0..8 {
        if host.settings_fade.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.settings_fade.is_some());
    let maps = &host.assets.audio.maps;
    let (effect, sequence) = (0..=u16::MAX)
        .find_map(|effect| {
            maps.event(effect)
                .filter(|&id| {
                    (20..=60).contains(&id) && maps.delivery(id) == Some(Delivery::Deferred)
                })
                .map(|sequence| (effect, sequence))
        })
        .unwrap();
    host.simulation
        .world_mut()
        .unwrap()
        .sound_cues
        .push(Cue::Effect(effect));
    host.simulation
        .apply_input(
            &host.assets,
            &mut host.control,
            Input::B,
            host.camera.viewport(),
        )
        .unwrap();
    assert_eq!(host.simulation.sound().unwrap().pending(), Some(sequence));
    let tick = host.simulation.tick();
    let display_tick = host.simulation.display_tick();

    observe(&mut host, idle);

    assert!(host.settings_fade.is_some());
    assert!(host.simulation.display_tick() > display_tick);
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.sound().unwrap().pending(), None);
    assert!(host.simulation.take_sound_commands().is_empty());
    for _ in 0..7 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), tick);
    }
    assert!(host.settings_fade.as_ref().is_none_or(|(fade, _, _)| fade.finished()));
}

#[test]
#[ignore = "requires locally extracted briefing graphics and a native audio device"]
fn briefing_aborts_if_the_territory_destination_cannot_be_loaded() {
    use openburseg::campaign::briefing::Phase;

    let mut host = direct_mission();
    let mut flow =
        BriefingFlow::begin_campaign(&host.assets, &mut host.simulation, House::Ordos, 2).unwrap();
    flow.phase = Phase::DeploymentWait {
        remaining: 1,
        second: true,
    };
    flow.stage = 0;
    host.briefing_flow = Some(flow);
    let tick = host.simulation.tick();
    {
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
        assert!(matches!(result, Poll::Ready(FrameFlow::Abort)));
        assert!(draw.is_none());
    }
    assert!(host.mission_entry.is_none());
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}
