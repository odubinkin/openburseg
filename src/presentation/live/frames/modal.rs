//! Mission frame preparation and publication during modal transitions.

use super::*;

impl MissionFrames {
    /// The ordinary nonproducer caller hides its secondary HUD before
    /// entering the panel. Preserve the last bar/portrait images and the
    /// already-published mission frame; the modal mosaic samples those images.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `producer` The facility producing or offering the selected item.
    pub fn begin_panel(&mut self, world: &World, producer: crate::world::BuildingId) {
        if world.building(producer).is_some_and(|b| {
            use crate::world::control::{panel_kind, PanelKind};
            b.kind.id() != 2 && panel_kind(b.kind.id()) == Some(PanelKind::Building)
        }) {
            self.history.hide_secondary_hud();
        }
    }

    /// Yard terrain orders clear the restriction indicator before reveal,
    /// independently of the later returned production transaction.
    pub fn hide_panel_restriction(&mut self) {
        self.history.hide_production_indicator();
    }

    /// A modal has an independent retained list. Re-entering the battlefield
    /// must seed fresh snapshots rather than publish a stale modal-era frame.
    pub fn resume_after_modal(&mut self) {
        self.history.resume_after_modal();
        if let Some(coverage) = &mut self.terrain_coverage {
            coverage.clear_direct_paints();
        }
        self.prepared = None;
        self.published = None;
        self.images = None;
        self.radar_anchor = None;
        self.cursor_request = None;
        self.placement_return = false;
        self.reload_cursor = true;
        self.panel_reveal = false;
    }

    /// Production return reveals the retained mission HUD before the
    /// suspended input tail refreshes its selected-object images.
    pub fn resume_after_panel(&mut self) {
        let cursor_request = self.cursor_request;
        self.resume_after_modal();
        self.cursor_request = cursor_request;
        self.panel_reveal = true;
    }


    /// Prepare the next live list and clock FIELD feedback on each visited
    /// body before the actor pass services its gameplay duration.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `control` The player's selection and input state.
    /// - `navigation` The current cursor and navigation state.
    /// - `credits` The current credit amount.
    /// - `tick` The logical tick at which to perform the operation.
    pub fn prepare_observed_battlefield(
        &mut self, assets: &GameAssets, world: &mut World, camera: Camera, control: &Control,
        navigation: &Navigation, credits: u32, tick: u32,
    ) {
        world.camera_effects.observe_origin((camera.x, camera.y));
        let mut visited = Vec::new();
        self.prepare(assets, world, camera, control, navigation.point(), credits,
            None, navigation.relative_grid(), tick, Some(&mut visited));
        world.advance_visited_field_effects(&visited);
    }

    /// Restore the battlefield while its gameplay callback continues to
    /// visit FIELD pulses and the actor pass stays suspended. Keep the last
    /// published raster until the final restoration observation.
    ///
    /// - `loading` The loading to update.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `controller_directions` The controller directions, if supplied.
    ///
    /// Returns whether the return loading test or action succeeded.
    pub fn observe_return_loading(
        &mut self,
        loading: &mut MissionReturnLoading,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        controller_directions: Option<[u8; 2]>,
    ) -> bool {
        let restore_images = controller_directions.is_some() && loading.mission_assets_starting();
        let before = simulation.display_tick();
        let done = loading.observe(simulation);
        if simulation.display_tick() != before && !simulation.first_callback_pending() {
            if restore_images {
                if loading.settings() {
                    self.cursor_state.force_reload(assets, simulation.world().mission.house);
                }
                self.images = None;
            }
            // Service both pending cursor transfers before preparing the next list.
            let secondary_accepted = self.cursor_state.advance();
            let mode = self.navigation_mode(assets, simulation.world(), control, *camera, navigation);
            let displacement = simulation.world().camera_effects.remaining()
                .and_then(|_| simulation.camera_displacement(
                    (camera.x, camera.y), controller_directions.is_some_and(|held| held[1] != 0),
                ));
            if let Some(directions) = controller_directions.filter(|_| displacement.is_none()) {
                navigation.step_reveal(camera, simulation.world().map.region, mode, directions);
            } else {
                navigation.move_without_poll(camera, mode, displacement);
            }
            simulation.project_mission_reveal(|world, credits, tick| {
                if secondary_accepted {
                    world.release_selection_marker_motion();
                }
                if done && controller_directions.is_some() {
                    // Re-enable exposes the list and scroll accepted on
                    // the final hidden callback, before its new camera step.
                    self.publish_snapshot(assets, world, credits, false);
                }
                self.prepare_observed_battlefield(
                    assets, world, *camera, control, navigation, credits, tick,
                );
            });
        }
        done
    }

    /// The gameplay callback can move the camera during panel fades while
    /// input and actors are suspended. Publish the old list and prepare
    /// the next list against the updated camera, as on an ordinary tick.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `directions` The directions used by this operation.
    pub fn project_panel_reveal(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        directions: [u8; 2],
    ) {
        self.project_modal_gameplay(assets, simulation, control, camera, navigation, directions, false, None);
    }

    /// Settings retains the interrupted gameplay callback during its fades.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `directions` The directions used by this operation.
    pub fn project_settings_battlefield(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        directions: [u8; 2],
    ) {
        self.project_modal_gameplay(assets, simulation, control, camera, navigation, directions, true, None);
    }

    /// Advance a live menu observation. Password accepts old images during
    /// the cursor wait; Settings accepts them before its separate clear wait.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `menu` The menu to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting `Outcome`, or an error if the operation cannot complete.
    pub fn step_pause(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation, menu: &mut PauseMenu, held: u8,
    ) -> Result<Outcome> {
        self.step_pause_with_pointer(assets, simulation, menu, held, None)
    }

    /// Advance a live menu observation with a pointer event from the host.
    /// - `assets` The loaded game assets.
    /// - `simulation` The simulation to update.
    /// - `menu` The menu to update.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The new pointer position in logical screen coordinates.
    /// Returns the menu outcome or an error from the pause callback.
    pub fn step_pause_with_pointer(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation, menu: &mut PauseMenu,
        held: u8, pointer: Option<(i32, i32)>,
    ) -> Result<Outcome> {
        if menu.settings_clear_pending() && self.accept_blanked_images(assets) {
            simulation.pause_interrupt();
            return Ok(Outcome::Active);
        }
        if menu.password_cursor_upload_pending() {
            simulation.project_mission_reveal(|world, credits, _| {
                self.accept_observed_writes(assets, world, credits, true);
            });
        }
        menu.step_with_pointer(assets, simulation, held, pointer)
    }

    /// The live callback between Password and Settings updates navigation
    /// and the held state inherited by the next menu.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `menu` The menu to update.
    /// - `directions` The directions used by this operation.
    /// - `held_actions` The held actions used by this operation.
    pub fn project_password_battlefield(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        menu: &mut PauseMenu,
        directions: [u8; 2],
        held_actions: u8,
    ) {
        if let Some(held) = self.project_modal_gameplay(
            assets, simulation, control, camera, navigation, directions, true, Some(held_actions),
        ) {
            menu.record_battlefield_poll(held);
        }
    }

    /// Project the modal gameplay.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `directions` The directions used by this operation.
    /// - `settings` Whether settings applies to this operation.
    /// - `password_actions` The password actions, if supplied.
    ///
    /// Returns the modal gameplay if it is available.
    pub(super) fn project_modal_gameplay(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        directions: [u8; 2],
        settings: bool,
        password_actions: Option<u8>,
    ) -> Option<u8> {
        if simulation.first_callback_pending() {
            return None;
        }
        let mode = self.navigation_mode(assets, simulation.world(), control, *camera, navigation);
        let displacement = simulation.camera_displacement(
            (camera.x, camera.y), directions[1] != 0,
        );
        let held = if displacement.is_some() {
            navigation.move_without_poll(camera, mode, displacement);
            None
        } else {
            let region = simulation.world().map.region;
            if let Some(actions) = password_actions {
                navigation.step_password_battlefield(camera, region, mode, directions, actions)
            } else {
                navigation.step_reveal(camera, region, mode, directions);
                None
            }
        };
        simulation.project_mission_reveal(|world, credits, tick| {
            if settings {
                self.observe_suspended_battlefield(assets, world, credits);
            } else {
                self.observe_battlefield(assets, world, credits);
            }
            self.prepare_observed_battlefield(assets, world, *camera, control, navigation, credits, tick);
        });
        held
    }

    /// Settings fades the accepted battlefield while its gameplay callback
    /// is still running. After blanking, the old image queue drains before
    /// any observation can count toward loading the menu.
    ///
    /// - `fade` The fade to update.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `directions` The directions used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
    pub fn observe_settings_fade(
        &mut self,
        fade: &mut RasterFade,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        directions: [u8; 2],
    ) -> Result<bool> {
        let live = !fade.finished();
        let loading = self.advance_settings_fade(fade, assets, simulation, control, camera, navigation, directions);
        if live {
            fade.replace_frame(self.raster(assets)?);
        }
        Ok(loading)
    }

    /// Process a Settings observation without rasterizing its intermediate surface.
    ///
    /// - `fade` The fade to update.
    /// - `assets` The loaded game resources.
    /// - `simulation` The suspended mission.
    /// - `control` Current mission selection and controls.
    /// - `camera` The battlefield camera.
    /// - `navigation` The battlefield navigation state.
    /// - `directions` The sampled directional input masks.
    ///
    /// Returns whether the menu is ready to start loading.
    pub fn advance_settings_fade(
        &mut self,
        fade: &mut RasterFade,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &Control,
        camera: &mut Camera,
        navigation: &mut Navigation,
        directions: [u8; 2],
    ) -> bool {
        let live = !fade.finished();
        let draining = !live && self.accept_blanked_images(assets);
        let loading = fade.observe_settings_entry(simulation, true);
        if live {
            self.project_settings_battlefield(assets, simulation, control, camera, navigation, directions);
        }
        loading && !draining
    }

    /// A pending battlefield batch consumes a hidden wait before the panel clear.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the panel clear wait test or action succeeded.
    pub fn observe_panel_clear_wait(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation,
    ) -> bool {
        if !self.accept_blanked_images(assets) {
            return false;
        }
        simulation.panel_transition_tick();
        true
    }

    /// Accept the blanked images.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns whether the blanked images test or action succeeded.
    pub(super) fn accept_blanked_images(&mut self, assets: &GameAssets) -> bool {
        self.images.as_mut().is_some_and(|images| images.accept(assets, &mut self.cursor_state, true))
    }
}
