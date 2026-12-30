//! Controller focus for immediate-mode multiplayer menus.
use macroquad::prelude::Rect;

/// Controller focus across lobby controls.
#[derive(Default)]
pub(crate) struct Navigation {
    /// Interactive bounds registered during layout.
    controls: Vec<Rect>,
    /// Icon actions follow the main controls in keyboard traversal.
    icons: Vec<Rect>,
    /// Current navigation target.
    focus: Option<Rect>,
    /// Pending controller activation.
    confirm: bool,
    /// Whether the player requested the previous screen.
    pub(crate) back: bool,
}

impl Navigation {
    /// Navigate the previous frame's layout. Only controls drawn again can activate.
    /// - `buttons` Sampled button mask.
    pub(crate) fn begin(&mut self, buttons: u8) {
        self.navigate(buttons, 0);
    }

    /// Navigate spatially or cycle through the layout in reading order.
    /// - `buttons` Direction and activation edges.
    /// - `tab` Signed Tab traversal step.
    pub(crate) fn navigate(&mut self, buttons: u8, tab: i32) {
        self.controls
            .sort_by_key(|r| (self.icons.contains(r), r.y as i32, r.x as i32));
        self.icons.clear();
        self.back = buttons & 16 != 0;
        self.confirm = buttons & 64 != 0 && !self.back;
        let current = self.focus.filter(|r| self.controls.contains(r));
        self.focus = match current {
            None => {
                self.confirm = false;
                self.controls.first().copied()
            }
            Some(from) if tab != 0 => {
                self.confirm = false;
                let index = self.controls.iter().position(|&r| r == from).unwrap() as i32;
                Some(self.controls[(index + tab).rem_euclid(self.controls.len() as i32) as usize])
            }
            Some(from) => {
                let distance = |r: &Rect| {
                    let dy = (r.y - from.y) as i32;
                    let dx = (r.center().x - from.center().x) as i32;
                    match buttons & 15 {
                        1 | 5 | 9 if dy < 0 => Some((-dy, dx.abs())),
                        2 | 6 | 10 if dy > 0 => Some((dy, dx.abs())),
                        4 if dy == 0 && dx < 0 => Some((-dx, 0)),
                        8 if dy == 0 && dx > 0 => Some((dx, 0)),
                        _ => None,
                    }
                };
                self.controls
                    .iter()
                    .copied()
                    .filter_map(|r| distance(&r).map(|d| (d, r)))
                    .min_by_key(|(d, _)| *d)
                    .map(|(_, r)| r)
                    .or(Some(from))
            }
        };
        self.controls.clear();
    }

    /// Defer an icon in the next traversal.
    /// - `bounds` Interactive icon bounds.
    pub(crate) fn defer(&mut self, bounds: Rect) {
        self.icons.push(bounds);
    }

    /// Register one enabled control and return its focus and activation states.
    /// - `bounds` Screen bounds of the control.
    /// - `click` Whether the pointer activated the control.
    /// Returns the focus and activation flags.
    pub(crate) fn control(&mut self, bounds: Rect, click: bool) -> (bool, bool) {
        self.controls.push(bounds);
        if click {
            self.focus = Some(bounds);
        }
        let focused = self.focus == Some(bounds);
        (focused, click || (focused && self.confirm))
    }
}

/// Editable connection setting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Field {
    /// Local network address.
    Lan,
    /// Relay endpoint.
    Relay,
    /// Invitation code.
    Code,
}

impl Field {
    /// A blank relay uses the default, but joining requires a destination.
    /// - `value` Current connection field text.
    /// Returns the missing destination prompt when a required field is empty.
    pub(crate) fn join_prompt(self, value: &str) -> Option<&'static str> {
        if !value.trim().is_empty() {
            return None;
        }
        match self {
            Self::Code => Some("Enter the room code"),
            Self::Lan => Some("Enter the host IP"),
            Self::Relay => None,
        }
    }

    /// Bound input length for the selected field.
    /// Returns the maximum field length.
    pub(crate) fn limit(self) -> usize {
        match self {
            Self::Lan => 64,
            Self::Relay => 160,
            Self::Code => 8,
        }
    }

    /// Append an allowed character within the field limit.
    /// - `c` Character to insert.
    /// - `value` Editable text.
    pub(crate) fn append(self, value: &mut String, c: char) {
        if value.len() < self.limit() && c.is_ascii_graphic() {
            value.push(c);
        }
    }
}

/// Detect a Deck or Steam gaming session without starting Steam on ordinary desktops.
/// - `env` Environment variable lookup.
/// Returns whether the environment identifies a Steam session.
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn steam_session(env: impl Fn(&str) -> Option<String>) -> bool {
    env("SteamDeck").as_deref() == Some("1")
        || env("STEAM_GAMEPADUI").as_deref() == Some("1")
        || env("GAMESCOPE_WAYLAND_DISPLAY").is_some()
        || env("XDG_CURRENT_DESKTOP").is_some_and(|s| s.contains("gamescope"))
}

/// The URI contains no user text. Steam may also be available without a URI handler.
/// - `run` Command launcher.
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn open_keyboard(mut run: impl FnMut(&str, &[&str]) -> bool) {
    /// Steam overlay keyboard request.
    const URI: &str = "steam://open/keyboard";
    if !run("xdg-open", &[URI]) {
        run("steam", &["-ifrunning", URI]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_keyboard_uses_the_uri_handler_then_falls_back_only_on_failure() {
        assert!(!steam_session(|_| None));
        assert!(steam_session(|k| (k == "SteamDeck").then(|| "1".into())));
        assert!(steam_session(
            |k| (k == "XDG_CURRENT_DESKTOP").then(|| "gamescope".into())
        ));
        for success in [true, false] {
            let mut calls = vec![];
            open_keyboard(|program, args| {
                calls.push(format!("{} {}", program, args.join(" ")));
                success
            });
            assert_eq!(calls[0], "xdg-open steam://open/keyboard");
            assert_eq!(calls.len(), if success { 1 } else { 2 });
            if !success {
                assert_eq!(calls[1], "steam -ifrunning steam://open/keyboard");
            }
        }
    }

    #[test]
    fn join_requires_the_selected_destination_only() {
        for empty in ["", "   "] {
            assert_eq!(Field::Code.join_prompt(empty), Some("Enter the room code"));
            assert_eq!(Field::Lan.join_prompt(empty), Some("Enter the host IP"));
            assert_eq!(Field::Relay.join_prompt(empty), None);
        }
        assert_eq!(Field::Code.join_prompt("ABC12345"), None);
        assert_eq!(Field::Lan.join_prompt("192.168.1.2:8788"), None);
    }

    #[test]
    fn tab_visits_icons_last_and_wraps_in_both_directions() {
        let mut nav = Navigation::default();
        let mut frame = |tab| {
            nav.navigate(0, tab);
            [52., 118., 532., 361.]
                .map(|y| {
                    let r = Rect::new(58., y, 36., 32.);
                    if y < 200. {
                        nav.defer(r);
                    }
                    nav.control(r, false).0
                })
                .iter()
                .position(|&focused| focused)
        };
        frame(0);
        assert_eq!(
            [0, 1, 1, 1, 1, -1].map(&mut frame),
            [3, 2, 0, 1, 3, 1].map(Some)
        );
    }

    #[test]
    fn navigate_tabs_and_join_fields_in_both_modes() {
        for online in [true, false] {
            let mut nav = Navigation::default();
            let mut frame = |buttons| {
                nav.begin(buttons);
                [
                    (58., 122., 190.),
                    (260., 122., 190.),
                    (58., 215., 814.),
                    (58., 275., 185.),
                    (58., 325., 185.),
                    (258., 325., 614.),
                ]
                .map(|(x, y, w)| {
                    if y == 215. && !online {
                        (false, false)
                    } else {
                        nav.control(Rect::new(x, y, w, 32.), false)
                    }
                })
            };
            frame(0);
            assert!(frame(0)[0].0);
            assert!(frame(8)[1].0);
            if online {
                assert!(frame(2)[2].0);
            }
            assert!(frame(2)[3].0);
            assert!(frame(2)[4].0);
            assert!(frame(8)[5].0);
            assert_eq!(
                frame(64).map(|r| r.1),
                [false, false, false, false, false, true]
            );
            assert!(frame(4)[4].0);
        }
    }

    #[test]
    fn results_navigation_skips_rematch_for_guests_and_b_never_confirms() {
        for host in [false, true] {
            let mut nav = Navigation::default();
            let mut frame = |pad| {
                nav.begin(pad);
                [257., 297., 337.].map(|y| {
                    (host || y != 297.) && nav.control(Rect::new(746., y, 198., 32.), false).1
                })
            };
            frame(0);
            frame(0);
            frame(2);
            assert_eq!(frame(64), [false, host, !host]);
            assert_eq!(frame(16 | 64), [false; 3]);
            frame(2);
            assert_eq!(frame(64), [false, false, true]);
        }
    }

    #[test]
    fn disappearing_lobby_choice_never_confirms_its_replacement() {
        let mut nav = Navigation::default();
        let house = Rect::new(58., 361., 152., 32.);
        let leave = Rect::new(58., 532., 144., 32.);
        nav.control(house, true);
        nav.control(leave, false);
        nav.begin(64);
        assert_eq!(nav.control(leave, false), (false, false));
        nav.begin(64);
        assert_eq!(nav.control(leave, false), (true, false));
        nav.begin(16);
        assert!(nav.back);
    }

    #[test]
    fn text_fields_keep_endpoint_punctuation_and_limit_room_codes() {
        for field in [Field::Lan, Field::Relay, Field::Code] {
            let mut text = String::new();
            for c in " wss://a:1/\n".chars() {
                field.append(&mut text, c);
            }
            assert_eq!(
                text,
                if field == Field::Code {
                    "wss://a:"
                } else {
                    "wss://a:1/"
                }
            );
        }
    }
}

/// Playback clock in half-milliseconds, preserving fractional ticks at every rate.
#[derive(Default)]
pub(crate) struct ReplayClock {
    /// Half-milliseconds carried over to the next frame.
    remainder: u64,
}
impl ReplayClock {
    /// Accumulate playback time at the selected speed.
    /// - `elapsed` Real milliseconds since the last update.
    /// - `step` Milliseconds per simulation tick.
    /// - `rate` Speed index from zero (half speed) to four (eightfold speed).
    /// Returns the number of whole ticks due.
    pub(crate) fn advance(&mut self, elapsed: u64, step: u64, rate: usize) -> u64 {
        let total = self
            .remainder
            .saturating_add(elapsed.saturating_mul([1, 2, 4, 8, 16][rate]));
        self.remainder = total % (step * 2);
        total / (step * 2)
    }
    /// Map a position on the replay bar to a tick.
    /// - `start` First available tick.
    /// - `end` Last available tick.
    /// - `fraction` Position clamped to the unit interval.
    /// Returns the nearest tick in the inclusive range.
    pub(crate) fn seek(start: u64, end: u64, fraction: f32) -> u64 {
        start
            .saturating_add(
                ((end - start) as f64 * f64::from(fraction.clamp(0., 1.))).round() as u64,
            )
            .min(end)
    }
    /// Format the replay time.
    /// - `seconds` Total elapsed seconds.
    /// Returns minutes and seconds separated by a colon.
    pub(crate) fn label(seconds: u64) -> String {
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
#[test]
fn replay_time_scales_and_seek_bounds() {
    for step in [16, 20] {
        for rate in 0..5 {
            let mut clock = ReplayClock::default();
            let ticks: u64 = (0..1000).map(|_| clock.advance(1, step, rate)).sum();
            assert_eq!(ticks, (1000 << rate) / (step * 2));
        }
    }
    assert_eq!(ReplayClock::seek(100, 200, -1.), 100);
    assert_eq!(ReplayClock::seek(100, 200, 0.5), 150);
    assert_eq!(ReplayClock::seek(100, 200, 2.), 200);
    assert_eq!(ReplayClock::seek(80, 80, 1.), 80);
    assert_eq!(ReplayClock::label(3607), "60:07");
}

/// Fractional world pixels retained between replay frames.
#[derive(Default)]
pub(crate) struct ReplayPan {
    /// Subpixel motion carried into the next frame.
    remainder: (f64, f64),
}

impl ReplayPan {
    /// Only an unclaimed pointer may scroll the map at its edges.
    ///
    /// - `view` Current battlefield projection.
    /// - `hover` Unclaimed pointer position.
    /// - `drag` Pointer displacement.
    /// - `keys` Keyboard scroll direction.
    /// - `seconds` Elapsed frame time.
    ///
    /// Returns whole world pixels to pan along each axis.
    pub(crate) fn delta(
        &mut self,
        view: openburseg::presentation::live::view::View,
        hover: Option<(f32, f32)>,
        drag: macroquad::prelude::Vec2,
        keys: (i32, i32),
        seconds: f64,
    ) -> (i32, i32) {
        use openburseg::presentation::live::{ScrollPolicy, HEIGHT, WIDTH};
        let cursor = hover.and_then(|(x, y)| {
            let point = (f64::from(x), f64::from(y));
            view.world(point)?;
            Some((
                ((point.0 - view.offset.0) / view.size.0 * WIDTH as f64) as i32,
                ((point.1 - view.offset.1) / view.size.1 * HEIGHT as f64) as i32,
            ))
        });
        let edge = ScrollPolicy::delta(cursor, (0, 0));
        let axis = |key: i32, scroll: i32, movement: f32, remainder: &mut f64| {
            let velocity = if key != 0 {
                f64::from(key) * view.size.1 / view.scale
            } else {
                // ScrollPolicy specifies world pixels per 50 Hz tick.
                f64::from(scroll) * 50.
            };
            let amount = *remainder + seconds * velocity - f64::from(movement) / view.scale;
            *remainder = amount.fract();
            amount.trunc() as i32
        };
        (
            axis(keys.0, edge.0, drag.x, &mut self.remainder.0),
            axis(keys.1, edge.1, drag.y, &mut self.remainder.1),
        )
    }
}

#[test]
fn replay_mouse_pan_respects_map_bounds_and_captured_input() {
    use macroquad::prelude::Vec2;
    use openburseg::presentation::live::view::View;
    let view = View::classic((1000., 672.), 2., false).unwrap();
    let mut pan = ReplayPan::default();
    let mut hover = |p| pan.delta(view, p, Vec2::ZERO, (0, 0), 0.02);
    assert_eq!(hover(Some((20., 0.))), (-7, -7));
    assert_eq!(hover(Some((979., 671.))), (7, 7));
    assert_eq!(hover(Some((500., 300.))), (0, 0));
    assert_eq!(hover(Some((19., 0.))), (0, 0));
    assert_eq!(hover(Some((500., 672.))), (0, 0));
    assert_eq!(hover(None), (0, 0));
    let mut drag = || pan.delta(view, None, Vec2::new(1., -1.), (0, 0), 0.02);
    assert_eq!(drag(), (0, 0));
    assert_eq!(drag(), (0, 0));
    assert_eq!(drag(), (-1, 1));
}
