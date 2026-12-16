//! Selection, navigation and dispatch for the pause and startup settings.
use super::*;

impl PauseMenu {
    /// Returns the shared cursor and label positions for settings pages.
    /// - `_assets` Settings resource context.
    pub(crate) fn option_rows(_assets: &GameAssets) -> [i16; 9] {
        std::array::from_fn(|i| 36 + i as i16 * 16)
    }

    /// Records per page, reserving three rows for navigation.
    pub(crate) const PAGE_SIZE: usize = 6;

    /// Returns the number of save pages.
    pub(crate) fn pages(&self) -> usize {
        self.saves.len().div_ceil(Self::PAGE_SIZE)
    }

    /// Returns the selectable rows in cursor order.
    pub(crate) fn items(&self) -> &'static [Item] {
        use Item::*;
        if let Some(page) = self.load_page {
            let count = (self.saves.len() - page * Self::PAGE_SIZE).min(Self::PAGE_SIZE);
            let rows: &'static [Item] = if self.pages() > 1 {
                &[
                    Slot,
                    Slot,
                    Slot,
                    Slot,
                    Slot,
                    Slot,
                    NextPage,
                    PreviousPage,
                    Back,
                ]
            } else {
                &[Slot, Slot, Slot, Slot, Slot, Slot, Back]
            };
            &rows[Self::PAGE_SIZE - count..]
        } else if self.sound_menu {
            &[Music, Effects, MusicTest, EffectTest, Mix, Back]
        } else if self.startup {
            &[Sound, Radar, Load, Password]
        } else {
            &[Sound, Radar, Save, Load, Password, Restart, House, Exit]
        }
    }

    /// Open a settings page and reset the cursor.
    /// - `load` Save list page or none.
    /// - `sound` Show audio controls.
    fn switch_page(&mut self, sound: bool, load: Option<usize>) {
        self.load_page = load;
        self.sound_menu = sound;
        self.option = 0;
        self.highlighted = 0;
        self.cursor_y = 36;
        self.option_motion = 0;
        self.message = None;
    }

    /// Choose the option.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns the option if it is available.
    fn choose_option(&mut self, assets: &GameAssets, key: Key) -> Option<u8> {
        if self.option_motion != 0 {
            return None;
        }
        let last = self.items().len() as u8 - 1;
        let rows = Self::option_rows(assets);
        match key {
            Key::Up if self.option == 0 => {
                self.option = last;
                self.cursor_y = rows[usize::from(last)];
            }
            Key::Down if self.option == last => {
                self.option = 0;
                self.cursor_y = 36;
            }
            Key::Up => {
                self.option -= 1;
                self.option_motion = rows[usize::from(self.option)] - self.cursor_y;
            }
            Key::Down => {
                self.option += 1;
                self.option_motion = rows[usize::from(self.option)] - self.cursor_y;
            }
            _ => return Some(self.option),
        }
        None
    }
    /// Step the options.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns the options.
    pub(super) fn step_options(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        key: Key,
    ) -> Outcome {
        if let Some(index) = self.choose_option(assets, key) {
            if index != self.highlighted {
                self.feedback(assets, simulation, 25);
                self.highlighted = index;
            }
            let confirm = key == Key::Accept;
            let toggle = confirm || matches!(key, Key::Left | Key::Right);
            let mut preferences = simulation.sound_preferences();
            use Item::*;
            let item = self.items()[usize::from(index)];
            if key != Key::Idle {
                self.message = None;
            }
            if (self.sound_menu || self.load_page.is_some())
                && (key == Key::Start || (item == Back && confirm))
            {
                self.stop_preview(assets, simulation);
                self.switch_page(false, None);
                return Outcome::Active;
            }
            if let Some(page) = self.load_page {
                if matches!(key, Key::Left | Key::Right)
                    || (confirm && matches!(item, NextPage | PreviousPage))
                {
                    let pages = self.pages();
                    let forward = key == Key::Right || (confirm && item == NextPage);
                    let next = if forward { page + 1 } else { page + pages - 1 };
                    self.switch_page(false, Some(next % pages));
                    return Outcome::Active;
                }
                if confirm && item == Slot {
                    return Outcome::Load(
                        self.saves[page * Self::PAGE_SIZE + usize::from(index)].millis,
                    );
                }
            }
            match item {
                Sound if confirm => self.switch_page(true, None),
                Exit if confirm => return Outcome::Exit,
                Save if confirm => return Outcome::Save,
                Load if confirm => {
                    if self.saves.is_empty() {
                        self.message = Some("NO SAVED GAMES");
                    } else {
                        self.switch_page(false, Some(0));
                    }
                }
                Music if toggle => {
                    self.feedback(assets, simulation, 40);
                    preferences.music = !preferences.music;
                    simulation.pause_preferences(preferences);
                    if !preferences.music {
                        self.stop_preview(assets, simulation);
                    }
                }
                Effects if toggle => {
                    self.feedback(assets, simulation, 40);
                    preferences.effects = !preferences.effects;
                    simulation.pause_preferences(preferences);
                }
                Radar if toggle => {
                    simulation.toggle_pause_radar(assets);
                    self.feedback(assets, simulation, 40);
                }
                MusicTest | EffectTest if matches!(key, Key::Left | Key::Right) => {
                    let (value, count) = if item == MusicTest {
                        (
                            &mut self.music_index,
                            assets.audio.maps.music_previews.len(),
                        )
                    } else {
                        (
                            &mut self.effect_index,
                            assets.audio.maps.effect_previews.len(),
                        )
                    };
                    *value = if key == Key::Left {
                        (*value + count - 1) % count
                    } else {
                        (*value + 1) % count
                    };
                    self.feedback(assets, simulation, 40);
                }
                MusicTest if confirm => {
                    if let Some(old) = self.feedback.take() {
                        simulation.pause_cue(assets, Cue::Stop(old));
                    }
                    if preferences.music {
                        simulation.pause_cue(assets, Cue::Stop(self.preview.unwrap_or(255)));
                        let sequence = assets.audio.maps.music_previews[self.music_index].sequence;
                        self.preview = Some(sequence);
                        simulation.pause_cue(assets, Cue::DirectUngated(sequence));
                    }
                }
                EffectTest if confirm => {
                    self.stop_preview(assets, simulation);
                    let sequence = assets.audio.maps.effect_previews[self.effect_index].sequence;
                    self.feedback = Some(sequence);
                    simulation.pause_cue(assets, Cue::Direct(sequence));
                }
                Mix if toggle => {
                    // Keep comparisons free of confirmation sounds and channel stealing.
                    preferences.mode = preferences.mode.cycle(key == Key::Left);
                    simulation.pause_preferences(preferences);
                }
                Password if confirm => {
                    self.feedback(assets, simulation, 40);
                    self.stop_preview(assets, simulation);
                    let mut shadow = settings_colors(assets);
                    shadow[..33].copy_from_slice(&self.colors[..33]);
                    self.password_opening = Some(PasswordOpening::Outgoing(PaletteFade::new(
                        shadow,
                        [0; 64],
                        self.fade_delay(),
                    )));
                    return Outcome::Active;
                }
                Restart | House if confirm => {
                    self.feedback(assets, simulation, 40);
                    // The original waits on the Settings image before
                    // dimming its palette and preparing the question.
                    self.confirmation_wait = Some(ConfirmationWait::Open(if item == Restart {
                        Confirmation::Restart
                    } else {
                        Confirmation::AnotherHouse
                    }));
                    return Outcome::Active;
                }
                _ => {}
            }
        }
        self.scroll_tick();
        self.options_tick();
        if key == Key::Start {
            Outcome::Resume
        } else {
            Outcome::Active
        }
    }
}
