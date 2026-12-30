//! Startup screens own display ticks, not a mission scheduler. The
//! selected destination is handed to the existing campaign entry path.
use super::{
    frame_clock::FrameClock,
    graphics::*,
    host::settings::{Preferences, Settings},
    host::{menu_buttons, password_text, saves, FrameView, MenuPointer, ScreenTexture},
    HostAudio,
};
use openburseg::{
    assets::{AssetError, GameAssets, Result},
    audio::{
        dispatch::{Command, SoundMode},
        Bank,
    },
    mission::House,
    pause::{Outcome, PauseOpening},
    presentation::{
        self,
        palette::{FadeDirection, ModalWindow, Palette, RasterFade},
        Raster,
    },
    startup::{self, BootLogo, Choice, Destination, Title, TitleOpening},
    tutorial::{Player, SoundEvent, Wait},
    world::scheduler::MissionSimulation,
};
use std::time::Duration;

/// The possible options result values used by mod.
enum OptionsResult {
    /// The return to title alternative for options result.
    ReturnToTitle(TitleOpening),
    /// The campaign alternative for options result.
    Campaign(Destination),
}

/// Apply the display operation to the mod.
///
/// - `texture` The texture used by this operation.
/// - `raster` The destination or source pixel buffer.
/// - `settings` Preferences used to observe the window mode.
async fn display(texture: &ScreenTexture, raster: Raster, settings: &mut Settings) {
    settings.refresh_window_mode();
    let view = FrameView::sample();
    view.present(texture, &raster);
    view.finish_frame(false).await;
}

/// Obtain the frame for the mod.
///
/// - `clock` The clock to update.
/// - `audio` The audio to update.
/// - `edges` The edges to update.
/// - `screen` Active settings screen, if any.
///
/// Returns the held controller buttons and the current view.
fn frame(
    clock: &mut FrameClock,
    audio: &mut HostAudio,
    edges: &mut u8,
    screen: Option<openburseg::pause::Screen>,
) -> (u8, FrameView) {
    let elapsed = get_frame_time().max(0.0);
    audio.advance(Duration::from_secs_f32(elapsed));
    clock.add_frame(elapsed);
    let view = FrameView::sample();
    *edges |= menu_buttons(true, view.mouse_inside, screen);
    (menu_buttons(false, view.mouse_inside, screen), view)
}

/// Switch the audio bank and reapply the output profile.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `audio` The audio to update.
/// - `bank` The resource or memory bank to use.
/// - `mode` Requested sound profile.
///
/// Returns success after the operation completes, or the error that interrupted it.
async fn switch(
    assets: &GameAssets,
    audio: &mut HostAudio,
    bank: Bank,
    mode: SoundMode,
) -> Result<()> {
    audio.stop_before_bank_switch()?;
    let bank = match bank {
        Bank::Title => &assets.audio.title,
        Bank::Game => &assets.audio.game,
    };
    *audio = HostAudio::load(bank, &assets.audio.tuning).await?;
    audio.accept(Command::SetMode(mode));
    Ok(())
}

/// Obtain the boot for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
/// - `settings` Preferences used to observe the window mode.
///
/// Returns the resulting `TitleOpening`, or an error if the operation cannot complete.
async fn boot(
    assets: &GameAssets,
    texture: &ScreenTexture,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    settings: &mut Settings,
) -> Result<TitleOpening> {
    audio.reset();
    let mut logo = BootLogo::new(&assets.screens);
    let mut clock = FrameClock::default();
    let mut edges = 0;
    loop {
        frame(&mut clock, audio, &mut edges, None);
        while clock.take_tick() {
            if logo.observe_before_title(&assets.screens, simulation) {
                let outgoing = presentation::startup::logo(&assets.screens, &logo)?;
                return Ok(TitleOpening::new(outgoing, logo.palette, true));
            }
        }
        display(
            texture,
            presentation::startup::logo(&assets.screens, &logo)?,
            settings,
        )
        .await;
    }
}

/// Obtain the title for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
/// - `opening` The opening used by this operation.
/// - `cold` Whether cold applies to this operation.
/// - `previous_buttons` The previous buttons for this update.
/// - `settings` Preferences used to observe the window mode.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
async fn title(
    assets: &mut GameAssets,
    texture: &ScreenTexture,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    mut opening: TitleOpening,
    cold: bool,
    previous_buttons: u8,
    settings: &mut Settings,
) -> Result<(Choice, [u16; 64], Raster)> {
    let mut clock = FrameClock::default();
    let mut edges = 0;
    'opening: loop {
        frame(&mut clock, audio, &mut edges, None);
        while clock.take_tick() {
            if opening.observe(simulation) {
                break 'opening;
            }
        }
        display(texture, opening.raster(), settings).await;
    }
    switch(
        assets,
        audio,
        Bank::Title,
        simulation.sound_preferences().mode,
    )
    .await?;
    let mut title = Title::new(
        &assets.screens,
        cold,
        simulation.sound_preferences(),
        previous_buttons,
    );
    title.can_continue = !saves::entries().is_empty();
    clock.clear();
    edges = 0;
    for sound in title.take_sounds() {
        // coverage-exclude-start: Title::new creates an empty sound list. The title has not stepped before this drain.
        audio.accept(sound);
    }
    // coverage-exclude-end
    let mut pointer = MenuPointer::default();
    loop {
        let (held, view) = frame(&mut clock, audio, &mut edges, None);
        pointer.observe(view);
        loop {
            let input = if title.waits_for_display() {
                if !clock.take_tick() {
                    break;
                }
                simulation.observe_startup_display();
                if let Some(point) = pointer.take() {
                    title.point_at(&assets.screens, point);
                }
                held | std::mem::take(&mut edges)
            } else {
                // Immediate palette/text writes do not spend a VBlank or
                // consume the button edges queued for the next display wait.
                0
            };
            let choice = title.step(&assets.screens, input);
            for sound in title.take_sounds() {
                audio.accept(sound);
            }
            if let Some(choice) = choice {
                let outgoing = presentation::startup::title(&assets.screens, &title)?;
                if choice != Choice::Exit {
                    switch(
                        assets,
                        audio,
                        Bank::Game,
                        simulation.sound_preferences().mode,
                    )
                    .await?;
                }
                return Ok((choice, title.palette, outgoing));
            }
        }
        settings.refresh_window_mode();
        view.present(
            texture,
            &presentation::startup::title(&assets.screens, &title)?,
        );
        view.finish_frame(false).await;
    }
}

/// Obtain the tutorial for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
/// - `palette` The color palette used for selection or rendering.
/// - `settings` Preferences used to observe the window mode.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
async fn tutorial(
    assets: &GameAssets,
    texture: &ScreenTexture,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    palette: [u16; 64],
    settings: &mut Settings,
) -> Result<(Wait, u8, TitleOpening)> {
    // The tutorial entry reinitializes the game bank already selected by
    // the title exit, before its first fade and any script sound.
    audio.reset();
    let mut player =
        Player::with_preferences(&assets.tutorial, simulation.sound_preferences(), palette)?;
    let mut clock = FrameClock::default();
    let mut edges = 0;
    loop {
        let (held, _) = frame(&mut clock, audio, &mut edges, None);
        while clock.take_tick() {
            let previous_tick = player.ticks();
            let wait = player.step(Some(held | std::mem::take(&mut edges)))?;
            if player.ticks() != previous_tick {
                simulation.observe_startup_display();
            }
            // Script effect commands use raw source IDs, not game event IDs.
            for sound in player.take_sounds() {
                match sound {
                    SoundEvent::Music(id) | SoundEvent::Effect(id) => {
                        audio.accept(Command::Start(id))
                    }
                }
            }
            if matches!(wait, Wait::Complete | Wait::Aborted) {
                let held = player.last_polled_buttons();
                return Ok((
                    wait,
                    held,
                    TitleOpening::after_tutorial(&assets.tutorial, player)?,
                ));
            }
        }
        display(
            texture,
            presentation::startup::tutorial(&assets.tutorial, &player)?,
            settings,
        )
        .await;
    }
}

/// Obtain the options for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
/// - `previous_buttons` The previous buttons for this update.
/// - `outgoing` The outgoing used by this operation.
/// - `palette` The color palette used for selection or rendering.
/// - `settings` User preferences shared with the in-mission menu.
///
/// Returns the resulting `OptionsResult`, or an error if the operation cannot complete.
async fn options(
    assets: &GameAssets,
    texture: &ScreenTexture,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    previous_buttons: &mut u8,
    outgoing: Raster,
    palette: Palette,
    settings: &mut Settings,
) -> Result<OptionsResult> {
    let mut clock = FrameClock::default();
    let mut edges = 0;
    let mut fade = RasterFade::with_delay(outgoing, palette, FadeDirection::Black, 1);
    let mut assets_left = ModalWindow::Settings.loading_observations(assets);
    loop {
        frame(&mut clock, audio, &mut edges, None);
        let mut ready = false;
        while clock.take_tick() {
            if fade.observe_settings_entry(simulation, false) {
                if assets_left == 0 {
                    ready = true;
                    break;
                }
                assets_left -= 1;
            }
        }
        for sound in simulation.take_sound_commands() {
            audio.accept(sound);
        }
        display(
            texture,
            fade.raster()
                .expect("startup fade retains its authored picture"),
            settings,
        )
        .await;
        if ready {
            break;
        }
    }
    clock.clear();
    edges = 0;
    let mut opening = PauseOpening::new(assets, 0, true);
    let mut menu = loop {
        frame(&mut clock, audio, &mut edges, None);
        let mut ready = false;
        while clock.take_tick() {
            if opening.observe(simulation) {
                ready = true;
                break;
            }
        }
        for sound in simulation.take_sound_commands() {
            // coverage-exclude-start: The fade already drained audio commands and pending sounds. The opening only advances display interrupts before its finish call.
            audio.accept(sound);
        }
        let raster = presentation::pause::pause(assets, opening.menu(), simulation)?; // coverage-exclude-end
        if ready {
            let menu = opening
                .finish(assets, simulation)
                .ok_or_else(|| AssetError::invalid("startup Settings reveal"))?;
            for sound in simulation.take_sound_commands() {
                audio.accept(sound);
            }
            display(texture, raster, settings).await;
            break menu;
        }
        display(texture, raster, settings).await;
    };
    menu.saves = saves::entries();
    settings.apply_controls(&mut menu);
    menu.graphics = settings.graphics(menu.graphics);
    clock.clear();
    edges = 0;
    let mut pointer = MenuPointer::default();
    loop {
        let password = menu.screen == openburseg::pause::Screen::Password;
        let (held, view) = frame(&mut clock, audio, &mut edges, Some(menu.screen));
        if password {
            password_text(assets, simulation, &mut menu);
        }
        pointer.observe(view);
        while clock.take_tick() {
            menu.fullscreen = settings.window_mode();
            let before = Preferences::capture(&menu, simulation);
            let outcome = menu.step_with_pointer(
                assets,
                simulation,
                held | std::mem::take(&mut edges),
                pointer.take(),
            )?;
            settings.record(before, Preferences::capture(&menu, simulation));
            settings.request_window_mode(menu.fullscreen);
            for sound in simulation.take_sound_commands() {
                audio.accept(sound);
            }
            match outcome {
                Outcome::Active => {}
                Outcome::Resume => {
                    *previous_buttons = menu.last_polled_buttons();
                    let outgoing = presentation::pause::pause(assets, &menu, simulation)?;
                    return Ok(OptionsResult::ReturnToTitle(TitleOpening::new(
                        outgoing,
                        menu.colors,
                        false,
                    )));
                }
                Outcome::Load(id) => {
                    if saves::load(assets, id).is_some() {
                        return Ok(OptionsResult::Campaign(Destination::Load(id)));
                    }
                    menu.message = Some("LOAD FAILED");
                }
                Outcome::Reload { house, stage } => {
                    return Ok(OptionsResult::Campaign(Destination::Mission(house, stage)))
                }
                _ => return Err(AssetError::invalid("invalid startup settings outcome")), // coverage-exclude: Startup hides the in-mission confirmation options and disables the finale password outcome.
            }
        }
        display(
            texture,
            presentation::pause::pause(assets, &menu, simulation)?,
            settings,
        )
        .await;
    }
}

/// Obtain the run for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `simulation` The simulation to update.
/// - `audio` The audio to update.
/// - `texture` The texture used by this operation.
/// - `settings` User preferences shared with the in-mission menu.
///
/// Returns the resulting `Destination`, or an error if the operation cannot complete.
pub(super) async fn run(
    assets: &mut GameAssets,
    simulation: &mut MissionSimulation,
    audio: &mut HostAudio,
    texture: &ScreenTexture,
    settings: &mut Settings,
) -> Result<Destination> {
    let mut cold = true;
    let mut previous_buttons = 0;
    let mut opening = boot(assets, texture, audio, simulation, settings).await?;
    loop {
        let (choice, palette, outgoing) = title(
            assets,
            texture,
            audio,
            simulation,
            opening,
            cold,
            previous_buttons,
            settings,
        )
        .await?;
        cold = false;
        match choice {
            Choice::Exit => return Ok(Destination::Exit),
            Choice::Multiplayer => {
                #[cfg(not(test))]
                super::multiplayer::menu(assets, audio, simulation, texture, settings).await;
                opening = TitleOpening::new(outgoing, palette, false);
            }
            Choice::Continue => {
                if let Some(entry) = saves::entries()
                    .into_iter()
                    .find(|entry| saves::load(assets, entry.millis).is_some())
                {
                    return Ok(Destination::Load(entry.millis));
                }
                opening = TitleOpening::new(outgoing, palette, false);
            }
            Choice::Start => return Ok(Destination::ChooseHouse { outgoing, palette }),
            Choice::Options => {
                opening = match options(
                    assets,
                    texture,
                    audio,
                    simulation,
                    &mut previous_buttons,
                    outgoing,
                    palette,
                    settings,
                )
                .await?
                {
                    OptionsResult::ReturnToTitle(opening) => opening,
                    OptionsResult::Campaign(destination) => return Ok(destination),
                };
            }
            Choice::Tutorial | Choice::Timeout => {
                let (wait, last_polled_buttons, return_opening) =
                    tutorial(assets, texture, audio, simulation, palette, settings).await?;
                previous_buttons = last_polled_buttons;
                if choice == Choice::Timeout && wait == Wait::Complete {
                    // An unattended complete demonstration takes the
                    // original cold reset path; an explicit tutorial or
                    // aborted demonstration returns to the warm title.
                    *simulation = startup::new_session(assets, House::Atreides, 1)?;
                    settings.apply_mission(simulation);
                    // Reinitialization drops queued audio from the old
                    // session before the silent boot logo starts.
                    switch(
                        assets,
                        audio,
                        Bank::Game,
                        simulation.sound_preferences().mode,
                    )
                    .await?;
                    previous_buttons = 0;
                    cold = true;
                    opening = boot(assets, texture, audio, simulation, settings).await?;
                } else {
                    opening = return_opening;
                }
            }
        }
    }
}

/// Obtain the restart for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `simulation` The simulation to update.
/// - `audio` The audio to update.
/// - `texture` The texture used by this operation.
/// - `settings` User preferences shared with the in-mission menu.
///
/// Returns the resulting `Destination`, or an error if the operation cannot complete.
pub(super) async fn restart(
    assets: &mut GameAssets,
    simulation: &mut MissionSimulation,
    audio: &mut HostAudio,
    texture: &ScreenTexture,
    settings: &mut Settings,
) -> Result<Destination> {
    *simulation = startup::new_session(assets, House::Atreides, 1)?;
    settings.apply_mission(simulation);
    switch(
        assets,
        audio,
        Bank::Game,
        simulation.sound_preferences().mode,
    )
    .await?;
    run(assets, simulation, audio, texture, settings).await
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{graphics, tests::stock_graphics_with_silent_audio};
    use crate::{HEIGHT, WIDTH};
    use std::{pin::pin, task::Poll};

    mod auto_demo;
    mod campaign_password;
    mod tutorial_return;

    fn title_menu_pictures(
        assets: &GameAssets,
        simulation: &MissionSimulation,
        cold: bool,
    ) -> [Raster; 4] {
        let mut menu = Title::new(&assets.screens, cold, simulation.sound_preferences(), 0);
        for _ in 0..4000 {
            if menu.phase == startup::Phase::Menu {
                return std::array::from_fn(|_| {
                    let picture = presentation::startup::title(&assets.screens, &menu).unwrap();
                    assert_eq!(menu.step(&assets.screens, 0), None);
                    picture
                });
            }
            assert_eq!(menu.step(&assets.screens, 0), None);
        }
        panic!("title menu never appeared"); // coverage-exclude: This diagnostic runs only when the test fails.
    }

    #[test]
    fn startup_settings_confirms_the_hovered_sound_option() {
        let assets = openburseg::authored_host_assets();
        let mut audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
        let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
        let before = simulation.sound_preferences();
        let texture = Texture2D::default();
        let outgoing = Raster {
            width: WIDTH as u16,
            height: HEIGHT as u16,
            picture: None,
            fade: 0,
            rgba: [0, 0, 0, 255].repeat(WIDTH * HEIGHT),
        };
        let mut held = 0;
        let mut settings = Settings::default();
        {
            let mut task = pin!(options(
                &assets,
                &texture,
                &mut audio,
                &mut simulation,
                &mut held,
                outgoing,
                [0; 64],
                &mut settings,
            ));
            let frame = graphics::Frame {
                elapsed: 0.080,
                window: (320.0, 224.0),
                ..Default::default()
            };
            for _ in 0..80 {
                assert!(graphics::step(task.as_mut(), frame).0.is_pending());
            }
            let sound = graphics::Frame {
                mouse: (85.0, 104.0),
                ..frame
            };
            assert!(graphics::step(task.as_mut(), sound).0.is_pending());
            assert!(graphics::step(
                task.as_mut(),
                graphics::Frame {
                    keys: &[KeyCode::Enter],
                    ..sound
                }
            )
            .0
            .is_pending());
            let effects = graphics::Frame {
                mouse: (115.0, 72.0),
                ..frame
            };
            assert!(graphics::step(task.as_mut(), effects).0.is_pending());
            let confirm = graphics::Frame {
                keys: &[KeyCode::Enter],
                ..effects
            };
            assert!(graphics::step(task.as_mut(), confirm).0.is_pending());
            let exit = graphics::Frame {
                keys: &[KeyCode::P],
                ..effects
            };
            assert!(graphics::step(task.as_mut(), exit).0.is_pending());
            assert!(graphics::step(task.as_mut(), effects).0.is_pending());
            assert!((0..40).any(|_| matches!(
                graphics::step(task.as_mut(), exit).0,
                Poll::Ready(Ok(OptionsResult::ReturnToTitle(_)))
            )));
        }
        let after = simulation.sound_preferences();
        assert_eq!(after.music, before.music);
        assert_eq!(after.effects, !before.effects);
    }

    #[test]
    #[ignore = "requires locally extracted title and settings graphics and a native audio device"]
    fn title_settings_restores_the_title_with_the_held_start_button() {
        let (assets, mut audio) = stock_graphics_with_silent_audio();
        let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
        assert!(simulation.begin_pause(&assets));
        let texture = Texture2D::default();
        let outgoing = Raster {
            width: WIDTH as u16,
            height: HEIGHT as u16,
            picture: None,
            fade: 0,
            rgba: [0, 0, 0, 255].repeat(WIDTH * HEIGHT),
        };
        let mut held = 0;
        let mut preferences = Settings::default();
        let result = {
            let mut task = pin!(options(
                &assets,
                &texture,
                &mut audio,
                &mut simulation,
                &mut held,
                outgoing,
                [0; 64],
                &mut preferences,
            ));
            let frame = graphics::Frame {
                elapsed: 0.080,
                ..Default::default()
            };
            for _ in 0..80 {
                assert!(graphics::step(task.as_mut(), frame).0.is_pending());
            }
            // Startup focuses Load. Password and Graphics precede Sound.
            let down = graphics::Frame {
                keys: &[KeyCode::Down],
                ..frame
            };
            for _ in 0..3 {
                assert!(graphics::step(task.as_mut(), down).0.is_pending());
                for _ in 0..4 {
                    assert!(graphics::step(task.as_mut(), frame).0.is_pending());
                }
            }
            let settings = graphics::Frame {
                keys: &[KeyCode::Enter],
                ..frame
            };
            assert!(graphics::step(task.as_mut(), settings).0.is_pending());
            let exit = graphics::Frame {
                keys: &[KeyCode::P],
                ..frame
            };
            for input in [frame, settings, frame, exit, frame] {
                assert!(graphics::step(task.as_mut(), input).0.is_pending());
            }
            (0..40)
                .find_map(|_| match graphics::step(task.as_mut(), exit).0 {
                    Poll::Ready(result) => Some(result.unwrap()),
                    Poll::Pending => None,
                })
                .unwrap()
        };
        assert!(matches!(result, OptionsResult::ReturnToTitle(_)));
        assert_eq!(held, 128);
        assert!(!simulation.sound_preferences().music);
        assert_eq!(simulation.tick(), 0);
    }

    #[test]
    #[ignore = "requires locally extracted tutorial graphics and a native audio device"]
    fn tutorial_can_be_interrupted_without_advancing_the_mission_clock() {
        let (assets, mut audio) = stock_graphics_with_silent_audio();
        let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
        let texture = Texture2D::default();
        let (wait, held, opening) = {
            let mut settings = Settings::default();
            let mut task = pin!(tutorial(
                &assets,
                &texture,
                &mut audio,
                &mut simulation,
                [0; 64],
                &mut settings,
            ));
            let frame = graphics::Frame {
                elapsed: 0.080,
                ..Default::default()
            };
            let mut saw_frame = false;
            for _ in 0..25 {
                let (result, draw) = graphics::step(task.as_mut(), frame);
                assert!(result.is_pending());
                saw_frame |= draw.is_some();
            }
            assert!(saw_frame);
            let abort = graphics::Frame {
                keys: &[KeyCode::P],
                ..frame
            };
            (0..100)
                .find_map(|tick| {
                    let input = if tick % 2 == 0 { frame } else { abort };
                    match graphics::step(task.as_mut(), input).0 {
                        Poll::Ready(result) => Some(result.unwrap()),
                        Poll::Pending => None,
                    }
                })
                .unwrap()
        };
        assert_eq!(wait, Wait::Aborted);
        assert_eq!(held, 128);
        assert_eq!(usize::from(opening.raster().width), WIDTH);
        assert_eq!(simulation.tick(), 0);
    }

    #[test]
    #[ignore = "requires locally extracted title graphics and a native audio device"]
    fn warm_title_accepts_the_tutorial_selection_in_a_small_window() {
        let (mut assets, mut audio) = stock_graphics_with_silent_audio();
        let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
        let texture = Texture2D::default();
        let opening = TitleOpening::new(
            Raster {
                width: WIDTH as u16,
                height: HEIGHT as u16,
                picture: None,
                fade: 0,
                rgba: [0, 0, 0, 255].repeat(WIDTH * HEIGHT),
            },
            [0; 64],
            false,
        );
        let expected = title_menu_pictures(&assets, &simulation, false);
        assert!(!expected[0].picture.as_ref().unwrap().planes.is_empty());
        let frame = graphics::Frame {
            window: (160.0, 112.0),
            ..Default::default()
        };
        let choice = {
            let mut settings = Settings::default();
            let mut task = pin!(title(
                &mut assets,
                &texture,
                &mut audio,
                &mut simulation,
                opening,
                false,
                0,
                &mut settings,
            ));
            let mut saw_menu = false;
            for _ in 0..1600 {
                let (outcome, draw) = graphics::step(task.as_mut(), frame);
                assert!(outcome.is_pending());
                let picture = draw.unwrap();
                assert_eq!(picture.size, (160.0, 112.0));
                assert_eq!(picture.position, (0.0, 0.0));
                if expected
                    .iter()
                    .any(|menu| picture.publication.as_ref() == Some(menu))
                {
                    saw_menu = true;
                    break;
                }
            }
            assert!(saw_menu);
            for keys in [&[KeyCode::Down][..], &[], &[KeyCode::Down], &[]] {
                for _ in 0..5 {
                    let input = graphics::Frame { keys, ..frame };
                    assert!(graphics::step(task.as_mut(), input).0.is_pending());
                }
            }
            (0..180)
                .find_map(|tick| {
                    let input = if tick % 4 == 0 {
                        graphics::Frame {
                            keys: &[KeyCode::Enter],
                            ..frame
                        }
                    } else {
                        frame
                    };
                    match graphics::step(task.as_mut(), input).0 {
                        Poll::Ready(result) => Some(result.unwrap().0),
                        Poll::Pending => None,
                    }
                })
                .unwrap()
        };
        assert_eq!(choice, Choice::Tutorial);
        assert_eq!(simulation.tick(), 0);
    }

    #[test]
    #[ignore = "requires locally extracted title and settings graphics and a native audio device"]
    fn native_startup_returns_to_the_title_after_changing_a_sound_setting() {
        let (mut assets, mut audio) = stock_graphics_with_silent_audio();
        let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
        assert!(simulation.sound_preferences().music);
        let texture = Texture2D::default();
        let cold_menu = title_menu_pictures(&assets, &simulation, true);
        let warm_menu = title_menu_pictures(&assets, &simulation, false);
        let idle = graphics::Frame::default();
        let fast = graphics::Frame {
            elapsed: 0.080,
            ..idle
        };
        let mut settings = Settings::default();
        let destination = {
            let mut task = pin!(run(
                &mut assets,
                &mut simulation,
                &mut audio,
                &texture,
                &mut settings
            ));
            assert!((0..800).any(|_| {
                let (state, draw) = graphics::step(task.as_mut(), fast);
                assert!(state.is_pending());
                draw.is_some_and(|draw| {
                    cold_menu
                        .iter()
                        .any(|menu| draw.publication.as_ref() == Some(menu))
                })
            }));
            for keys in [&[KeyCode::Down][..], &[][..], &[KeyCode::Enter][..]] {
                for _ in 0..5 {
                    let input = graphics::Frame { keys, ..idle };
                    assert!(graphics::step(task.as_mut(), input).0.is_pending());
                }
            }
            for _ in 0..100 {
                assert!(graphics::step(task.as_mut(), fast).0.is_pending());
            }
            // Advance from Load to Sound, letting each cursor move finish.
            for _ in 0..3 {
                let down = graphics::Frame {
                    keys: &[KeyCode::Down],
                    ..fast
                };
                assert!(graphics::step(task.as_mut(), down).0.is_pending());
                for _ in 0..4 {
                    assert!(graphics::step(task.as_mut(), fast).0.is_pending());
                }
            }
            for keys in [
                &[KeyCode::Enter][..],
                &[],
                &[KeyCode::Enter],
                &[],
                &[KeyCode::P],
                &[],
                &[KeyCode::P],
            ] {
                let input = graphics::Frame { keys, ..fast };
                assert!(graphics::step(task.as_mut(), input).0.is_pending());
            }
            let mut returned = false;
            for _ in 0..1400 {
                let (state, draw) = graphics::step(task.as_mut(), idle);
                assert!(state.is_pending());
                if draw.is_some_and(|draw| {
                    warm_menu
                        .iter()
                        .any(|menu| draw.publication.as_ref() == Some(menu))
                }) {
                    returned = true;
                    break;
                }
            }
            assert!(returned, "settings did not return to the warm title");
            (0..120)
                .find_map(|index| {
                    let input = if index % 4 == 0 {
                        graphics::Frame {
                            keys: &[KeyCode::Enter],
                            ..fast
                        }
                    } else {
                        fast
                    };
                    match graphics::step(task.as_mut(), input).0 {
                        Poll::Ready(result) => Some(result.unwrap()),
                        Poll::Pending => None,
                    }
                })
                .unwrap()
        };
        assert!(matches!(destination, Destination::ChooseHouse { .. }));
        assert!(!simulation.sound_preferences().music);
        assert_eq!(simulation.tick(), 0);
    }
}
