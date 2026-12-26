//! Private matches share a display and semantic controls on desktop and WASM.
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    network::{
        self as net, client::Client, lobby::*, orders::Intent, replay::Replay, Error, EMPTY,
    },
    world::skirmish::Preset,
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
mod playback;
use super::{
    multiplayer_input::{Field, Navigation},
    HostAudio,
};
use std::cell::RefCell;

/// Bridge replicated game cues to the host audio output.
struct Sound<'a> {
    settings: &'a super::host::settings::Settings,
    /// Audio output used during multiplayer.
    output: &'a mut HostAudio,
    /// Dispatcher that turns game cues into playback requests.
    dispatch: openburseg::audio::dispatch::Dispatcher,
}
impl<'a> Sound<'a> {
    /// Prepare audio for one match or replay.
    fn new(
        settings: &'a super::host::settings::Settings,
        output: &'a mut HostAudio,
        effects: bool,
    ) -> Self {
        let mut sound = Self {
            settings,
            output,
            dispatch: Default::default(),
        };
        sound.dispatch.preferences.effects = effects;
        sound
    }

    /// Play newly received multiplayer cues.
    ///
    /// - `assets` sound banks and game data.
    /// - `cues` replicated cues to dispatch.
    fn play(&mut self, assets: &GameAssets, cues: &[net::Cue], field: &mut Battlefield) {
        use openburseg::{audio::dispatch::Cue, world::combat::ImpactCue};
        self.output.advance(std::time::Duration::from_secs_f32(
            get_frame_time().clamp(0., 0.1),
        ));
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
    nav: Option<&'a RefCell<Navigation>>,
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
    fn navigate(&mut self, nav: &'a RefCell<Navigation>) {
        self.use_pad(nav, crate::host::menu_pad());
    }

    fn use_pad(&mut self, nav: &'a RefCell<Navigation>, pad: u8) {
        self.pad = pad;
        nav.borrow_mut().begin(self.pad);
        self.nav = Some(nav);
    }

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
    /// Display the end of a long endpoint at a readable size while editing.
    fn text_field(&self, field: Field, value: &str, focus: Option<Field>) -> bool {
        let (x, y, width, hint) = match field {
            Field::Lan => (236., 164., 474., "Enter host IP"),
            Field::Relay => (58., 297., 486., "Use default relay"),
            Field::Code => (58., 341., 250., "Room code"),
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
        self.text(58., 60., 35., "MULTIPLAYER", GOLD);
        self.text(58., 87., 22., subtitle, PALE);
    }
}
/// Build an atlas from the same 8x8 tiles used by the settings screen.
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
/// - `effects` whether sound effects are enabled.
pub(super) async fn menu(
    assets: &mut GameAssets,
    audio: &mut HostAudio,
    effects: bool,
    settings: &mut super::host::settings::Settings,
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
    let mut record = true;
    loop {
        let mut ui = Ui::new();
        ui.navigate(&nav);
        ui.font = Some(font.clone());
        let was_editing = focus.is_some();
        let leave_editor = ui.back()
            || is_key_pressed(KeyCode::Enter)
            || ui.pad & 15 != 0
            || is_mouse_button_pressed(MouseButton::Left);
        if leave_editor {
            focus = None;
        }
        let mut activate = None;
        ui.page("Private skirmish    /    Two or three houses");
        if ui.button(58., 536., 130., "Back") || (!was_editing && ui.back()) {
            if was_editing {
                keyboard(false);
            }
            settings.save_relay(&url);
            break;
        }
        let mut launch = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.text(58., 146., 23., "Trusted LAN", GOLD);
            ui.text(
                236.,
                146.,
                23.,
                "Direct join   /   Host IP or IP:port",
                GOLD,
            );
            if ui.button(58., 164., 150., "Host") {
                launch = Some((true, false))
            }
            if ui.text_field(Field::Lan, &lan, focus) {
                activate = Some(Field::Lan)
            }
            if ui.button(722., 164., 150., "Join") {
                launch = Some((false, false))
            }
            ui.text(
                58.,
                219.,
                18.,
                "Host listens on all interfaces. Default port: 8788.",
                GRAY,
            );
        }
        ui.text(58., 279., 23., "Internet   /   WSS relay endpoint", GOLD);
        if ui.text_field(Field::Relay, &url, focus) {
            activate = Some(Field::Relay)
        }
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button(560., 297., 185., "Create room") {
            launch = Some((true, true))
        }
        if ui.text_field(Field::Code, &code, focus) {
            activate = Some(Field::Code)
        }
        if ui.button(320., 341., 210., "Join by code") {
            launch = Some((false, true))
        }
        if ui.button(
            58.,
            411.,
            250.,
            if record {
                "Record replay   ON"
            } else {
                "Record replay   OFF"
            },
        ) {
            record = !record
        }
        if ui.button(321., 411., 238., "Watch replay") {
            if was_editing {
                keyboard(false);
            }
            let mut sound = Sound::new(settings, audio, effects);
            message = match playback::open(assets, &mut sound).await {
                Ok(()) => String::new(),
                Err(e) => format!("Cannot open replay ({e:?})"),
            };
            focus = None;
            next_frame().await;
            continue;
        }
        ui.text(58., 494., 20., &message, GOLD);
        ui.text(
            550.,
            558.,
            18.,
            if focus.is_some() {
                "Enter / B   Finish editing"
            } else {
                "A   Select / Edit      B   Back"
            },
            PALE,
        );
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
            edit(field, value);
        } else {
            while get_char_pressed().is_some() {}
        }
        if let Some((host, online)) = launch {
            next_frame().await;
            if online {
                settings.save_relay(&url);
                if url.is_empty() {
                    url = settings.relay_url().to_owned();
                }
            }
            let mut sound = Sound::new(settings, audio, effects);
            let result = if host {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    host_room(assets, online.then_some(url.as_str()), record, &mut sound).await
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
                    record,
                    &mut sound,
                )
                .await
            };
            message = result.err().map_or(String::new(), |e| match e {
                Error::Timeout => "Connection timed out. Check the host and relay.".into(),
                Error::Limit => "Room full or queue limit reached.".into(),
                Error::Version => error(4).into(),
                _ => format!("Connection ended ({e:?}). Check the local pack, endpoint and room."),
            });
            focus = None;
        }
        next_frame().await
    }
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
    if let Ok(map) = Preset::authored(assets, state.preset().max(2)) {
        ui.rect(656., 118., 192., 192., Color::from_hex(0x816349));
        for c in &map.spice {
            ui.rect(
                656. + 3. * c.x as f32,
                118. + 3. * c.y as f32,
                3.,
                3.,
                ORANGE,
            )
        }
        for (i, (c, _)) in map.starts.iter().enumerate() {
            ui.rect(
                656. + 3. * c.x as f32,
                118. + 3. * c.y as f32,
                10.,
                10.,
                state
                    .houses
                    .iter()
                    .enumerate()
                    .filter(|(n, _)| state.occupied & (1 << n) != 0)
                    .nth(
                        (i + map.starts.len() - state.rotation as usize % map.starts.len())
                            % map.starts.len(),
                    )
                    .and_then(|(_, h)| COLORS.get(*h as usize))
                    .copied()
                    .unwrap_or(GRAY),
            )
        }
    }
    ui.text(
        58.,
        293.,
        21.,
        &format!(
            "{} credits    /    {}    /    Layout {}",
            state.credits,
            if state.fast { "1.25x" } else { "1x" },
            state.preset().max(2)
        ),
        GOLD,
    );
    ui.text(
        58.,
        346.,
        22.,
        if *bot_choice {
            "Confirm bot house"
        } else if ready {
            "Select Not ready to change house"
        } else {
            "Choose your house"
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
        8 => "Order rejected",
        9 => "Host closed the match",
        12 => "You were not ready. The host started without you.",
        _ => "Unavailable",
    }
}
/// Run the guest lobby, match, and reconnect loop.
///
/// - `address` relay URL or LAN endpoint.
/// - `assets` game assets for compatibility, audio, and rendering.
/// - `code` optional relay invitation.
/// - `record` whether to record a replay.
/// - `sound` output for multiplayer sound cues.
///
/// Returns success when the player leaves, or a transport or protocol error.
async fn guest_room(
    assets: &GameAssets,
    address: &str,
    code: Option<&str>,
    record: bool,
    sound: &mut Sound<'_>,
) -> net::Result<()> {
    let font = settings_font(assets);
    let mut client = Client::new(assets, "Guest".into(), now())?;
    client.recording = record;
    let mut socket = Some(connect(address, code, false)?);
    let mut field = Battlefield::new(sound.settings);
    let nav = RefCell::new(Navigation::default());
    let mut retry = 0;
    let mut deadline = None;
    loop {
        let time = now();
        if let Some(link) = socket.as_mut() {
            if let Err(e) = link.pump(&mut client, time) {
                if !matches!(client.phase(), PLAY | RESULTS) && client.error.is_none() {
                    return Err(e);
                }
                client.disconnect();
                socket = None;
                deadline.get_or_insert(time + 60000);
                retry = if client.seat == EMPTY {
                    u64::MAX
                } else {
                    time + 1000
                };
            } else if client.connected {
                deadline = None
            }
        } else if time >= retry {
            if deadline.is_some_and(|end| time >= end) {
                return Err(Error::Timeout);
            }
            client.resume(time)?;
            socket = Some(connect(address, code, true)?)
        }
        let mut ui = Ui::new();
        if let Some(counts) = client.partial.take() {
            field.partial(counts);
        }
        if let Some((code, detail)) = client.error.take() {
            if code == 12 {
                socket = None;
                retry = u64::MAX;
                client.state = None;
            }
            if client.seat == EMPTY && matches!(code, 1 | 4 | 10 | 11) {
                socket = None;
                retry = u64::MAX;
            }
            field.notice = if code == 7 {
                format!("Refresh available in {} ms", detail)
            } else {
                error(code).into()
            }
        }
        let phase = client.phase();
        if phase == ABORTED {
            return Err(Error::Unavailable);
        }
        if let Some(view) = client.replica.view() {
            let enabled = client.can_order();
            let event = field.draw(
                &ui,
                assets,
                view,
                false,
                enabled,
                client.pending.len(),
                client.observed_tick,
            );
            if !client.connected || client.refreshing || !matches!(phase, PLAY | RESULTS) {
                ui.rect(0., 0., 740., 48., BG);
            }
            if !client.connected {
                ui.text(20., 36., 24., "Disconnected - reconnecting", GOLD)
            } else if client.refreshing {
                ui.text(20., 36., 24., "Refreshing state", GOLD)
            } else if phase != PLAY && phase != RESULTS {
                ui.text(
                    20.,
                    36.,
                    24.,
                    if phase == COUNTDOWN {
                        "Get ready"
                    } else {
                        "Loading"
                    },
                    GOLD,
                )
            }
            match event {
                Event::Issue(ids, intent) if enabled => {
                    client.order(ids, intent)?;
                }
                Event::Refresh if client.connected => client.request(0)?,
                Event::Leave => return Ok(()),
                Event::Save => field.save(client.replay.as_ref()),
                _ => (),
            }
            sound.play(assets, &client.cues, &mut field);
            client.cues.clear();
        } else {
            ui.navigate(&nav);
            ui.font = Some(font.clone());
            ui.page("Guest");
            if let Some(state) = client
                .state
                .as_ref()
                .filter(|s| s.phase == OPEN && client.seat < 3)
            {
                match lobby(&ui, state, client.seat, &client.latency, assets, &mut false) {
                    Some(Action::Choose(h)) => client.choose(h)?,
                    Some(Action::Ready(on)) => client.ready(on)?,
                    _ => (),
                }
            } else {
                ui.text(
                    58.,
                    170.,
                    23.,
                    if socket.is_none() {
                        "Cannot join room"
                    } else {
                        "Waiting for the host..."
                    },
                    PALE,
                )
            }
            ui.text(58., 485., 20., &field.notice, GOLD);
            if ui.button(58., 532., 144., "Leave") || ui.back() {
                return Ok(());
            }
        }
        next_frame().await
    }
}
/// Run the native host lobby and the authoritative multiplayer session.
///
/// - `relay` relay URL, or None to host on the LAN.
/// - `assets` game assets used to prepare and render the match.
/// - `record` whether to record gameplay.
/// - `sound` output for multiplayer sound cues.
///
/// Returns success on normal exit, or an error from setup, transport, or the match.
#[cfg(not(target_arch = "wasm32"))]
async fn host_room(
    assets: &mut GameAssets,
    relay: Option<&str>,
    record: bool,
    sound: &mut Sound<'_>,
) -> net::Result<()> {
    let (mut io, addresses) = if let Some(url) = relay {
        (HostIo::online(url)?, Vec::new())
    } else {
        HostIo::host_lan()?
    };
    let mut page = 0;
    let pages = addresses.len().div_ceil(2);
    let mut server = Server::new(Compatibility::local(assets)?)?;
    server.recording = record;
    let mut notice = String::new();
    let mut bot_choice = false;
    let font = settings_font(assets);
    let mut confirmation = None;
    let nav = RefCell::new(Navigation::default());
    let dialog = RefCell::new(Navigation::default());
    loop {
        while server.state().phase == OPEN {
            io.pump(&mut server, None, now())?;
            let mut ui = Ui::new();
            ui.font = Some(font.clone());
            if confirmation.is_some() {
                ui.navigate(&dialog);
                ui.page("Confirm start");
            } else {
                ui.navigate(&nav);
            }
            if confirmation.is_none() {
                if relay.is_some() {
                    ui.page(&io.address().unwrap_or_else(|| "Connecting...".into()));
                } else if addresses.is_empty() {
                    ui.page("No LAN address found");
                } else {
                    ui.page("LAN   /   Click IP to copy");
                    for (row, address) in addresses.iter().skip(page * 2).take(2).enumerate() {
                        let label = address.to_string();
                        if ui.button(380., 34. + row as f32 * 36., 390., &label) {
                            miniquad::window::clipboard_set(&label);
                            notice = format!("Copied {label}");
                        }
                    }
                    if pages > 1 && ui.button(778., 52., 94., &format!("{}/{} >", page + 1, pages))
                    {
                        page = (page + 1) % pages;
                    }
                }
            }
            if let Some(start @ Action::StartWithout { guests, .. }) = confirmation {
                let state = server.state();
                if confirmation != state.start_action() {
                    confirmation = None;
                    notice = "Lobby changed. Review players before starting.".into();
                } else {
                    let slot = guests.trailing_zeros() as usize;
                    let house = HOUSES
                        .get(state.houses[slot] as usize)
                        .copied()
                        .unwrap_or("No house");
                    ui.text(58., 200., 26., "Start without this player?", GOLD);
                    ui.text(
                        58.,
                        258.,
                        21.,
                        &format!("Guest {} ({house}) has not confirmed readiness.", slot + 1),
                        PALE,
                    );
                    ui.text(
                        58.,
                        298.,
                        21.,
                        "The match will start without this guest.",
                        PALE,
                    );
                    if ui.button(58., 360., 240., "Start without guest") {
                        confirmation = None;
                        if let Err(e) = server.configure(start, now()) {
                            notice = format!("Lobby: {e:?}");
                        }
                    } else if ui.button(320., 360., 152., "Cancel") || ui.back() {
                        confirmation = None;
                    }
                }
                next_frame().await;
                continue;
            }
            if relay.is_some() && ui.button(652., 52., 196., "Copy invitation") {
                if let Some(code) = io.address() {
                    miniquad::window::clipboard_set(&code)
                }
            }
            if let Some(action) = lobby(
                &ui,
                server.state(),
                0,
                &server.latency,
                assets,
                &mut bot_choice,
            ) {
                if matches!(action, Action::StartWithout { .. }) {
                    confirmation = Some(action);
                } else {
                    notice = match server.configure(action, now()) {
                        Ok(()) => String::new(),
                        Err(e) => format!("Lobby: {e:?}"),
                    }
                }
            }
            let pending = server
                .pending()
                .next()
                .map(|(id, name)| (id, name.to_string()));
            if let Some((id, name)) = pending {
                ui.text(58., 488., 21., &format!("Join request: {name}"), GOLD);
                if ui.button(500., 466., 140., "Accept") {
                    server.confirm(id, true)?
                }
                if ui.button(650., 466., 140., "Decline") {
                    server.confirm(id, false)?
                }
            } else {
                ui.text(58., 488., 20., &notice, GOLD)
            }
            if ui.button(58., 532., 150., "Close room") || ui.back() {
                return Ok(());
            }
            next_frame().await
        }
        let mut game = server.prepare(assets, now())?;
        let mut field = Battlefield::new(sound.settings);
        loop {
            io.pump(&mut server, Some(&mut game), now())?;
            sound.play(game.assets(), &server.cues, &mut field);
            let phase = server.state().phase;
            if phase == OPEN {
                break;
            }
            if phase == ABORTED {
                return Err(Error::Unavailable);
            }
            if let Some(receipt) = server.last_receipt.take() {
                if let Some(counts) = receipt.partial() {
                    field.partial(counts);
                }
                if !receipt.accepted {
                    field.notice = "Order rejected".into()
                }
            }
            let ui = Ui::new();
            let view = game.view(0)?;
            let enabled = phase == PLAY && !view.defeated();
            let event = field.draw(&ui, game.assets(), view, true, enabled, 0, game.tick());
            if matches!(phase, LOADING | COUNTDOWN) {
                ui.rect(0., 0., 740., 48., BG);
                ui.text(
                    22.,
                    36.,
                    24.,
                    if phase == COUNTDOWN {
                        "Get ready"
                    } else {
                        "Waiting for guests"
                    },
                    GOLD,
                )
            }
            match event {
                Event::Issue(subjects, intent) if enabled => {
                    let order = Order {
                        match_id: server.state().match_id,
                        id: game.next_id(0)?,
                        subjects,
                        intent,
                    };
                    game.submit(0, order)?;
                }
                Event::Refresh => {
                    field = Battlefield::new(sound.settings);
                    field.notice = "Local view refreshed".into()
                }
                Event::Leave => {
                    server.abort();
                    io.pump(&mut server, Some(&mut game), now())?;
                    return Ok(());
                }
                Event::Save => field.save(server.replay.as_ref()),
                Event::Rematch => match server.configure(Action::Rematch, now()) {
                    Ok(()) => break,
                    Err(Rejection::NotReady) => field.notice = "Waiting for state transfer".into(),
                    Err(_) => return Err(Error::Invalid),
                },
                _ => (),
            }
            next_frame().await
        }
    }
}
