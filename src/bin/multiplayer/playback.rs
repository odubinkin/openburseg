//! Replay presentation reads the recorded seat while the caller services any live room.
use super::*;

/// Open the browser file picker.
#[cfg(target_arch = "wasm32")]
pub(super) fn pick() {
    #[link(wasm_import_module = "env")]
    #[allow(unsafe_code, reason = "Browser file picker")]
    unsafe extern "C" {
        safe fn obs_pick_replay();
    }
    obs_pick_replay();
}

/// Receive a replay from the browser picker or library.
/// Returns the selected bytes, cancellation, or an error from the bridge.
#[cfg(target_arch = "wasm32")]
pub(super) async fn select() -> net::Result<Option<Replay>> {
    #[link(wasm_import_module = "env")]
    #[allow(unsafe_code, reason = "Browser env ABI")]
    // SAFETY: picker commands and status use no memory arguments.
    unsafe extern "C" {

        /// Poll the browser for the selected replay length.
        /// Returns a positive length, zero while waiting, or a negative cancellation or error code.
        safe fn obs_replay_size() -> i32;
        /// Copy the selected replay bytes into WASM memory.
        ///
        /// - `n` expected byte count and destination capacity.
        /// - `ptr` pointer to writable replay storage.
        ///
        /// Returns one on success and zero if the selected file could not be copied.
        fn obs_read_replay(ptr: *mut u8, n: usize) -> i32;
    }
    /// Transfer the current selection without yielding to the event loop.
    /// - `bytes` Exact writable capacity.
    /// Returns whether JavaScript copied the entire selection.
    #[allow(unsafe_code, reason = "Synchronous replay copy")]
    fn copy(bytes: &mut [u8]) -> bool {
        // SAFETY: JS checks the exact length before writing and retains no pointer.
        unsafe { obs_read_replay(bytes.as_mut_ptr(), bytes.len()) == 1 }
    }

    let nav = RefCell::new(Navigation::default());
    loop {
        next_frame().await;
        let mut ui = Ui::new();
        ui.navigate(&nav);
        ui.page("Choose a local .obsr recording");
        if ui.button(60., 530., 150., "Back") || ui.back() {
            return Ok(None);
        }
        match obs_replay_size() {
            -1 => return Ok(None),
            0 => continue,
            n if (1..=256 * 1024 * 1024).contains(&n) => {
                return crate::web_transfer::receive(n as usize, 256 << 20, copy)
                    .ok_or(Error::Invalid)
                    .and_then(Replay::from_bytes)
                    .map(Some);
            }
            _ => return Err(Error::Limit),
        }
    }
}

use crate::multiplayer_input::ReplayClock;

/// Play a library selection and return control to the same menu.
/// - `assets` Loaded graphics resources.
/// - `sound` Session audio output.
/// - `result` Selected replay, cancellation or load error.
/// Returns success on close or cancellation, or a playback error.
pub(super) async fn open(
    assets: &GameAssets,
    sound: &mut Sound<'_>,
    result: net::Result<Option<Replay>>,
) -> net::Result<()> {
    let Some(replay) = result? else { return Ok(()) };
    play(&mut &*assets, sound, &replay, |a| Ok(Some(*a))).await
}

/// Controls drawn under the spectator map.
#[derive(Clone, Copy)]
enum Icon {
    /// Return to the calling menu.
    Close,
    /// Resume from the first tick.
    Restart,
    /// Jump back ten seconds.
    Earlier,
    /// Resume playback.
    Play,
    /// Freeze the playback clock.
    Pause,
    /// Skip forward ten seconds.
    Later,
    /// Decrease playback rate.
    Slower,
    /// Increase playback rate.
    Faster,
    /// Zoom out.
    Out,
    /// Zoom in.
    In,
}

/// Draw a playback control.
/// - `ui` Spectator toolbar surface.
/// - `x` Horizontal origin.
/// - `icon` Action glyph.
/// Returns whether the player activated the control.
fn icon(ui: &Ui, x: f32, icon: Icon) -> bool {
    let clicked = ui.button(x, 558., 40., "");
    let c = if Rect::new(x, 558., 40., 32.).contains(ui.mouse) {
        BG
    } else {
        PALE
    };
    let p = |dx: f32, dy: f32| {
        vec2(
            ui.x + (x + 20. + dx) * ui.scale,
            ui.y + (574. + dy) * ui.scale,
        )
    };
    let line = |x: f32, y: f32, xx: f32, yy: f32| {
        let a = p(x, y);
        let b = p(xx, yy);
        draw_line(a.x, a.y, b.x, b.y, 2.4 * ui.scale, c)
    };
    let triangle = |dx: f32, d: f32| {
        draw_triangle(
            p(dx - 4. * d, -7.),
            p(dx + 5. * d, 0.),
            p(dx - 4. * d, 7.),
            c,
        )
    };
    match icon {
        Icon::Close => {
            line(-6., -6., 6., 6.);
            line(6., -6., -6., 6.)
        }
        Icon::Restart => {
            line(-7., -7., -7., 7.);
            triangle(2., -1.)
        }
        Icon::Earlier | Icon::Later => {
            let d = if matches!(icon, Icon::Earlier) {
                -1.
            } else {
                1.
            };
            triangle(-5., d);
            triangle(5., d)
        }
        Icon::Play => triangle(0., 1.),
        Icon::Pause => {
            for dx in [15., 22.] {
                ui.rect(x + dx, 567., 4., 14., c)
            }
        }
        Icon::Slower | Icon::Faster => {
            let d = if matches!(icon, Icon::Slower) {
                -1.
            } else {
                1.
            };
            line(-4. * d, -6., 3. * d, 0.);
            line(3. * d, 0., -4. * d, 6.)
        }
        Icon::Out | Icon::In => {
            let center = p(-2., -2.);
            draw_circle_lines(center.x, center.y, 8. * ui.scale, 2. * ui.scale, c);
            line(3., 3., 9., 9.);
            line(-6., -2., 2., -2.);
            if matches!(icon, Icon::In) {
                line(-2., -6., -2., 2.)
            }
        }
    }
    clicked
}

/// Load a cached result without blocking the native room transport.
/// - `context` Host game or guest assets.
/// - `sound` Local playback preferences and audio output.
/// - `archive` Session cache of the completed match.
/// - `pump` Maintain the room and detect a rematch.
/// Returns after closing the viewer, changing rooms or encountering an error.
pub(super) async fn watch<T>(
    context: &mut T,
    sound: &mut Sound<'_>,
    #[cfg(not(target_arch = "wasm32"))] archive: Option<net::replay::Archive>,
    #[cfg(target_arch = "wasm32")] archive: Option<()>,
    mut pump: impl FnMut(&mut T) -> net::Result<Option<&GameAssets>>,
) -> net::Result<()> {
    let archive = archive.ok_or(Error::Unavailable)?;
    #[cfg(not(target_arch = "wasm32"))]
    let replay = {
        let worker = std::thread::Builder::new()
            .spawn(move || archive.open())
            .map_err(|_| Error::Unavailable)?;
        while !worker.is_finished() {
            next_frame().await;
            if pump(context)?.is_none() {
                return Ok(());
            }
            Ui::new().page("Opening replay...");
        }
        worker.join().map_err(|_| Error::Unavailable)??
    };
    #[cfg(target_arch = "wasm32")]
    let replay = {
        let () = archive;
        browser::obs_archive_open();
        let Some(replay) = select().await? else {
            return Ok(());
        };
        if pump(context)?.is_none() {
            return Ok(());
        }
        replay
    };
    play(context, sound, &replay, pump).await
}

/// Keep the room transport alive while viewing a completed match.
/// - `context` Caller state retained during playback.
/// - `sound` Session audio output.
/// - `replay` Validated recording.
/// - `pump` Frame callback supplying assets while the session remains active.
/// Returns to the caller on close or session change, or reports playback failure.
pub(super) async fn play<T>(
    context: &mut T,
    sound: &mut Sound<'_>,
    replay: &Replay,
    mut pump: impl FnMut(&mut T) -> net::Result<Option<&GameAssets>>,
) -> net::Result<()> {
    let mut player = replay.player()?;
    let step = net::replay::step_ms(player.view().settings.fast);
    let (start, end) = (replay.start(), replay.end());
    let mut tick = start;
    let mut field = Battlefield::new();
    let mut paused = false;
    let mut rate = 1usize;
    let mut zoom = 0.65;
    let mut drag = None;
    let mut scrubbing = false;
    let nav = RefCell::new(Navigation::default());
    let mut timer = ReplayClock::default();
    let mut last = now();
    let mut font = None;
    show_mouse(true);
    loop {
        next_frame().await;
        let Some(assets) = pump(context)? else {
            return Ok(());
        };
        let mut ui = Ui::new();
        ui.font = Some(font.get_or_insert_with(|| settings_font(assets)).clone());
        ui.y = screen_height() - 600. * ui.scale;
        let pointer = Vec2::from(mouse_position());
        ui.mouse.y = (pointer.y - ui.y) / ui.scale;
        let pad = crate::host::menu_pad();
        nav.borrow_mut().navigate(
            pad | if is_key_pressed(KeyCode::Enter) {
                64
            } else {
                0
            },
            if is_key_pressed(KeyCode::Tab) {
                if is_key_down(KeyCode::LeftShift) {
                    -1
                } else {
                    1
                }
            } else {
                0
            },
        );
        ui.nav = Some(&nav);
        let time = now();
        let elapsed = time.saturating_sub(last);
        last = time;
        let down = is_mouse_button_down(MouseButton::Left);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        let bar = Rect::new(274., 558., 308., 32.);
        if pressed {
            scrubbing = bar.contains(ui.mouse);
        }
        if !down && !pressed {
            scrubbing = false;
            drag = None;
        }
        if pressed && ui.mouse.y < 548. {
            drag = Some(pointer)
        }
        let movement = drag.map_or(Vec2::ZERO, |old| pointer - old);
        if drag.is_some() {
            drag = Some(pointer)
        }
        let wheel = mouse_wheel().1;
        if wheel != 0. {
            zoom += f64::from(wheel.signum()) * 0.10
        }
        let mut target = None;
        if scrubbing {
            target = Some(ReplayClock::seek(start, end, (ui.mouse.x - bar.x) / bar.w));
        }
        if !paused && !scrubbing {
            tick = tick
                .saturating_add(timer.advance(elapsed, step, rate))
                .min(end);
            sound.play(assets, &player.advance(tick)?, &mut field);
            paused = tick == end;
        } else {
            sound.music(assets, false)
        }
        let height = screen_height() - 52. * ui.scale;
        field
            .replay(
                assets,
                player.view(),
                tick,
                sound.settings,
                height,
                &mut zoom,
                movement,
            )
            .map_err(|_| Error::Invalid)?;
        draw_rectangle(0., height, screen_width(), 52. * ui.scale, BG);
        ui.rect(0., 548., 960., 1., GOLD);
        if icon(&ui, 12., Icon::Restart) || is_key_pressed(KeyCode::Home) {
            target = Some(start);
            paused = false;
        }
        if icon(&ui, 60., Icon::Earlier) || is_key_pressed(KeyCode::J) {
            target = Some(tick.saturating_sub(10_000 / step))
        }
        if icon(&ui, 108., if paused { Icon::Play } else { Icon::Pause })
            || is_key_pressed(KeyCode::Space)
        {
            if paused && tick == end {
                target = Some(start);
            }
            paused = !paused;
        }
        if icon(&ui, 156., Icon::Later) || is_key_pressed(KeyCode::L) {
            target = Some(tick.saturating_add(10_000 / step))
        }
        let label = |t: u64| ReplayClock::label((t - start).saturating_mul(step) / 1000);
        ui.text(206., 580., 17., &label(tick), GOLD);
        let fraction = (tick - start) as f32 / (end - start).max(1) as f32;
        ui.rect(bar.x, 571., bar.w, 6., PANEL);
        ui.rect(bar.x, 571., bar.w * fraction, 6., GOLD);
        ui.rect(bar.x + bar.w * fraction - 3., 565., 6., 18., PALE);
        ui.text(595., 580., 17., &label(end), PALE);
        if icon(&ui, 662., Icon::Slower) || is_key_pressed(KeyCode::Comma) {
            rate = rate.saturating_sub(1);
        }
        ui.text(
            710.,
            580.,
            17.,
            ["0.5x", "1x", "2x", "4x", "8x"][rate],
            GOLD,
        );
        if icon(&ui, 753., Icon::Faster) || is_key_pressed(KeyCode::Period) {
            rate = (rate + 1).min(4);
        }
        if icon(&ui, 809., Icon::Out) || is_key_pressed(KeyCode::Minus) {
            zoom -= 0.10;
        }
        if icon(&ui, 857., Icon::In) || is_key_pressed(KeyCode::Equal) {
            zoom += 0.10;
        }
        if icon(&ui, 909., Icon::Close) || ui.back() {
            // Consume the closing edge before handing input back to the caller.
            show_mouse(true);
            next_frame().await;
            return Ok(());
        }
        if let Some(next) = target {
            let next = next.clamp(start, end);
            if next != tick {
                player.seek(next)?;
                tick = next;
            }
            timer = ReplayClock::default();
            if tick == end {
                paused = true;
            }
            last = now();
        }
    }
}
