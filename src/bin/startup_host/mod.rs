//! Startup screens own display ticks, not a mission scheduler. The
//! selected destination is handed to the existing campaign entry path.
use super::{frame_clock::FrameClock, host::modal_buttons, HostAudio, HEIGHT, WIDTH};
use openburseg::{
    assets::{AssetError, GameAssets, Result},
    audio::{dispatch::Command, Bank},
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
use macroquad::prelude::*;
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
async fn display(texture: &Texture2D, raster: Raster) {
    texture.update_from_bytes(raster.width.into(), raster.height.into(), &raster.rgba);
    let scale = (screen_width() / WIDTH as f32).min(screen_height() / HEIGHT as f32);
    let scale = if scale >= 1.0 {
        scale.floor()
    } else {
        scale.max(0.01)
    };
    clear_background(BLACK);
    draw_texture_ex(
        texture,
        (screen_width() - WIDTH as f32 * scale) * 0.5,
        (screen_height() - HEIGHT as f32 * scale) * 0.5,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(WIDTH as f32 * scale, HEIGHT as f32 * scale)),
            ..Default::default()
        },
    );
    next_frame().await;
}

/// Obtain the frame for the mod.
///
/// - `clock` The clock to update.
/// - `audio` The audio to update.
/// - `edges` The edges to update.
///
/// Returns the frame.
fn frame(clock: &mut FrameClock, audio: &mut HostAudio, edges: &mut u8) -> u8 {
    let elapsed = get_frame_time().max(0.0);
    audio.advance(Duration::from_secs_f32(elapsed));
    clock.add_frame(elapsed);
    *edges |= modal_buttons(true);
    modal_buttons(false)
}

/// Obtain the switch for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `audio` The audio to update.
/// - `bank` The resource or memory bank to use.
///
/// Returns success after the operation completes, or the error that interrupted it.
async fn switch(assets: &GameAssets, audio: &mut HostAudio, bank: Bank) -> Result<()> {
    audio.stop_before_bank_switch()?;
    let bank = match bank {
        Bank::Title => &assets.audio.title,
        Bank::Game => &assets.audio.game,
    };
    *audio = HostAudio::load(bank, &assets.audio.tuning).await?;
    Ok(())
}

/// Obtain the boot for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
///
/// Returns the resulting `TitleOpening`, or an error if the operation cannot complete.
async fn boot(
    assets: &GameAssets,
    texture: &Texture2D,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
) -> Result<TitleOpening> {
    audio.reset();
    let mut logo = BootLogo::new(&assets.screens);
    let mut clock = FrameClock::default();
    let mut edges = 0;
    loop {
        frame(&mut clock, audio, &mut edges);
        while clock.take_tick() {
            if logo.observe_before_title(&assets.screens, simulation) {
                let outgoing = presentation::startup::logo(&assets.screens, &logo)?;
                return Ok(TitleOpening::new(outgoing, logo.palette, true));
            }
        }
        display(
            texture,
            presentation::startup::logo(&assets.screens, &logo)?,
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
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
async fn title(
    assets: &GameAssets,
    texture: &Texture2D,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    mut opening: TitleOpening,
    cold: bool,
    previous_buttons: u8,
) -> Result<(Choice, [u16; 64], Raster)> {
    let mut clock = FrameClock::default();
    let mut edges = 0;
    'opening: loop {
        frame(&mut clock, audio, &mut edges);
        while clock.take_tick() {
            if opening.observe(simulation) {
                break 'opening;
            }
        }
        display(texture, opening.raster()).await;
    }
    switch(assets, audio, Bank::Title).await?;
    let mut title = Title::new(
        &assets.screens, cold, simulation.sound_preferences(), previous_buttons,
    );
    clock.clear();
    edges = 0;
    for sound in title.take_sounds() {
        audio.accept(sound);
    }
    loop {
        let held = frame(&mut clock, audio, &mut edges);
        loop {
            let input = if title.waits_for_display() {
                if !clock.take_tick() {
                    break;
                }
                simulation.observe_startup_display();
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
                switch(assets, audio, Bank::Game).await?;
                return Ok((choice, title.palette, outgoing));
            }
        }
        display(
            texture,
            presentation::startup::title(&assets.screens, &title)?,
        )
        .await;
    }
}

/// Obtain the tutorial for the mod.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `texture` The texture used by this operation.
/// - `audio` The audio to update.
/// - `simulation` The simulation to update.
/// - `palette` The color palette used for selection or rendering.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
async fn tutorial(
    assets: &GameAssets,
    texture: &Texture2D,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    palette: [u16; 64],
) -> Result<(Wait, u8, TitleOpening)> {
    // The tutorial entry reinitializes the game bank already selected by
    // the title exit, before its first fade and any script sound.
    audio.reset();
    let mut player = Player::with_preferences(&assets.tutorial, simulation.sound_preferences(), palette)?;
    let mut clock = FrameClock::default();
    let mut edges = 0;
    loop {
        let held = frame(&mut clock, audio, &mut edges);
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
                return Ok((wait, held, TitleOpening::after_tutorial(&assets.tutorial, player)?));
            }
        }
        display(
            texture,
            presentation::startup::tutorial(&assets.tutorial, &player)?,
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
///
/// Returns the resulting `OptionsResult`, or an error if the operation cannot complete.
async fn options(
    assets: &GameAssets,
    texture: &Texture2D,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    previous_buttons: &mut u8,
    outgoing: Raster,
    palette: Palette,
) -> Result<OptionsResult> {
    let mut clock = FrameClock::default();
    let mut edges = 0;
    let mut fade = RasterFade::with_delay(outgoing, palette, FadeDirection::Black, 1);
    let mut assets_left = ModalWindow::Settings.loading_observations(assets);
    loop {
        frame(&mut clock, audio, &mut edges);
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
        display(texture, fade.raster()).await;
        if ready {
            break;
        }
    }
    clock.clear();
    edges = 0;
    let mut opening = PauseOpening::new(assets, 0, true);
    let mut menu = loop {
        frame(&mut clock, audio, &mut edges);
        let mut ready = false;
        while clock.take_tick() {
            if opening.observe(simulation) {
                ready = true;
                break;
            }
        }
        for sound in simulation.take_sound_commands() {
            audio.accept(sound);
        }
        let raster = presentation::pause::pause(assets, opening.menu(), simulation)?;
        if ready {
            let menu = opening.finish(assets, simulation)
                .ok_or_else(|| AssetError::invalid("startup Settings reveal"))?;
            for sound in simulation.take_sound_commands() {
                audio.accept(sound);
            }
            display(texture, raster).await;
            break menu;
        }
        display(texture, raster).await;
    };
    clock.clear();
    edges = 0;
    loop {
        let held = frame(&mut clock, audio, &mut edges);
        while clock.take_tick() {
            let outcome = menu.step(assets, simulation, held | std::mem::take(&mut edges))?;
            for sound in simulation.take_sound_commands() {
                audio.accept(sound);
            }
            match outcome {
                Outcome::Active => {}
                Outcome::Resume => {
                    *previous_buttons = menu.last_polled_buttons();
                    let outgoing = presentation::pause::pause(assets, &menu, simulation)?;
                    return Ok(OptionsResult::ReturnToTitle(TitleOpening::new(outgoing, menu.colors, false)));
                }
                Outcome::Reload { house, stage } => {
                    return Ok(OptionsResult::Campaign(Destination::Mission(house, stage)))
                }
                _ => return Err(AssetError::invalid("invalid startup settings outcome")),
            }
        }
        display(
            texture,
            presentation::pause::pause(assets, &menu, simulation)?,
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
///
/// Returns the resulting `Destination`, or an error if the operation cannot complete.
pub(super) async fn run(
    assets: &GameAssets,
    simulation: &mut MissionSimulation,
    audio: &mut HostAudio,
    texture: &Texture2D,
) -> Result<Destination> {
    let mut cold = true;
    let mut previous_buttons = 0;
    let mut opening = boot(assets, texture, audio, simulation).await?;
    loop {
        let (choice, palette, outgoing) = title(
            assets, texture, audio, simulation, opening, cold, previous_buttons,
        ).await?;
        cold = false;
        match choice {
            Choice::Start => return Ok(Destination::ChooseHouse { outgoing, palette }),
            Choice::Options => {
                opening = match options(
                    assets, texture, audio, simulation, &mut previous_buttons, outgoing, palette,
                ).await?
                {
                    OptionsResult::ReturnToTitle(opening) => opening,
                    OptionsResult::Campaign(destination) => return Ok(destination),
                };
            }
            Choice::Tutorial | Choice::Timeout => {
                let (wait, last_polled_buttons, return_opening) = tutorial(
                    assets,
                    texture,
                    audio,
                    simulation,
                    palette,
                )
                .await?;
                previous_buttons = last_polled_buttons;
                if choice == Choice::Timeout && wait == Wait::Complete {
                    // An unattended complete demonstration takes the
                    // original cold reset path; an explicit tutorial or
                    // aborted demonstration returns to the warm title.
                    *simulation = startup::new_session(assets, House::Atreides, 1)?;
                    // Reinitialization drops queued audio from the old
                    // session before the silent boot logo starts.
                    switch(assets, audio, Bank::Game).await?;
                    previous_buttons = 0;
                    cold = true;
                    opening = boot(assets, texture, audio, simulation).await?;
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
///
/// Returns the resulting `Destination`, or an error if the operation cannot complete.
pub(super) async fn restart(
    assets: &GameAssets,
    simulation: &mut MissionSimulation,
    audio: &mut HostAudio,
    texture: &Texture2D,
) -> Result<Destination> {
    *simulation = startup::new_session(assets, House::Atreides, 1)?;
    switch(assets, audio, Bank::Game).await?;
    run(assets, simulation, audio, texture).await
}
