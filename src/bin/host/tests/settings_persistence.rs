use super::*;

#[test]
fn pause_persists_preferences_across_loads_without_writing_for_actions() {
    use openburseg::{audio::dispatch::SoundMode, pause::Graphics};
    use std::{fs, path::PathBuf};

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let scratch = Scratch(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("pause-settings-test-{}", std::process::id())),
    );
    let path = scratch.0.join("settings.ini");
    let mut host = authored_mission();
    host.settings = settings::Settings::read(Some(path.clone()));
    host.pause_menu = PauseMenu::open(&host.assets, &mut host.simulation, 0);
    assert!(host.pause_menu.is_some());

    let idle = graphics::Frame {
        window: (320., 224.),
        ..Default::default()
    };
    let press = |host: &mut Host, row, keys: &'static [KeyCode]| {
        let hover = graphics::Frame {
            mouse: (85., 40. + row as f32 * 16.),
            ..idle
        };
        observe(host, hover);
        observe(host, graphics::Frame { keys, ..hover });
        observe(host, hover);
    };

    press(&mut host, 1, &[KeyCode::Enter]);
    let save = saves::entries()[0];
    assert!(!path.exists());
    press(&mut host, 7, &[KeyCode::Enter]);
    press(&mut host, 3, &[KeyCode::Right]);
    press(&mut host, 3, &[KeyCode::Enter]);
    press(&mut host, 4, &[KeyCode::Enter]);
    assert!(!path.exists());

    press(&mut host, 1, &[KeyCode::Enter]);
    press(&mut host, 2, &[KeyCode::Enter]);
    press(&mut host, 5, &[KeyCode::Enter]);
    press(&mut host, 0, &[KeyCode::Enter]);
    press(&mut host, 6, &[KeyCode::Enter]);
    for row in 1..=5 {
        press(&mut host, row, &[KeyCode::Enter]);
    }

    press(&mut host, 0, &[KeyCode::Enter]);
    press(&mut host, 8, &[KeyCode::Enter]);
    assert!(host.settings.modern_mouse() && !host.settings.left_hand());
    press(&mut host, 1, &[KeyCode::Enter]);
    press(&mut host, 2, &[KeyCode::Right]);
    assert!(host.settings.adaptive_cursor());
    press(&mut host, 4, &[KeyCode::Enter]);
    assert!(host.settings.attack_own_base());
    press(&mut host, 3, &[KeyCode::Enter]);
    let reloaded = settings::Settings::read(Some(path.clone()));
    assert!(!reloaded.adaptive_cursor());
    assert!(!reloaded.attack_own_base());
    assert!(!reloaded.modern_mouse() && reloaded.left_hand());
    let graphics = reloaded.graphics(Graphics::default());
    assert!(!graphics.extended);
    assert_eq!(graphics.ui, 105);
    assert!(graphics.linear);
    assert_eq!(graphics.effect, 1);
    let original = fs::read_to_string(&path).unwrap();
    let marked = format!("{original}# check that actions leave the file untouched\n");
    fs::write(&path, &marked).unwrap();
    press(&mut host, 0, &[KeyCode::Enter]);
    press(&mut host, 1, &[KeyCode::Enter]);
    press(&mut host, 7, &[KeyCode::Enter]);
    press(&mut host, 4, &[KeyCode::Enter]);
    assert_eq!(fs::read_to_string(&path).unwrap(), marked);

    host.settings = reloaded;
    let snapshot = saves::load(&host.assets, save.millis).unwrap();
    assert_eq!(
        snapshot.simulation.sound_preferences(),
        Preferences::default()
    );
    assert!(snapshot.simulation.world().radar_enabled);
    assert!(host.restore(snapshot));
    assert_eq!(
        host.simulation.sound_preferences(),
        Preferences {
            music: false,
            effects: false,
            mode: SoundMode::Warm,
        }
    );
    assert!(!host.simulation.world().radar_enabled);
    assert_eq!(fs::read_to_string(&path).unwrap(), marked);

    host.pause_menu = PauseMenu::open(&host.assets, &mut host.simulation, 0);
    let persisted = host.settings.graphics(Graphics::default());
    host.pause_menu.as_mut().unwrap().graphics = persisted;
    press(&mut host, 6, &[KeyCode::Enter]);
    press(&mut host, 1, &[KeyCode::Enter]);
    for (row, times) in [(4, 2), (5, 2)] {
        for _ in 0..times {
            press(&mut host, row, &[KeyCode::Right]);
        }
    }
    let reloaded = settings::Settings::read(Some(path.clone())).graphics(Graphics::default());
    assert!(reloaded.extended);
    assert_eq!(
        (
            reloaded.pixel_filter,
            reloaded.display_effect,
            reloaded.effect
        ),
        (2, 2, 1)
    );
    assert_eq!(
        (reloaded.ui, reloaded.linear, reloaded.zoom),
        (105, true, 100)
    );

    for (fullscreen, keys, mode) in [
        (true, &[KeyCode::Enter], "fullscreen"),
        (false, &[KeyCode::Left], "windowed"),
    ] {
        press(&mut host, 8, keys);
        assert_eq!(host.settings.window_mode(), Some(fullscreen));
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains(&format!("window_mode={mode}\n")));
        let restarted = settings::Settings::read(Some(path.clone()));
        assert_eq!(crate::window_config(&restarted).fullscreen, fullscreen);
        assert_eq!(restarted.graphics(Graphics::default()), reloaded);
    }
}

#[test]
fn relay_settings_survive_restart_and_other_menu_changes() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("relay-settings-{}.ini", std::process::id()));
    let load = || settings::Settings::read(Some(path.clone()));
    let mut session = load();
    let default = session.relay_url().to_owned();
    match option_env!("BURSEG_RELAY") {
        None | Some("") => assert_eq!(default, "wss://ob-relay.dubinkin.me"),
        Some(url) => assert_eq!(default, url),
    }
    std::fs::write(&path, "relay_url=wss://manual.example.com\n").unwrap();
    assert_eq!(load().relay_url(), "wss://manual.example.com");
    let custom = if default == "wss://other.example.org:8443/game" {
        "wss://second.example.org"
    } else {
        "wss://other.example.org:8443/game"
    };
    session.save_relay(custom);
    let mut restarted = load();
    assert_eq!(restarted.relay_url(), custom);
    restarted.request_window_mode(Some(true));
    restarted.save_relay("wss://example.org\nmusic=false");
    restarted.save_relay("wss://user:password@example.org");
    assert_eq!(load().relay_url(), custom);
    let ini = std::fs::read_to_string(&path).unwrap();
    assert!(ini.contains(&format!("relay_url={custom}\n")));
    assert!(ini.contains("window_mode=fullscreen"));
    restarted.save_relay("");
    assert_eq!(load().relay_url(), default);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn multiplayer_music_toggle_persists_across_restarts() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("music-settings-{}.ini", std::process::id()));
    let mut host = authored_mission();
    assert!(host.simulation.sound_preferences().music);
    for enabled in [false, true] {
        let mut settings = settings::Settings::read(Some(path.clone()));
        settings.toggle_music(&mut host.simulation);
        assert_eq!(host.simulation.sound_preferences().music, enabled);
        let mut fresh = authored_mission();
        settings::Settings::read(Some(path.clone())).apply_mission(&mut fresh.simulation);
        assert_eq!(fresh.simulation.sound_preferences().music, enabled);
    }
    std::fs::remove_file(path).unwrap();
}
