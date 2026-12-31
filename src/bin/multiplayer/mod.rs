//! Private matches share a display and semantic controls on desktop and WASM.
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    network::{
        self as net, client::Client, lobby::*, orders::Intent, replay::Replay, Error, EMPTY,
    },
};
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use browser::GuestSocket;
#[cfg(not(target_arch = "wasm32"))]
use net::{
    native::{GuestSocket, HostIo},
    orders::Order,
    server::Server,
};
mod field;
mod library;
mod playback;
use super::{
    multiplayer_input::{Field, Navigation},
    HostAudio,
};
use crate::host::{settings::Settings, ScreenTexture};
use openburseg::world::scheduler::MissionSimulation;
use std::cell::RefCell;

#[cfg(target_os = "macos")]
thread_local! {
    /// Screens that normally request the OS pointer use a software arrow on Mac.
    static MENU_ARROW: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Select the menu arrow instead of the battlefield cursor.
/// - `visible` Whether to draw the arrow.
#[cfg(target_os = "macos")]
fn show_mouse(visible: bool) {
    MENU_ARROW.set(visible);
}

/// Present the pointer after all multiplayer UI layers.
#[cfg(target_os = "macos")]
async fn next_frame() {
    crate::host::multiplayer_pointer(MENU_ARROW.get());
    macroquad::prelude::next_frame().await;
}

/// Bridge replicated game cues to the host audio output.
struct Sound<'a> {
    /// Display and input preferences.
    settings: &'a mut Settings,
    /// Title session used only for the local settings screen.
    simulation: &'a mut MissionSimulation,
    /// Shared surface for options and results.
    texture: &'a ScreenTexture,
    /// Audio output used during multiplayer.
    output: &'a mut HostAudio,
    /// Presentation time and randomness stay independent of authoritative orders.
    clock: crate::frame_clock::FrameClock,
    /// Local stream for campaign track selection.
    random: openburseg::world::scripts::GameRandom,
    /// Dispatcher that turns game cues into playback requests.
    dispatch: openburseg::audio::dispatch::Dispatcher,
}
impl<'a> Sound<'a> {
    /// Prepare audio for one match or replay.
    /// - `simulation` Title session holding local preferences.
    /// - `texture` Shared surface for options and results.
    /// - `output` Destination for the result.
    /// - `settings` Local user preferences.
    /// Returns the initialized state.
    fn new(
        settings: &'a mut Settings,
        simulation: &'a mut MissionSimulation,
        texture: &'a ScreenTexture,
        output: &'a mut HostAudio,
    ) -> Self {
        let mut sound = Self {
            settings,
            simulation,
            texture,
            output,
            clock: Default::default(),
            random: openburseg::world::scripts::GameRandom::cold_start(),
            dispatch: Default::default(),
        };
        sound.dispatch.preferences = sound.simulation.sound_preferences();
        sound
    }

    /// Advance the campaign playlist on the local display clock.
    /// - `assets` Shared music maps.
    /// - `options` Suspend the playlist for audio previews.
    fn music(&mut self, assets: &GameAssets, options: bool) {
        let seconds = get_frame_time().clamp(0., 0.1);
        self.output
            .advance(std::time::Duration::from_secs_f32(seconds));
        self.dispatch.preferences = self.simulation.sound_preferences();
        self.clock.add_frame(seconds);
        while self.clock.take_tick() {
            self.dispatch
                .multiplayer_music(&assets.audio.maps, &mut self.random, options);
        }
        self.dispatch.interrupt();
        for command in self.dispatch.take_commands() {
            self.output.accept(command);
        }
    }

    /// Play newly received multiplayer cues.
    ///
    /// - `assets` sound banks and game data.
    /// - `cues` replicated cues to dispatch.
    /// - `field` Active match display.
    fn play(&mut self, assets: &GameAssets, cues: &[net::Cue], field: &mut Battlefield) {
        use openburseg::{audio::dispatch::Cue, world::combat::ImpactCue};
        self.music(assets, field.options_open());
        for cue in field
            .feedback(cues)
            .into_iter()
            .chain(cues.iter().filter_map(|c| match *c {
                net::Cue::Impact { effect, .. } => ImpactCue::sound_event(effect).map(Cue::Effect),
                net::Cue::Effect(id) => Some(Cue::Effect(id)),
                net::Cue::Voice(id) => Some(Cue::Voice(id)),
                net::Cue::Shake(_) => None,
            }))
        {
            self.dispatch.cue(&assets.audio.maps, cue);
        }
        self.dispatch.interrupt();
        for command in self.dispatch.take_commands() {
            self.output.accept(command);
        }
    }
}
use field::{Battlefield, Event};
/// Multiplayer page background color.
const BG: Color = Color::from_hex(0x13161a);
/// Background color for interactive panels.
const PANEL: Color = Color::from_hex(0x272e34);
/// Highlight color for titles and active controls.
const GOLD: Color = Color::from_hex(0xf2ba65);
/// Text color for standard labels.
const PALE: Color = Color::from_hex(0xeee3ca);
/// House names in multiplayer house ID order.
const HOUSES: [&str; 3] = ["Harkonnen", "Atreides", "Ordos"];
/// Seat colors in multiplayer seat order.
const COLORS: [Color; 3] = [RED, SKYBLUE, LIME];
/// Read the current UI clock.
/// Returns milliseconds reported by the graphical runtime.
fn now() -> u64 {
    (get_time() * 1000.) as u64
}
/// Layout and input mappings for the current screen.
struct Ui<'a> {
    /// Controller navigation state.
    nav: Option<&'a RefCell<Navigation>>,
    /// Sampled controller buttons.
    pad: u8,
    /// Game settings glyphs for the connection and lobby screens.
    font: Option<Texture2D>,
    /// Scale from logical coordinates to window pixels.
    scale: f32,
    /// Horizontal origin of the logical viewport.
    x: f32,
    /// Vertical origin of the logical viewport.
    y: f32,
    /// Pointer position in logical coordinates.
    mouse: Vec2,
}
impl<'a> Ui<'a> {
    /// Attach menu navigation to this screen.
    /// - `nav` Controller navigation state.
    fn navigate(&mut self, nav: &'a RefCell<Navigation>) {
        self.menu_input(nav, false);
    }

    /// Merge keyboard edges with the sampled gamepad.
    /// - `nav` Controller navigation state.
    /// - `editing` Leave Enter and Space to the active text field.
    fn menu_input(&mut self, nav: &'a RefCell<Navigation>, editing: bool) {
        self.pad = crate::host::menu_pad();
        for (key, mask) in [
            (KeyCode::Up, 1),
            (KeyCode::Down, 2),
            (KeyCode::Left, 4),
            (KeyCode::Right, 8),
        ] {
            if is_key_pressed(key) {
                self.pad |= mask;
            }
        }
        if !editing && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) {
            self.pad |= 64;
        }
        if is_key_pressed(KeyCode::Tab) {
            let reverse = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            nav.borrow_mut()
                .navigate(self.pad, if reverse { -1 } else { 1 });
        } else {
            nav.borrow_mut().begin(self.pad);
        }
        self.nav = Some(nav);
    }

    /// Whether the player requested the previous screen.
    /// Returns whether the player requested the previous screen.
    fn back(&self) -> bool {
        is_key_pressed(KeyCode::Escape) || self.nav.is_some_and(|n| n.borrow().back)
    }

    /// Derive the UI transform for the current window.
    /// Returns a viewport transform and pointer sample for this frame.
    fn new() -> Self {
        let scale = (screen_width() / 960.)
            .min(screen_height() / 600.)
            .max(0.01);
        let x = (screen_width() - 960. * scale) / 2.;
        let y = (screen_height() - 600. * scale) / 2.;
        let (mx, my) = mouse_position();
        Self {
            nav: None,
            pad: 0,
            font: None,
            scale,
            x,
            y,
            mouse: vec2((mx - x) / scale, (my - y) / scale),
        }
    }
    /// Draw a rectangle in logical coordinates.
    ///
    /// - `c` fill color.
    /// - `h` rectangle height.
    /// - `w` rectangle width.
    /// - `x` left edge in logical pixels.
    /// - `y` top edge in logical pixels.
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(
            self.x + x * self.scale,
            self.y + y * self.scale,
            w * self.scale,
            h * self.scale,
            c,
        )
    }
    /// Draw a text label in logical coordinates.
    ///
    /// - `c` text color.
    /// - `s` label text.
    /// - `size` logical font size.
    /// - `x` horizontal origin.
    /// - `y` logical baseline position.
    fn text(&self, x: f32, y: f32, size: f32, s: &str, c: Color) {
        if let Some(font) = &self.font {
            let advance = size * 0.54;
            let height = size * 0.78;
            for (i, ch) in s.chars().enumerate() {
                let glyph = if ch.is_ascii() { ch as u8 } else { b'?' };
                draw_texture_ex(
                    font,
                    (self.x + (x + i as f32 * advance) * self.scale).round(),
                    (self.y + (y - height) * self.scale).round(),
                    c,
                    DrawTextureParams {
                        dest_size: Some(vec2(advance * self.scale, height * self.scale)),
                        source: Some(Rect::new(0., f32::from(glyph) * 8., 8., 8.)),
                        ..Default::default()
                    },
                );
            }
            return;
        }
        draw_text(
            s,
            self.x + x * self.scale,
            self.y + y * self.scale,
            (self.scale * size).max(1.),
            c,
        );
    }
    /// Draw a button and consume its click for the current frame.
    ///
    /// - `label` button caption.
    /// - `w` logical button width.
    /// - `x` button's left position.
    /// - `y` button's top position.
    ///
    /// Returns whether the user clicked the button.
    fn button(&self, x: f32, y: f32, w: f32, label: &str) -> bool {
        let bounds = Rect::new(x, y, w, 32.);
        let hover = bounds.contains(self.mouse);
        let click = hover && is_mouse_button_pressed(MouseButton::Left);
        let (focused, activate) = self.nav.map_or((false, click), |nav| {
            nav.borrow_mut().control(bounds, click)
        });
        if focused {
            self.rect(x - 2., y - 2., w + 4., 36., GOLD);
        }
        self.rect(x, y, w, 32., if hover { GOLD } else { PANEL });
        let size = if self.font.is_some() {
            19_f32.min((w - 16.) / (label.len().max(1) as f32 * 0.54))
        } else {
            19.
        };
        self.text(x + 8., y + 22., size, label, if hover { BG } else { PALE });
        activate
    }
    /// Register an icon after the main actions in the focus order.
    /// - `bounds` Logical button bounds.
    /// Returns whether the icon was activated.
    fn icon_button(&self, bounds: Rect) -> bool {
        if let Some(nav) = self.nav {
            nav.borrow_mut().defer(bounds);
        }
        self.button(bounds.x, bounds.y, bounds.w, "")
    }

    /// Two overlapping sheets with the same focus and hit area as other buttons.
    /// - `x` Left edge of the button.
    /// - `y` Top edge of the button.
    /// Returns whether the button was activated.
    #[cfg(not(target_arch = "wasm32"))]
    fn copy_button(&self, x: f32, y: f32) -> bool {
        let bounds = Rect::new(x, y, 38., 32.);
        let clicked = self.icon_button(bounds);
        let hover = bounds.contains(self.mouse);
        for (dx, dy) in [(10., 6.), (15., 11.)] {
            self.rect(x + dx, y + dy, 13., 16., if hover { BG } else { PALE });
            self.rect(
                x + dx + 2.,
                y + dy + 2.,
                9.,
                12.,
                if hover { GOLD } else { PANEL },
            );
        }
        clicked
    }

    /// Display the end of a long endpoint at a readable size while editing.
    /// - `field` Connection setting being edited.
    /// - `focus` Currently focused input.
    /// - `value` Editable text.
    /// Returns whether the field was activated.
    fn text_field(&self, field: Field, value: &str, focus: Option<Field>) -> bool {
        let (x, y, width, hint) = match field {
            Field::Lan => (58., 325., 236., "Enter host IP"),
            Field::Relay => (58., 215., 814., "Use default relay"),
            Field::Code => (58., 325., 236., "Enter room code"),
        };
        if focus != Some(field) {
            return self.button(x, y, width, if value.is_empty() { hint } else { value });
        }
        let advance = 19. * 0.54;
        let capacity = ((width - 20.) / advance) as usize;
        let start = value.chars().count().saturating_sub(capacity);
        let visible = value
            .char_indices()
            .nth(start)
            .map_or("", |(i, _)| &value[i..]);
        let activated = self.button(x, y, width, visible);
        self.rect(x, y + 33., width, 2., GOLD);
        if get_time().fract() < 0.65 {
            let caret = x + 9. + visible.chars().count() as f32 * advance;
            self.rect(
                caret,
                y + 6.,
                2.,
                20.,
                if Rect::new(x, y, width, 32.).contains(self.mouse) {
                    BG
                } else {
                    PALE
                },
            );
        }
        activated
    }

    /// Draw the common multiplayer page frame.
    ///
    /// - `subtitle` caption shown under the page title.
    fn page(&self, subtitle: &str) {
        clear_background(BG);
        self.rect(36., 38., 4., 54., GOLD);
        let title_y = if subtitle.is_empty() { 79. } else { 60. };
        self.text(58., title_y, 35., "MULTIPLAYER", GOLD);
        if !subtitle.is_empty() {
            self.text(58., 87., 22., subtitle, PALE);
        }
    }
}
/// Build an atlas from the same 8x8 tiles used by the settings screen.
/// - `assets` Loaded game assets.
/// Returns the menu font texture.
fn settings_font(assets: &GameAssets) -> Texture2D {
    let mut pixels = Vec::with_capacity(128 * 64 * 4);
    for byte in &assets.screens.menu.settings_font {
        for color in [byte >> 4, byte & 15] {
            pixels.extend_from_slice(&match color {
                8 => [255, 255, 255, 255],
                15 => [0, 0, 0, 150],
                _ => [0; 4],
            });
        }
    }
    let font = Texture2D::from_rgba8(8, 1024, &pixels);
    font.set_filter(FilterMode::Nearest);
    font
}
/// Keep keyboard requests tied to entering an editor, never to the render loop.
/// - `show` Whether to display the keyboard.
fn keyboard(show: bool) {
    #[cfg(not(target_os = "linux"))]
    {
        miniquad::window::set_ime_enabled(show);
        miniquad::window::show_keyboard(show);
    }
    // Miniquad's Linux backends do not implement the virtual keyboard request.
    #[cfg(target_os = "linux")]
    if show && crate::multiplayer_input::steam_session(|key| std::env::var(key).ok()) {
        std::thread::spawn(|| {
            crate::multiplayer_input::open_keyboard(|program, args| {
                std::process::Command::new(program)
                    .args(args)
                    .status()
                    .is_ok_and(|s| s.success())
            });
        });
    }
}

/// Apply keyboard input to a connection setting.
/// - `field` Connection setting being edited.
/// - `value` Editable text.
fn edit(field: Field, value: &mut String) {
    if is_key_pressed(KeyCode::Backspace) {
        value.pop();
    }
    while let Some(c) = get_char_pressed() {
        field.append(value, c);
    }
    if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::LeftSuper))
        && is_key_pressed(KeyCode::V)
    {
        if let Some(s) = miniquad::window::clipboard_get() {
            value.clear();
            for c in s.trim().chars().take(field.limit()) {
                field.append(value, c);
            }
        }
    }
}

/// Run the multiplayer menu and enter the selected mode.
///
/// - `assets` game assets used by the menu and match.
/// - `audio` host audio output.
/// - `simulation` Title session supplying local preferences.
/// - `texture` Shared surface for options and results.
/// - `settings` Local user preferences.
pub(super) async fn menu(
    assets: &mut GameAssets,
    audio: &mut HostAudio,
    simulation: &mut MissionSimulation,
    texture: &ScreenTexture,
    settings: &mut Settings,
) {
    show_mouse(true);
    next_frame().await;
    let font = settings_font(assets);
    let mut lan = String::new();
    let mut url = settings.relay_url().to_owned();
    let mut code = String::new();
    let nav = RefCell::new(Navigation::default());
    let mut focus = None;
    let mut message = String::new();
    let mut library = None;
    let mut online = true;
    let mut sound = Sound::new(settings, simulation, texture, audio);
    loop {
        sound.music(assets, false);
        let mut ui = Ui::new();
        ui.menu_input(&nav, focus.is_some());
        ui.font = Some(font.clone());
        let was_editing = focus.is_some();
        let leave_editor = ui.back()
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Tab)
            || ui.pad & 15 != 0
            || is_mouse_button_pressed(MouseButton::Left);
        if leave_editor {
            focus = None;
        }
        let mut activate = None;
        ui.page("");
        if ui.button(58., 536., 130., "Back") || (!was_editing && ui.back()) {
            if was_editing {
                keyboard(false);
            }
            sound.settings.save_relay(&url);
            break;
        }
        for (internet, x, label) in [(true, 58., "INTERNET"), (false, 260., "LAN")] {
            if !internet && cfg!(target_arch = "wasm32") {
                continue;
            }
            if ui.button(x, 122., 190., label) && (internet != online || library.is_some()) {
                online = internet;
                library = None;
                message.clear();
                focus = None;
            }
            if library.is_none() && online == internet {
                ui.rect(x, 156., 190., 3., GOLD);
            }
        }
        let tab = if cfg!(target_arch = "wasm32") {
            260.
        } else {
            462.
        };
        if ui.button(tab, 122., 202., "WATCH REPLAY") {
            ui.rect(58., 156., 392., 3., BG);
            library = Some(library::Library::new());
            message.clear();
            focus = None;
            if was_editing {
                keyboard(false);
            }
        }
        if let Some(list) = &mut library {
            ui.rect(tab, 156., 202., 3., GOLD);
            if let Some(result) = list.draw(&ui).await {
                message.clear();
                if let Err(e) = playback::open(assets, &mut sound, result).await {
                    message = format!("Cannot open replay ({e:?})");
                }
                // The replay owns its own frame loop. Rebuild the menu before drawing again.
                next_frame().await;
                continue;
            }
            ui.text(58., 515., 17., &message, GOLD);
            next_frame().await;
            continue;
        }
        if online {
            ui.text(58., 205., 20., "Relay address", PALE);
            if ui.text_field(Field::Relay, &url, focus) {
                activate = Some(Field::Relay);
            }
        } else {
            ui.text(
                58.,
                225.,
                19.,
                "Trusted LAN   /   Host IP or IP:port   /   Default port 8788",
                PALE,
            );
        }
        let mut launch = None;
        if !cfg!(target_arch = "wasm32") && ui.button(58., 275., 185., "Host game") {
            launch = Some((true, online));
        }
        let (field, value) = if online {
            (Field::Code, &code)
        } else {
            (Field::Lan, &lan)
        };
        if ui.text_field(field, value, focus) {
            activate = Some(field);
        }
        if ui.button(306., 325., 185., "Join game") {
            if let Some(prompt) = field.join_prompt(value) {
                message = prompt.into();
                activate = Some(field);
            } else {
                launch = Some((false, online));
            }
        }
        ui.text(58., 494., 20., &message, GOLD);
        if let Some(field) = activate {
            focus = Some(field);
            keyboard(true);
        } else if was_editing && focus.is_none() {
            keyboard(false);
        }
        if let Some(field) = focus {
            let value = match field {
                Field::Lan => &mut lan,
                Field::Relay => &mut url,
                Field::Code => &mut code,
            };
            let prompt = field.join_prompt(value);
            edit(field, value);
            if !value.is_empty() && prompt == Some(message.as_str()) {
                message.clear();
            }
        } else {
            while get_char_pressed().is_some() {}
        }
        if let Some((host, online)) = launch {
            next_frame().await;
            if online {
                sound.settings.save_relay(&url);
                if url.is_empty() {
                    url = sound.settings.relay_url().to_owned();
                }
            }
            let result = if host {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    host_room(assets, online.then_some(url.as_str()), &mut sound).await
                }
                #[cfg(target_arch = "wasm32")]
                {
                    Err(Error::Unavailable)
                }
            } else {
                guest_room(
                    assets,
                    if online { &url } else { &lan },
                    online.then_some(code.as_str()),
                    &mut sound,
                )
                .await
            };
            message = result.err().map_or(String::new(), |e| match e {
                Error::Timeout => "Connection timed out. Check the host and relay.".into(),
                Error::Limit => "Network queue limit reached.".into(),
                Error::RoomMissing => "Room not found. Check the code and relay.".into(),
                Error::HostAway => "Host reconnecting. Try again shortly.".into(),
                Error::RoomClosed => "Game already started.".into(),
                Error::RoomFull => "No guest slots available.".into(),
                Error::Version => error(4).into(),
                _ => format!("Connection ended ({e:?}). Check the local pack, endpoint and room."),
            });
            focus = None;
        }
        next_frame().await
    }
    sound.output.reset();
}
/// Draw the lobby and collect a local action.
///
/// - `assets` assets that describe available presets.
/// - `bot_choice` whether the bot-selection control is open.
/// - `latency` reported round-trip times per seat.
/// - `seat` local player seat.
/// - `state` current room state.
/// - `ui` current layout and pointer state.
///
/// Returns the requested lobby action, if any.
fn lobby(
    ui: &Ui,
    state: &RoomState,
    seat: u8,
    latency: &[u16; 3],
    assets: &GameAssets,
    bot_choice: &mut bool,
) -> Option<Action> {
    let mut action = None;
    let host = seat == 0;
    let ready = state.ready & (1 << seat) != 0;
    if state.free() == 0 {
        *bot_choice = false;
    }
    for i in 0..3 {
        let y = 155. + i as f32 * 48.;
        let h = state.houses[i];
        let role = if state.occupied & (1 << i) == 0 {
            "Open"
        } else if i == 0 {
            "Host"
        } else if state.bot_mask() & (1 << i) != 0 {
            "Bot"
        } else {
            "Guest"
        };
        let name = HOUSES.get(h as usize).copied().unwrap_or("-");
        let status = if state.ready_seats() & (1 << i) != 0 {
            "Ready"
        } else {
            ""
        };
        ui.text(
            58.,
            y,
            22.,
            &format!(
                "{}  {}   {}",
                i + 1,
                role,
                if i == seat as usize { "(you)" } else { "" }
            ),
            PALE,
        );
        ui.text(
            238.,
            y,
            22.,
            name,
            COLORS.get(h as usize).copied().unwrap_or(GRAY),
        );
        ui.text(392., y, 20., status, LIME);
        if role == "Guest" {
            ui.text(480., y, 19., &format!("{} ms", latency[i]), GRAY)
        }
    }
    if let Some(map) = assets.battlefield.map(state.map_id as usize) {
        // Terrain alone is public. Coalesce equal runs to limit draw calls.
        let mut tiles = [0; 4096];
        map.apply(&mut tiles);
        ui.rect(654., 116., 196., 196., GOLD);
        for (y, row) in tiles.chunks_exact(64).enumerate() {
            let color = |tile: u8| match assets.battlefield.classes[tile as usize] {
                4 | 5 => 0x785446,
                6 | 7 => 0x463436,
                8 => 0xd57424,
                9 => 0xad3c15,
                2 | 3 => 0xb38854,
                _ => 0xe1b978,
            };
            let mut x = 0;
            while x < 64 {
                let tint = color(row[x]);
                let start = x;
                while x < 64 && color(row[x]) == tint {
                    x += 1;
                }
                ui.rect(
                    656. + 3. * start as f32,
                    118. + 3. * y as f32,
                    3. * (x - start) as f32,
                    3.,
                    Color::from_hex(tint),
                );
            }
        }
    }
    if host {
        let refresh = Rect::new(604., 118., 36., 32.);
        if ui.icon_button(refresh) {
            action = Some(Action::RefreshMap);
        }
        let ink = if refresh.contains(ui.mouse) { BG } else { GOLD };
        // Pixel-art circular arrow, independent of the loaded font.
        for (y, row) in [
            "...####..",
            ".##....#.",
            ".#....###",
            "#........",
            "#........",
            "#.......#",
            ".#.....#.",
            ".##...##.",
            "...###...",
        ]
        .iter()
        .enumerate()
        {
            for (x, b) in row.bytes().enumerate() {
                if b == b'#' {
                    ui.rect(
                        refresh.x + 9. + 2. * x as f32,
                        refresh.y + 7. + 2. * y as f32,
                        2.,
                        2.,
                        ink,
                    );
                }
            }
        }
    }
    ui.text(
        58.,
        293.,
        21.,
        &format!(
            "{} credits    /    {}    /    Map {}",
            state.credits,
            if state.fast { "1.25x" } else { "1x" },
            state.map_id
        ),
        GOLD,
    );
    ui.text(
        58.,
        346.,
        22.,
        if *bot_choice {
            "Bot house"
        } else if ready {
            "House locked"
        } else {
            "Your house"
        },
        PALE,
    );
    for h in state.choices(if *bot_choice { EMPTY } else { seat }) {
        if (*bot_choice || !ready)
            && ui.button(58. + h as f32 * 164., 361., 152., HOUSES[h as usize])
        {
            action = Some(if *bot_choice {
                Action::AddBot(h)
            } else {
                Action::Choose(h)
            });
            *bot_choice = false
        }
    }
    if host {
        if ui.button(58., 407., 152., "Credits") {
            action = Some(Action::Configure {
                credits: match state.credits {
                    1000 => 2000,
                    2000 => 5000,
                    _ => 1000,
                },
                fast: state.fast,
            })
        }
        if ui.button(222., 407., 152., "Speed") {
            action = Some(Action::Configure {
                credits: state.credits,
                fast: !state.fast,
            })
        }
        if state.bot != EMPTY {
            if ui.button(550., 407., 152., "Remove bot") {
                action = Some(Action::RemoveBot)
            }
        }
        if state.free() > 0
            && ui.button(
                386.,
                407.,
                152.,
                if *bot_choice { "Cancel bot" } else { "Add bot" },
            )
        {
            *bot_choice = !*bot_choice
        }
        if state.start_action().is_none() {
            ui.text(768., 554., 19., "Start", GRAY);
        } else if ui.button(760., 532., 155., "Start") {
            action = state.start_action()
        }
    }
    if state.houses[seat as usize] == EMPTY {
        ui.text(602., 554., 19., "Ready", GRAY);
    } else if ui.button(594., 532., 150., if ready { "Not ready" } else { "Ready" }) {
        action = Some(Action::Ready(!ready))
    }
    action
}
/// Open the appropriate guest transport.
///
/// - `address` relay URL or LAN address.
/// - `code` invitation code for relay play.
/// - `resume` whether this is a reconnection attempt.
///
/// Returns a browser or native guest transport, or a connection error.
fn connect(address: &str, code: Option<&str>, resume: bool) -> net::Result<GuestSocket> {
    if let Some(code) = code {
        return GuestSocket::online(address, code, resume);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        GuestSocket::lan(net::native::lan_address(address)?)
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err(Error::Invalid)
    }
}
/// Translate a lobby rejection for display.
///
/// - `code` protocol rejection code.
///
/// Returns the user-facing reason for the rejection.
fn error(code: u8) -> &'static str {
    match code {
        1 => "Room full or admission closed",
        2 => "House already taken",
        3 => "Lobby changed. Check settings again.",
        4 => "Incompatible rules or protocol. Use the same game version.",
        10 => "Different data catalog. Check the local game pack.",
        11 => "Different map presets. Check the local installation.",
        5 => "Waiting for ready players",
        7 => "Refresh rate limited",
        9 => "Host closed the match",
        12 => "You were not ready. The host started without you.",
        _ => "Unavailable",
    }
}
mod rooms;
use rooms::guest_room;
#[cfg(not(target_arch = "wasm32"))]
use rooms::host_room;
