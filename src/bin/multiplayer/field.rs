//! Draw the multiplayer battlefield and translate local controls into actions.
use super::*;
use net::{Handle, PlayerWorldView, BUILDING, DRAW, UNIT};
use openburseg::{
    mission::Cell,
    presentation::live::{network::LocalView, MissionFrames},
};

/// Action requested by the battlefield UI during one frame.
pub enum Event {
    /// Send an order for the selected actors.
    Issue(Vec<Handle>, Intent),
    /// Request a fresh replicated view.
    Refresh,
    /// Leave the current match or playback.
    Leave,
    /// Save the available replay.
    Save,
    /// Request a rematch.
    Rematch,
    /// Continue without emitting an action.
    None,
}
/// Local state and resources for the battlefield interface.
#[derive(Default)]
pub struct Battlefield {
    /// Viewport, selection, cursor, and placement state.
    pub local: LocalView,
    /// Status message shown to the player.
    pub notice: String,
    /// Texture holding the current battlefield raster.
    texture: Option<Texture2D>,
    /// Whether the closer viewport zoom is active.
    zoom: bool,
    /// Current confirmation prompt, when one is open.
    confirm: u8,
    /// Match whose local UI state is currently displayed.
    match_id: u64,
    /// Selected production catalog entry.
    product: usize,
    /// Current targeting mode.
    target: u8,
    /// Whether the options panel is open.
    options: bool,
    /// Whether the radar panel is shown.
    radar: bool,
}
impl Battlefield {
    /// Export the available replay through the platform's save path.
    ///
    /// - `replay` recording to export if one is available.
    pub fn save(&mut self, replay: Option<&Replay>) {
        let Some(replay) = replay else {
            self.notice = "Recording disabled".into();
            return;
        };
        let bytes = replay.encode();
        #[cfg(target_arch = "wasm32")]
        {
            browser::save(&bytes);
            self.notice = "Replay downloaded".into();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(root) = openburseg::native_storage::data_directory() else {
                self.notice = "No storage".into();
                return;
            };
            let directory = root.join("replays");
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let path = directory.join(format!("{stamp}.obsr"));
            self.notice = if std::fs::create_dir_all(directory)
                .and_then(|_| std::fs::write(path, bytes))
                .is_ok()
            {
                "Replay saved"
            } else {
                "Save failed"
            }
            .into()
        }
    }
    /// Center the viewport near a battlefield cell.
    ///
    /// - `x` horizontal map coordinate.
    /// - `y` vertical map coordinate.
    fn focus(&mut self, x: u8, y: u8) {
        self.local.origin = (x.saturating_sub(5).min(54), y.saturating_sub(3).min(57))
    }
    /// Collect the selected actors in stable order.
    /// Returns the sorted selection with duplicate handles removed.
    fn selection(&self) -> Vec<Handle> {
        let mut ids = self.local.selection.clone();
        ids.sort();
        ids.dedup();
        ids
    }
    /// Draw one battlefield frame and process controls.
    ///
    /// - `assets` game assets used to draw the view.
    /// - `clock` presentation clock.
    /// - `enabled` whether order controls are enabled.
    /// - `host` whether this player is the host.
    /// - `pending` number of pending orders.
    /// - `ui` UI layout and input state.
    /// - `v` replicated world view for the local seat.
    ///
    /// Returns the action requested during this frame, if any.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        ui: &Ui,
        assets: &GameAssets,
        v: &PlayerWorldView,
        host: bool,
        enabled: bool,
        pending: usize,
        clock: u64,
    ) -> Event {
        if self.match_id != v.identity.match_id {
            *self = Self {
                match_id: v.identity.match_id,
                radar: true,
                ..Default::default()
            };
            if let Some(p) = v
                .entities
                .values()
                .find(|e| e.owner == v.house() && e.facility.is_some())
                .and_then(|e| e.pose.as_ref())
            {
                self.focus((p.x / 256) as u8, (p.y / 256) as u8)
            }
        }
        clear_background(BG);
        if is_key_pressed(KeyCode::Escape) {
            self.options = !self.options;
            self.confirm = 0
        }
        if mouse_wheel().1 != 0. || is_key_pressed(KeyCode::Z) {
            self.zoom = !self.zoom
        }
        let (x, y) = self.local.origin;
        let axis = |neg, pos| i16::from(is_key_down(pos)) - i16::from(is_key_down(neg));
        self.local.origin = (
            (i16::from(x) + axis(KeyCode::Left, KeyCode::Right)).clamp(0, 54) as u8,
            (i16::from(y) + axis(KeyCode::Up, KeyCode::Down)).clamp(0, 57) as u8,
        );
        let (left, top) = self.local.origin;
        let zoom = if self.zoom { 2. } else { 1. };
        let viewport = Rect::new(12., 54., 720., 504.);
        let uv = (ui.mouse - vec2(12., 54.)) / vec2(720., 504.);
        self.local.cursor = viewport.contains(ui.mouse).then(|| Cell {
            x: left + ((0.5 + (uv.x - 0.5) / zoom) * 10.).floor() as u8,
            y: top + ((0.5 + (uv.y - 0.5) / zoom) * 7.).floor() as u8,
        });
        self.local.selection.retain(|h| {
            v.entities
                .get(h)
                .is_some_and(|e| e.owner == v.house() && e.pose.is_some())
        });
        if self.local.selection.is_empty() {
            self.target = 0
        }
        let focus = self.local.selection.first().and_then(|h| v.entities.get(h));
        self.local.placement = focus
            .and_then(|e| e.facility.as_ref()?.production.as_ref())
            .filter(|p| p.structure && p.remaining == 0)
            .and_then(|p| {
                let meta = assets.catalog.buildings.get(p.product as usize)?;
                let shape = assets
                    .battlefield
                    .animations
                    .footprints
                    .get(meta.footprint_id as usize)?;
                Some((
                    shape.cells.iter().map(|c| c.0).max()? + 1,
                    shape.cells.iter().map(|c| c.1).max()? + 1,
                ))
            });
        let frame = MissionFrames::seat_frame(&assets.battlefield, v, &self.local, clock);
        let texture = self.texture.get_or_insert_with(|| {
            let t = Texture2D::from_rgba8(320, 224, &frame.raster.rgba);
            t.set_filter(FilterMode::Nearest);
            t
        });
        texture.update_from_bytes(320, 224, &frame.raster.rgba);
        draw_texture_ex(
            texture,
            ui.x + 12. * ui.scale,
            ui.y + 54. * ui.scale,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(720., 504.) * ui.scale),
                source: Some(Rect::new(
                    160. - 160. / zoom,
                    112. - 112. / zoom,
                    320. / zoom,
                    224. / zoom,
                )),
                ..Default::default()
            },
        );
        let house = v.house() as usize;
        let title = match v.status.winner {
            Some(DRAW) => "Draw".into(),
            Some(n) => format!("{} wins", HOUSES[v.settings.houses[n as usize] as usize]),
            None if v.defeated() => "Eliminated   /   Match continues".into(),
            None => format!(
                "{}    {} credits    Power {}/{}    Pending {}",
                HOUSES[house], v.economy.credits, v.economy.power, v.economy.usage, pending
            ),
        };
        ui.text(16., 35., 23., &title, GOLD);
        ui.text(16., 585., 19., &self.notice, PALE);
        ui.rect(758., 54., 160., 160., PANEL);
        if v.economy.radar && self.radar {
            for (&id, t) in &v.cells {
                ui.rect(
                    758. + (id % 64) as f32 * 2.5,
                    54. + (id / 64) as f32 * 2.5,
                    2.5,
                    2.5,
                    if t.visible { BROWN } else { DARKBROWN },
                )
            }
            for (id, c) in &frame.radar {
                ui.rect(
                    758. + (c % 64) as f32 * 2.5,
                    54. + (c / 64) as f32 * 2.5,
                    4.,
                    4.,
                    COLORS
                        .get(v.entities[id].owner as usize)
                        .copied()
                        .unwrap_or(GRAY),
                )
            }
            if Rect::new(758., 54., 160., 160.).contains(ui.mouse)
                && is_mouse_button_pressed(MouseButton::Left)
            {
                self.focus(
                    ((ui.mouse.x - 758.) / 2.5) as u8,
                    ((ui.mouse.y - 54.) / 2.5) as u8,
                )
            }
        } else {
            ui.text(778., 140., 20., "Radar offline", GRAY)
        }
        if ui.button(748., 10., 198., "Options   [Esc]") {
            self.options = !self.options
        }
        if self.confirm != 0 {
            ui.rect(184., 207., 408., 144., BG);
            ui.text(
                204.,
                251.,
                22.,
                if self.confirm == 1 {
                    "Surrender this seat?"
                } else {
                    "Close the match for everyone?"
                },
                GOLD,
            );
            if ui.button(208., 288., 161., "Confirm") {
                let c = self.confirm;
                self.confirm = 0;
                return if c == 1 {
                    Event::Issue(vec![], Intent::Surrender)
                } else {
                    Event::Leave
                };
            }
            if ui.button(390., 288., 161., "Cancel") {
                self.confirm = 0
            }
            return Event::None;
        }
        if v.status.winner.is_some() {
            ui.text(
                746.,
                442.,
                18.,
                &format!("Income  {}", v.economy.income),
                PALE,
            );
            ui.text(
                746.,
                469.,
                18.,
                &format!("Units lost  {}", v.economy.unit_losses),
                PALE,
            );
            ui.text(
                746.,
                496.,
                18.,
                &format!("Buildings lost  {}", v.economy.structure_losses),
                PALE,
            );
            if ui.button(746., 257., 198., "Save replay") {
                return Event::Save;
            }
            if host && ui.button(746., 297., 198., "Rematch") {
                return Event::Rematch;
            }
            if ui.button(746., 337., 198., "Leave") {
                return Event::Leave;
            }
            if ui.button(746., 377., 198., "Request full state") {
                return Event::Refresh;
            }
            return Event::None;
        }
        if self.options || !enabled {
            if ui.button(746., 237., 198., "Request full state") {
                return Event::Refresh;
            }
            if ui.button(746., 277., 198., "Toggle radar") {
                self.radar = !self.radar
            }
            if ui.button(746., 317., 198., "Zoom   [Z]") {
                self.zoom = !self.zoom
            }
            if enabled && ui.button(746., 357., 198., "Surrender") {
                self.confirm = 1
            }
            if ui.button(
                746.,
                397.,
                198.,
                if host { "Close hosted match" } else { "Leave" },
            ) {
                if host {
                    self.confirm = 2
                } else {
                    return Event::Leave;
                }
            }
            if enabled && ui.button(746., 437., 198., "Back") {
                self.options = false
            }
            return Event::None;
        }
        let ids = self.selection();
        if let Some(c) = self.local.cursor {
            let cell = c.index() as u16;
            let clicked = frame.hovered.or_else(|| {
                v.entities.iter().find_map(|(&id, e)| {
                    if id.kind != BUILDING {
                        return None;
                    }
                    let p = e.pose.as_ref()?;
                    let meta = assets.catalog.buildings.get(e.model as usize)?;
                    let shape =
                        &assets.battlefield.animations.footprints[meta.footprint_id as usize];
                    shape
                        .cells
                        .iter()
                        .any(|&(x, y)| {
                            p.x / 256 + x as i32 == c.x as i32 && p.y / 256 + y as i32 == c.y as i32
                        })
                        .then_some(id)
                })
            });
            if is_mouse_button_pressed(MouseButton::Left) {
                if self.local.placement.is_some() {
                    return Event::Issue(ids, Intent::Place(cell));
                }
                if self.target != 0 {
                    let mode = std::mem::take(&mut self.target);
                    return Event::Issue(
                        ids,
                        match mode {
                            1 => Intent::AttackGround(cell),
                            2 => Intent::Harvest(cell),
                            _ => Intent::Palace {
                                ability: mode - 2,
                                target: Some(cell),
                            },
                        },
                    );
                }
                if !is_key_down(KeyCode::LeftShift) {
                    self.local.selection.clear()
                }
                if let Some(h) = clicked.filter(|h| v.entities[h].owner == v.house()) {
                    if h.kind == BUILDING
                        || self
                            .local
                            .selection
                            .first()
                            .is_some_and(|q| q.kind == BUILDING)
                    {
                        self.local.selection.clear()
                    }
                    if !self.local.selection.contains(&h) && self.local.selection.len() < 128 {
                        self.local.selection.push(h)
                    }
                }
                self.product = 0;
            } else if is_mouse_button_pressed(MouseButton::Right)
                && ids.first().is_some_and(|h| h.kind == UNIT)
            {
                let intent = if let Some(h) = clicked.filter(|h| v.entities[h].owner != v.house()) {
                    Intent::Attack(h)
                } else {
                    Intent::Move(cell)
                };
                return Event::Issue(ids, intent);
            }
        }
        if let Some(e) = focus {
            let name = if frame.facility.is_some() {
                &assets.catalog.buildings[e.model as usize].stats.name
            } else {
                &assets.catalog.fields[e.model as usize].stats.name
            };
            ui.text(746., 240., 20., name, PALE);
            ui.text(
                746.,
                263.,
                18.,
                &format!("HP {}   Cargo {}", e.health, e.cargo.unwrap_or_default()),
                GOLD,
            );
            let button = |n: u8, text: &str| ui.button(746., 276. + f32::from(n) * 36., 198., text);
            if let Some(f) = frame.facility {
                if let Some(p) = f.production {
                    let product = if p.structure {
                        &assets.catalog.buildings[p.product as usize].stats
                    } else {
                        &assets.catalog.fields[p.product as usize].stats
                    };
                    let total = f32::from(product.build_duration.max(1)) * 256.;
                    let done = (1. - f32::from(p.remaining) / total).clamp(0., 1.);
                    ui.text(
                        746.,
                        296.,
                        18.,
                        if p.remaining == 0 && p.structure {
                            "Place on map"
                        } else {
                            &product.name
                        },
                        GOLD,
                    );
                    ui.rect(746., 302., 198., 5., PANEL);
                    ui.rect(
                        746.,
                        302.,
                        198. * done,
                        5.,
                        if f.blocked || p.paused { GOLD } else { LIME },
                    );
                    if button(1, if p.paused { "Resume" } else { "Hold" }) {
                        return Event::Issue(
                            ids,
                            if p.paused {
                                Intent::Resume
                            } else {
                                Intent::Hold
                            },
                        );
                    }
                    if button(2, "Cancel") {
                        return Event::Issue(ids, Intent::Cancel);
                    }
                } else if e.model == 11 {
                    if !v.market.quotes.is_empty() {
                        let q = &v.market.quotes[self.product % v.market.quotes.len()];
                        if button(
                            0,
                            &format!(
                                "{} x{}   Next",
                                assets.catalog.fields[q.product as usize].stats.name, q.stock
                            ),
                        ) {
                            self.product += 1
                        }
                        if button(1, &format!("Buy   {}", q.price)) {
                            return Event::Issue(
                                ids,
                                Intent::Purchase {
                                    revision: v.market.revision,
                                    items: vec![(q.product, 1)],
                                },
                            );
                        }
                    }
                } else if e.model == 2 && f.ready {
                    if button(0, "Target ability") {
                        use openburseg::world::palace::Weapon;
                        self.target = match assets.world_rules.palace_weapon[house] {
                            Weapon::Missile => 3,
                            Weapon::Fremen => 4,
                            Weapon::Saboteur => 5,
                        }
                    }
                } else {
                    let products = (0u8..27)
                        .filter(|&k| f.products & (1 << k) != 0)
                        .collect::<Vec<_>>();
                    if !products.is_empty() {
                        let k = products[self.product % products.len()];
                        let stats = if e.model == 8 {
                            &assets.catalog.buildings[k as usize].stats
                        } else {
                            &assets.catalog.fields[k as usize].stats
                        };
                        if button(0, &stats.name) {
                            self.product += 1
                        }
                        if button(1, &format!("Produce   {}", stats.cost)) {
                            return Event::Issue(ids, Intent::Produce(k));
                        }
                        if button(2, "Next product") {
                            self.product += 1
                        }
                    }
                    if f.upgradable && button(3, "Upgrade") {
                        return Event::Issue(ids, Intent::Upgrade);
                    }
                }
                if button(4, if f.repairing { "Stop repair" } else { "Repair" }) {
                    return Event::Issue(ids, Intent::Repair(!f.repairing));
                }
                if button(5, "Sell") {
                    return Event::Issue(ids, Intent::Sell);
                }
            } else {
                if button(0, "Guard") {
                    return Event::Issue(ids, Intent::Guard);
                }
                if button(1, "Stop") {
                    return Event::Issue(ids, Intent::Stop);
                }
                if e.model == 16 {
                    if button(2, "Harvest") {
                        self.target = 2
                    }
                    if button(3, "Return") {
                        return Event::Issue(ids, Intent::Return);
                    }
                } else if e.model == 17 {
                    if button(2, "Deploy") {
                        return Event::Issue(ids, Intent::Deploy);
                    }
                } else if button(2, "Attack ground") {
                    self.target = 1
                }
            }
        }
        if self.target != 0 {
            self.notice = "Select target cell".into()
        }
        Event::None
    }
}
