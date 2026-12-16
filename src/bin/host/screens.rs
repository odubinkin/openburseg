//! Settings, house selection, and campaign briefing screens.

use super::*;

impl Host {
    /// Advance the active pause or campaign selection screen and present it.
    ///
    /// - `frame_time` The wall-clock duration of this host frame in seconds.
    /// - `view` The logical game view and its projection into the host window.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the instruction for the next phase or for leaving the frame loop.
    pub(super) async fn step_screens(
        &mut self,
        frame_time: f32,
        view: FrameView,
        held: u8,
    ) -> FrameFlow {
        let FrameView {
            left, top, scale, ..
        } = view;
        if let Some((fade, opening_buttons, assets_left)) = self.settings_fade.as_mut() {
            self.clock.clear();
            self.pause_clock.add_frame(frame_time);
            let mut ready = false;
            let mut refresh_picture = false;
            while self.pause_clock.take_tick() {
                refresh_picture |= !fade.finished();
                let loading = self.sprite_frames.advance_settings_fade(
                    fade,
                    &self.assets,
                    &mut self.simulation,
                    &self.control,
                    &mut self.camera,
                    &mut self.navigation,
                    [
                        gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D]),
                        gameplay_directions([
                            KeyCode::Up,
                            KeyCode::Down,
                            KeyCode::Left,
                            KeyCode::Right,
                        ]),
                    ],
                );
                if loading {
                    if *assets_left == 0 {
                        ready = true;
                        break;
                    }
                    *assets_left -= 1;
                }
            }
            if refresh_picture {
                match self.sprite_frames.raster(&self.assets) {
                    Ok(raster) => fade.replace_frame(raster),
                    Err(e) => {
                        eprintln!("OpenBurseg Settings fade: {e}");
                        return FrameFlow::Abort;
                    }
                }
            }
            let raster = fade.raster();
            let game_cursor = !fade.finished()
                && pointer::battlefield_cursor_visible(&self.assets, &self.sprite_frames);
            if ready {
                self.settings_opening =
                    Some(PauseOpening::new(&self.assets, *opening_buttons, false));
                self.settings_fade = None;
                self.pause_clock.clear();
            }
            present_live(&self.texture, &raster, left, top, scale);
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            view.finish_frame(game_cursor).await;
            return FrameFlow::Next;
        }
        if let Some(opening) = self.settings_opening.as_mut() {
            self.pause_clock.add_frame(frame_time);
            let mut ready = false;
            while self.pause_clock.take_tick() {
                if opening.observe(&mut self.simulation) {
                    ready = true;
                    break;
                }
            }
            let raster = match openburseg::presentation::pause::pause(
                &self.assets,
                opening.menu(),
                &self.simulation,
            ) {
                Ok(raster) => raster,
                Err(e) => {
                    eprintln!("OpenBurseg settings: {e}");
                    return FrameFlow::Stop;
                }
            };
            if ready {
                self.pause_menu = self
                    .settings_opening
                    .take()
                    .unwrap()
                    .finish(&self.assets, &mut self.simulation);
                if let Some(menu) = &mut self.pause_menu { menu.saves = saves::entries(); }
                self.pause_clock.clear();
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            present_live(&self.texture, &raster, left, top, scale);
            view.finish_frame(false).await;
            return FrameFlow::Next;
        }
        #[cfg(not(test))]
        if self.pause_menu.as_ref().is_some_and(|m|m.screen==openburseg::pause::Screen::Options&&!m.revealing_mission())
            && self.renderer.settings(view.window_mouse,held) {
            self.pause_edges=0;
            self.pause_clock.clear();
            self.pending_mouse=None;
            view.finish_frame(false).await;
            return FrameFlow::Next;
        }
        if self.pause_menu.is_some() || self.house_chooser.is_some() || self.briefing_flow.is_some()
        {
            // Pause and campaign selection own display ticks, not mission ticks.
            self.clock.clear();
            self.pause_clock.add_frame(frame_time);
            self.menu_pointer.observe(view);
            let password = self.pause_menu.as_ref()
                .is_some_and(|menu| menu.screen == openburseg::pause::Screen::Password);
            let held = if password { menu_buttons(false, view.mouse_inside, true) } else { held };
            self.pause_edges |= menu_buttons(true, view.mouse_inside, password);
            if let Some(menu) = self.pause_menu.as_mut().filter(|_| password) {
                password_text(&self.assets, &mut self.simulation, menu);
            }
            if self
                .pause_menu
                .as_ref()
                .is_some_and(PauseMenu::password_gameplay_wait)
            {
                self.pause_edges |= gameplay_actions(true);
            }
            let mut reload = None;
            let mut resumed = false;
            // A screen transition discards ticks left in this render frame.
            while self.pause_clock.take_tick() {
                let buttons = held | std::mem::take(&mut self.pause_edges);
                let pointer = self.menu_pointer.take();
                if let Some(menu) = self.pause_menu.as_mut() {
                    let revealing = menu.revealing_mission();
                    let password_gameplay = menu.password_gameplay_wait();
                    let outcome = self.sprite_frames.step_pause_with_pointer(
                        &self.assets,
                        &mut self.simulation,
                        menu,
                        buttons,
                        pointer,
                    );
                    if (revealing || password_gameplay) && outcome.is_ok() {
                        let directions = [
                            gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D]),
                            gameplay_directions([
                                KeyCode::Up,
                                KeyCode::Down,
                                KeyCode::Left,
                                KeyCode::Right,
                            ]),
                        ];
                        if password_gameplay {
                            self.sprite_frames.project_password_battlefield(
                                &self.assets,
                                &mut self.simulation,
                                &self.control,
                                &mut self.camera,
                                &mut self.navigation,
                                menu,
                                directions,
                                (buttons | gameplay_actions(false)) & 0xf0,
                            );
                        } else {
                            self.sprite_frames.project_settings_battlefield(
                                &self.assets,
                                &mut self.simulation,
                                &self.control,
                                &mut self.camera,
                                &mut self.navigation,
                                directions,
                            );
                        }
                    }
                    match outcome {
                        Ok(PauseOutcome::Active) => {
                            if !password_gameplay && menu.password_gameplay_wait() {
                                let held = menu.last_polled_buttons();
                                if menu.password_opening_gameplay() {
                                    self.navigation.reset_buttons(held);
                                } else {
                                    self.navigation.sync_held_buttons(held);
                                }
                            }
                            if !revealing && menu.revealing_mission() {
                                self.restore_battlefield(panel_transition::MenuReturn::Settings);
                                self.pause_clock.clear();
                                self.pause_edges = 0;
                                break;
                            }
                        }
                        Ok(PauseOutcome::Exit) => {
                            exit_game();
                            return FrameFlow::Stop;
                        }
                        Ok(PauseOutcome::Save) => self.save_game(),
                        Ok(PauseOutcome::Load(id)) => {
                            if let Some(snapshot) = saves::load(&self.assets, id) {
                                if self.restore(snapshot) { resumed = true; break; }
                            }
                            self.pause_menu.as_mut().unwrap().message = Some("LOAD FAILED");
                        }
                        Ok(PauseOutcome::Resume) => {
                            self.sprite_frames.refresh_cursor(
                                &self.assets,
                                self.simulation.world(),
                                self.camera,
                                &self.control,
                                &self.navigation,
                            );
                            self.halted |= finish_input_pass(
                                &self.assets,
                                &mut self.simulation,
                                &mut self.control,
                                &mut self.sprite_frames,
                                self.camera,
                                &mut self.navigation,
                                &mut self.tick,
                                false,
                            );
                            self.pause_menu = None;
                            resumed = true;
                            break;
                        }
                        Ok(PauseOutcome::Reload { house, stage }) => {
                            if let Err(e) = self
                                .simulation
                                .leave_control_mode(&self.assets, &mut self.control)
                            { // coverage-exclude-start: Settings runs between actor passes and retains a live selection until the validated campaign reload.
                                eprintln!("OpenBurseg reload: {e}");
                                return FrameFlow::Abort;
                                // coverage-exclude-end
                            }
                            let retained_buttons = menu.last_polled_buttons();
                            self.pause_menu = None;
                            match BriefingFlow::begin_from_settings(
                                &self.assets,
                                &mut self.simulation,
                                house,
                                stage,
                                retained_buttons,
                            ) {
                                Ok(flow) => self.briefing_flow = Some(flow),
                                // coverage-exclude-start: Reload uses a validated campaign or password destination; loaded briefing records, owner modes and phrases are complete for it.
                                Err(e) => {
                                    eprintln!("OpenBurseg briefing: {e}");
                                    return FrameFlow::Abort;
                                }
                                // coverage-exclude-end
                            }
                            self.pause_clock.clear();
                            break;
                        }
                        Ok(PauseOutcome::EnterFinale) => {
                            if let Err(e) = self
                                .simulation
                                .leave_control_mode(&self.assets, &mut self.control)
                            { // coverage-exclude-start: Settings runs between actor passes and retains a live selection until the validated password handoff.
                                eprintln!("OpenBurseg finale: {e}");
                                return FrameFlow::Abort;
                                // coverage-exclude-end
                            }
                            match Finale::begin(
                                self.simulation.world().mission.house,
                                Origin::Password,
                                menu.last_polled_buttons(),
                            ) {
                                Ok(scene) => self.finale = Some(scene),
                                // coverage-exclude-start: Finale::begin only rejects nonplayable houses, which mission loading rejects before Settings can open.
                                Err(e) => {
                                    eprintln!("OpenBurseg finale: {e}");
                                    return FrameFlow::Abort;
                                }
                                // coverage-exclude-end
                            }
                            self.pause_menu = None;
                            self.pause_clock.clear();
                            break;
                        }
                        Ok(PauseOutcome::ChooseHouse) => {
                            self.pause_menu = None;
                            let mut chooser = HouseChooser::begin_from_mission(buttons);
                            chooser.x = self.house_cursor_x;
                            self.house_chooser = Some(chooser);
                            self.pause_clock.clear();
                            break;
                        }
                        Err(e) => {
                            eprintln!("OpenBurseg pause: {e}");
                            return FrameFlow::Abort;
                        }
                    }
                } else if let Some(chooser) = self.house_chooser.as_mut() {
                    if let Some(house) = chooser.step_with_pointer(
                        &self.assets, &mut self.simulation, buttons, pointer,
                    ) {
                        self.house_cursor_x = chooser.x;
                        match BriefingFlow::begin_after_chooser(
                            &self.assets,
                            &mut self.simulation,
                            house,
                            chooser,
                            buttons,
                        ) {
                            Ok(flow) => self.briefing_flow = Some(flow),
                            Err(e) => {
                                eprintln!("OpenBurseg introduction: {e}");
                                return FrameFlow::Abort;
                            }
                        }
                        self.house_chooser = None;
                        self.pause_clock.clear();
                        break;
                    }
                } else if let Some(flow) = self.briefing_flow.as_mut() {
                    let gameplay = flow.retains_gameplay_callback();
                    let outcome = flow.step_with_pointer(
                        &self.assets, &mut self.simulation, buttons, pointer,
                    );
                    if gameplay && outcome.is_ok() {
                        self.sprite_frames.project_settings_battlefield(
                            &self.assets,
                            &mut self.simulation,
                            &self.control,
                            &mut self.camera,
                            &mut self.navigation,
                            [
                                gameplay_directions([
                                    KeyCode::W,
                                    KeyCode::S,
                                    KeyCode::A,
                                    KeyCode::D,
                                ]),
                                gameplay_directions([
                                    KeyCode::Up,
                                    KeyCode::Down,
                                    KeyCode::Left,
                                    KeyCode::Right,
                                ]),
                            ],
                        );
                    }
                    match outcome {
                        Ok(BriefingOutcome::Active) => {}
                        Ok(BriefingOutcome::BeginMission { house, stage }) => {
                            reload = Some((house, stage, flow.mission_entry_input()));
                            break;
                        }
                        Ok(BriefingOutcome::ChooseHouse) => {
                            self.briefing_flow = None;
                            let mut chooser = HouseChooser::begin(buttons, None);
                            chooser.x = self.house_cursor_x;
                            self.house_chooser = Some(chooser);
                            self.pause_clock.clear();
                            break;
                        }
                        Err(e) => {
                            eprintln!("OpenBurseg briefing: {e}");
                            return FrameFlow::Abort;
                        }
                    }
                } // coverage-exclude: The tick loop starts with a screen, and removing the active screen breaks the loop before another poll.
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            if self.finale.is_some() {
                self.finale_clock.clear();
                self.finale_edges = 0;
                self.pause_edges = 0;
                clear_background(BLACK);
                view.finish_frame(false).await;
                return FrameFlow::Next;
            }
            if let Some((house, stage, entry_input)) = reload {
                let previous_pointer = if self.cold_entry {
                    (0, 0)
                } else {
                    self.navigation.point()
                };
                let previous_camera = self.camera;
                match self.simulation.reload_scenario(&self.assets, house, stage) {
                    Ok(next) => self.simulation = next,
                    Err(e) => {
                        eprintln!("OpenBurseg reload: {e}");
                        return FrameFlow::Stop;
                    }
                }
                self.control = Control::for_mission(self.simulation.world());
                self.camera = Camera::new(self.simulation.world());
                let pointer = self.camera.initial_cursor(self.simulation.world());
                self.navigation = if self.cold_entry {
                    Navigation::cold_after_briefing(pointer, entry_input)
                } else {
                    self.navigation
                        .reload_after_briefing(pointer, previous_camera, entry_input)
                };
                self.sprite_frames = if self.cold_entry {
                    live::MissionFrames::default()
                } else {
                    self.sprite_frames.reload_mission()
                };
                self.gameplay_edges = 0;
                self.pending_mouse = None;
                self.tick = 0;
                self.halted = false;
                self.selection = 0;
                self.panel_was_open = false;
                self.panel_clock.clear();
                self.modal_projection = None;
                self.ordinary_panel = None;
                self.ending = None;
                self.result_clock.clear();
                self.result_edges = 0;
                self.pause_menu = None;
                self.house_chooser = None;
                self.briefing_flow = None;
                self.mission_entry =
                    Some(MissionEntry::after_briefing(&self.assets, self.cold_entry));
                self.entry_clock.clear();
                self.sprite_frames.seed_mission_entry(
                    &self.assets,
                    self.simulation.world(),
                    self.camera,
                    &self.navigation,
                    previous_pointer,
                    self.simulation.credit().glyphs(),
                    self.simulation.display_tick(),
                );
                resumed = true;
            }
            let mut game_cursor = false;
            let frame = if let Some(menu) = self
                .pause_menu
                .as_ref()
                .filter(|menu| !menu.revealing_mission())
            {
                openburseg::presentation::pause::pause(&self.assets, menu, &self.simulation)
            } else if let Some(chooser) = &self.house_chooser {
                openburseg::presentation::pause::house_choice(&self.assets, chooser)
            } else if let Some(flow) = &self.briefing_flow {
                openburseg::presentation::briefing::briefing(&self.assets, flow)
            } else {
                let battlefield = self.sprite_frames.battlefield(
                    &self.assets,
                    self.simulation.world(),
                    self.camera,
                    &self.control,
                    &self.navigation,
                    self.simulation.credit().glyphs(),
                    self.simulation.display_tick(),
                );
                game_cursor = pointer::battlefield_cursor_visible(&self.assets, &self.sprite_frames);
                battlefield
            };
            match frame {
                Ok(raster) => {
                    self.texture.update_from_bytes(
                        raster.width.into(),
                        raster.height.into(),
                        &raster.rgba,
                    );
                    if self.pause_menu.is_none()
                        && self.house_chooser.is_none()
                        && self.briefing_flow.is_none()
                    {
                        self.last_live = raster;
                        self.last_palette = self.assets.battlefield.atlas.palette;
                        self.shown_panel = None;
                    }
                }
                Err(e) => {
                    eprintln!("OpenBurseg modal presentation: {e}");
                    return FrameFlow::Stop;
                }
            }
            if resumed {
                self.pause_clock.clear();
                self.pause_edges = 0;
                self.gameplay_edges = 0;
                self.pending_mouse = None;
                self.navigation
                    .reset_buttons(gameplay_actions(false) | (held & 128));
            }
            clear_background(BLACK);
            if self
                .mission_entry
                .as_ref()
                .is_some_and(MissionEntry::loading)
            {
                view.finish_frame(false).await;
                return FrameFlow::Next;
            }
            draw_texture_ex(
                &self.texture,
                left,
                top,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(WIDTH as f32 * scale, HEIGHT as f32 * scale)),
                    ..Default::default()
                },
            );
            #[cfg(not(test))]
            if self.pause_menu.as_ref().is_some_and(|m|m.screen==openburseg::pause::Screen::Options&&!m.revealing_mission()){
                self.renderer.shortcut();
            }
            view.finish_frame(game_cursor).await;
            return FrameFlow::Next;
        }
        FrameFlow::Proceed
    }
}
