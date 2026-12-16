//! Campaign result screens and the finale.

use super::*;

impl Host {
    /// Advance a campaign result screen or the finale and present it.
    ///
    /// - `frame_time` The wall-clock duration of this host frame in seconds.
    /// - `view` The logical game view and its projection into the host window.
    ///
    /// Returns the instruction for the next phase or for leaving the frame loop.
    pub(super) async fn step_results(&mut self, frame_time: f32, view: FrameView) -> FrameFlow {
        let FrameView {
            left, top, scale, ..
        } = view;
        if let Some(scene) = self.finale.as_mut() {
            self.clock.clear();
            self.finale_clock.add_frame(frame_time);
            self.finale_edges |= modal_buttons(true, view.mouse_inside);
            let held = modal_buttons(false, view.mouse_inside);
            while scene.phase != FinalePhase::ResetRequested && self.finale_clock.take_tick() {
                if let Err(e) = self.simulation.advance_finale(
                    &self.assets,
                    scene,
                    held | std::mem::take(&mut self.finale_edges),
                ) {
                    eprintln!("OpenBurseg finale: {e}");
                    return FrameFlow::Abort;
                }
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            let raster = match openburseg::presentation::campaign::finale(&self.assets, scene) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("OpenBurseg finale presentation: {e}");
                    return FrameFlow::Abort;
                }
            };
            self.texture
                .update_from_bytes(raster.width.into(), raster.height.into(), &raster.rgba);
            clear_background(BLACK);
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
            view.finish_frame(false).await;
            return FrameFlow::Next;
        }
        if let Some(result) = self.ending.as_mut() {
            if is_key_pressed(KeyCode::Escape) {
                return FrameFlow::Stop;
            }
            // Retain a single input edge until a logical display tick, and
            // never reuse the banner acknowledgement in a later screen.
            self.result_edges |= modal_buttons(true, view.mouse_inside);
            if matches!(
                result.phase,
                ResultPhase::Banner(_) | ResultPhase::Message(_)
            ) {
                self.result_edges |= u8::from(is_key_pressed(KeyCode::C)) << 5
                    | u8::from(is_key_pressed(KeyCode::Backspace)) << 4;
            }
            self.result_clock.add_frame(frame_time);
            while !matches!(result.phase, ResultPhase::Returned(_)) && self.result_clock.take_tick()
            {
                let mut next_frames = self.sprite_frames.clone();
                let pressed = std::mem::take(&mut self.result_edges);
                let mut statistics_buttons = 0;
                let ack = match &result.phase {
                    ResultPhase::Banner(_) => BannerState::acknowledged(pressed),
                    ResultPhase::Message(message) => {
                        // Text return restores the gameplay edge mask: B
                        // repeats while held, whereas Start/A/C are edges.
                        let b = message.awaiting_ack
                            && (modal_buttons(false, view.mouse_inside) & 0x10 != 0
                                || is_key_down(KeyCode::Backspace));
                        Key::from_buttons(pressed | (u8::from(b) << 4)) == Key::Accept
                    }
                    ResultPhase::Statistics(stats)
                        if stats.progress != StatisticsProgress::Returned =>
                    {
                        let held = modal_buttons(false, view.mouse_inside)
                            | u8::from(is_key_down(KeyCode::C)) << 5
                            | u8::from(is_key_down(KeyCode::Backspace)) << 4;
                        statistics_buttons = pressed | held;
                        statistics_buttons & 0xf0 != 0
                    }
                    _ => pressed & 0x70 != 0,
                };
                if let Err(e) = next_frames.step_ending(
                    &self.assets,
                    &mut self.simulation,
                    result,
                    self.camera,
                    ack,
                ) {
                    eprintln!("OpenBurseg campaign result: {e}");
                    return FrameFlow::Abort;
                }
                if statistics_buttons != 0
                    && matches!(&result.phase,
                        ResultPhase::Statistics(stats) if stats.progress == StatisticsProgress::Returned
                    )
                {
                    // Statistics does not poll again during its closing fade.
                    self.statistics_exit_buttons = statistics_buttons;
                }
                self.sprite_frames = next_frames;
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            if matches!(result.phase, ResultPhase::Returned(Transition::EnterFinale)) {
                match Finale::begin(
                    result.report.house,
                    Origin::Victory,
                    self.statistics_exit_buttons,
                ) {
                    Ok(scene) => self.finale = Some(scene),
                    Err(e) => {
                        eprintln!("OpenBurseg finale: {e}");
                        return FrameFlow::Abort;
                    }
                }
                self.ending = None;
                self.result_clock.clear();
                self.result_edges = 0;
                self.finale_clock.clear();
                self.finale_edges = 0;
                clear_background(BLACK);
                view.finish_frame(false).await;
                return FrameFlow::Next;
            }
            if matches!(result.phase, ResultPhase::Returned(Transition::Reload(_))) {
                match result.next_briefing(
                    &self.assets,
                    &mut self.simulation,
                    self.statistics_exit_buttons,
                ) {
                    Ok(flow) => self.briefing_flow = Some(flow),
                    Err(e) => {
                        eprintln!("OpenBurseg briefing: {e}");
                        return FrameFlow::Stop;
                    }
                }
                self.ending = None;
                self.result_clock.clear();
                self.result_edges = 0;
                self.pause_clock.clear();
                self.pause_edges = 0;
                view.finish_frame(false).await;
                return FrameFlow::Next;
            } else {
                if !matches!(result.phase, ResultPhase::Returned(_)) {
                    let frame = match result.banner_transition() {
                        Some(BannerTransition::BattlefieldFade { fade, .. }) => self
                            .sprite_frames
                            .raster(&self.assets)
                            .map(|raster| fade.blacken_published_raster(raster)),
                        _ if matches!(result.phase, ResultPhase::Ceremony(_)) => {
                            self.sprite_frames.raster(&self.assets)
                        }
                        _ => openburseg::presentation::campaign::result(&self.assets, result),
                    };
                    let raster = match frame {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("OpenBurseg campaign presentation: {e}");
                            return FrameFlow::Stop;
                        }
                    };
                    self.texture.update_from_bytes(
                        raster.width.into(),
                        raster.height.into(),
                        &raster.rgba,
                    );
                } // coverage-exclude: Both returned transitions go through their handoff branches and leave before rendering.
                clear_background(BLACK);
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
                let game_cursor = matches!(
                    result.banner_transition(),
                    Some(BannerTransition::BattlefieldFade { fade, .. }) if !fade.finished()
                ) && pointer::battlefield_cursor_visible(&self.assets, &self.sprite_frames);
                view.finish_frame(game_cursor).await;
                return FrameFlow::Next;
            }
        }
        FrameFlow::Proceed
    }
}
