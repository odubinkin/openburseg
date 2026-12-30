//! Typed selected-object HUD projection and retained bar publication.
//! Hiding a bar invalidates its value key but does not erase the image
//! sampled by the product/Starport transition. No device memory is modeled.
use super::LiveAssets;
use crate::{
    assets::GameAssets,
    battlefield::sprites::SpriteKind,
    mission::House,
    world::{
        construction::status::Message,
        control::{Control, Selection},
        World,
    },
};

/// Supported types of bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    /// The health alternative for bar kind.
    Health,
    /// The cargo alternative for bar kind.
    Cargo,
    /// The countdown alternative for bar kind.
    Countdown,
    /// The production alternative for bar kind.
    Production,
}
/// The bar used by the HUD module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    /// The current stored for this bar.
    pub current: u16,
    /// The maximum stored for this bar.
    pub maximum: u16,
    /// The entity, resource, or operation type.
    pub kind: BarKind,
}
impl Bar {
    /// Construct the bar with the supplied initial state.
    ///
    /// - `current` The current used by this operation.
    /// - `maximum` The maximum used by this operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the bar if it is available.
    pub fn new(current: u16, maximum: u16, kind: BarKind) -> Option<Self> {
        let visible = match kind {
            BarKind::Health => current != 0 && maximum != 0,
            _ => (current as i16) > 0 && (maximum as i16) > 0,
        };
        visible.then_some(Self {
            current,
            maximum,
            kind,
        })
    }

    /// Source quantization has 32 inclusive steps. Word multiplication
    /// wraps before unsigned division; exact boundaries select the
    /// preceding step, including a wrapped zero.
    ///
    /// Returns the index.
    pub fn index(self) -> usize {
        let n = if (self.maximum as i16) < (self.current as i16) {
            self.maximum
        } else {
            self.current
        }
        .wrapping_shl(5);
        let q = n / self.maximum;
        usize::from(q.wrapping_sub(u16::from(n.is_multiple_of(self.maximum))) & 31)
    }
    /// Obtain the position for the bar.
    ///
    /// Returns the position values in the order shown by the signature.
    pub fn position(self) -> (i32, i32) {
        (
            272,
            match self.kind {
                BarKind::Health => 72,
                BarKind::Production => 112,
                BarKind::Cargo | BarKind::Countdown => 80,
            },
        )
    }
}

/// Scale a credit balance and storage together to fit the cargo bar.
///
/// - `credits` The signed house credit balance.
/// - `storage` The house storage capacity.
///
/// Returns the bar before visibility filtering.
fn cargo_bar(credits: i32, storage: u32) -> Bar {
    let shift = 21u32.saturating_sub(storage.leading_zeros());
    Bar {
        current: ((credits as u32) >> shift).max(1) as u16,
        maximum: (storage >> shift) as u16,
        kind: BarKind::Cargo,
    }
}

/// Semantic content of the primary and secondary slots. The status
/// message is the source logical selector, not a fabricated text sprite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectedHud {
    /// The primary icon associated with this selected HUD, when present.
    pub primary_icon: Option<u16>,
    /// The health value to set or compare.
    pub health: Option<Bar>,
    /// The secondary icon associated with this selected HUD, when present.
    pub secondary_icon: Option<u16>,
    /// The secondary bar associated with this selected HUD, when present.
    pub secondary_bar: Option<Bar>,
    /// Whether restricted applies to this selected HUD.
    pub restricted: bool,
    /// The message associated with this selected HUD, when present.
    pub message: Option<Message>,
}

/// One retained source HUD bar. The numeric cache key does not contain
/// the style. Hiding invalidates that key and leaves the last image intact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HudBarHistory {
    /// The primary stored for this HUD bar history.
    primary: BarSlot,
    /// The secondary stored for this HUD bar history.
    secondary: BarSlot,
    /// The portraits stored for this HUD bar history.
    portraits: [PortraitSlot; 2],
    /// Whether restricted applies to this HUD bar history.
    restricted: bool,
}

/// The bar slot used by the HUD module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct BarSlot {
    /// The key or lookup key to resolve.
    key: Option<(u16, u16)>,
    /// The last written associated with this bar slot, when present.
    last_written: Option<Bar>,
    /// Whether shown applies to this bar slot.
    shown: bool,
    /// The writes stored for this bar slot.
    writes: u64,
}

impl BarSlot {
    /// Apply the refresh operation to the bar slot.
    ///
    /// - `desired` The desired, if supplied.
    fn refresh(&mut self, desired: Option<Bar>) {
        let Some(bar) = desired else {
            self.shown = false;
            self.key = None;
            return;
        };
        // A nonpositive secondary numerator hides and invalidates;
        // an invalid denominator, or either zero health operand, is
        // a no-op. A cache hit likewise does not write or show.
        if bar.kind != BarKind::Health && (bar.current as i16) <= 0 {
            self.shown = false;
            self.key = None;
            return;
        }
        if Bar::new(bar.current, bar.maximum, bar.kind).is_none() {
            return;
        }
        let key = (bar.current, bar.maximum);
        if self.key != Some(key) {
            self.key = Some(key);
            self.last_written = Some(bar);
            self.shown = true;
            self.writes += 1;
        }
    }

    /// Obtain the visible for the bar slot.
    ///
    /// Returns the visible if it is available.
    fn visible(self) -> Option<Bar> {
        self.last_written.filter(|_| self.shown)
    }
}

/// The requested portrait key, last accepted image and visibility are
/// independent. Hiding does not invalidate the portrait key. An invalid
/// positive request changes the key before validating the image; its
/// repetition shows the old image without rewriting it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PortraitSlot {
    /// The key or lookup key to resolve.
    key: Option<u16>,
    /// The image associated with this portrait slot, when present.
    image: Option<u16>,
    /// Whether shown applies to this portrait slot.
    shown: bool,
    /// The writes stored for this portrait slot.
    writes: u64,
}

impl PortraitSlot {
    /// Apply the refresh operation to the portrait slot.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `desired` The desired, if supplied.
    fn refresh(&mut self, assets: &GameAssets, desired: Option<u16>) {
        let Some(id) = desired else {
            self.shown = false;
            return;
        };
        if (id as i16) <= 0 {
            return;
        }
        if self.key != Some(id) {
            self.key = Some(id);
            let Some(image) = assets.live.valid_portrait(assets, id) else {
                return;
            };
            self.image = Some(image);
            self.writes += 1;
        }
        self.shown = true;
    }
}

impl HudBarHistory {
    /// Obtain the reload for the HUD bar history.
    ///
    /// Returns the constructed HUD bar history.
    pub(super) fn reload(self) -> Self {
        // The loader recreates hidden bar descriptors and clears the
        // portrait keys, but keeps the numeric bar comparisons.
        Self {
            primary: BarSlot {
                key: self.primary.key,
                ..BarSlot::default()
            },
            secondary: BarSlot {
                key: self.secondary.key,
                ..BarSlot::default()
            },
            ..Self::default()
        }
    }

    /// A nonproducer menu hides the secondary pair before the fade;
    /// the mosaic still samples the retained images, not visibility.
    pub(super) fn hide_secondary(&mut self) {
        self.secondary.refresh(None);
        self.portraits[1].shown = false;
    }

    /// Hide the restriction.
    pub(super) fn hide_restriction(&mut self) {
        self.restricted = false;
    }

    /// Explicit hide requests invalidate only the bar key. The source
    /// unit-selection and Starport paths hide the secondary pair first.
    ///
    /// - `hud` The HUD used by this operation.
    /// - `reset_secondary` Whether to reset secondary.
    pub fn refresh(&mut self, hud: SelectedHud, reset_secondary: bool) {
        if reset_secondary {
            self.secondary.refresh(None);
        }
        self.primary.refresh(hud.health);
        self.secondary.refresh(hud.secondary_bar);
    }

    /// Request or hide one logical portrait. Retained images are indexed
    /// by typed asset identity, never by a graphics-memory address.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `second` Whether second applies to this operation.
    /// - `desired` The desired, if supplied.
    pub fn refresh_portrait(&mut self, assets: &GameAssets, second: bool, desired: Option<u16>) {
        self.portraits[usize::from(second)].refresh(assets, desired);
    }

    /// Returns the last accepted image, visibility and request key.
    ///
    /// - `second` Whether second applies to this operation.
    pub fn portrait(self, second: bool) -> (Option<u16>, bool, Option<u16>) {
        let p = self.portraits[usize::from(second)];
        (p.image, p.shown, p.key)
    }

    /// Check the restricted condition for the HUD bar history.
    ///
    /// Returns whether the restricted test or action succeeded.
    pub fn restricted(self) -> bool {
        self.restricted
    }

    /// Refresh the world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `reset_secondary` Whether to reset secondary.
    pub fn refresh_world(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &Control,
        reset_secondary: bool,
    ) {
        self.refresh_world_with_completion(assets, world, control, reset_secondary, None);
    }

    /// Refresh the world with completion.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `reset_secondary` Whether to reset secondary.
    /// - `completed` The completed, if supplied.
    pub(super) fn refresh_world_with_completion(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &Control,
        reset_secondary: bool,
        completed: Option<Bar>,
    ) {
        let mut request = assets.live.hud_requests(assets, world, control);
        if let Some(bar) = completed {
            request.secondary_bar = Some(bar);
        }
        if reset_secondary {
            self.refresh_portrait(assets, true, None);
        }
        if matches!(control.selection, Some(Selection::Building(id))
            if world.building(id).is_some_and(|b| b.kind.id() == 11
                && b.owner == world.mission.house && b.construction.upgrade.is_none()))
        {
            // The Starport hides and invalidates the bar before writing
            // its countdown, even when the numeric value is unchanged.
            self.secondary.refresh(None);
        }
        self.refresh(request, reset_secondary);
        self.refresh_portrait(assets, false, request.primary_icon);
        self.refresh_portrait(assets, true, request.secondary_icon);
        // Upgrade branch with the source restriction set preserves the
        // previous indicator instead of forcing it on.
        let retain_indicator = matches!(control.selection, Some(Selection::Building(id))
            if world.building(id).is_some_and(|b| b.owner == world.mission.house
                && b.construction.upgrade.is_some()))
            && request.restricted;
        if let Some(gate) = control.production_gate {
            self.restricted = gate;
        } else if !retain_indicator {
            self.restricted = request.restricted;
        }
    }

    /// Obtain the visible for the HUD bar history.
    ///
    /// Returns the visible values in the order shown by the signature.
    pub fn visible(self) -> [Option<Bar>; 2] {
        [self.primary.visible(), self.secondary.visible()]
    }

    /// Last written images remain available even after a hide.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the images values in the order shown by the signature.
    pub fn images(self, assets: &LiveAssets) -> [[u8; 128]; 2] {
        [self.primary.last_written, self.secondary.last_written]
            .map(|bar| bar.map(|b| assets.bar_graphic(b)).unwrap_or([0; 128]))
    }

    /// Obtain the last bar for the HUD bar history.
    ///
    /// - `secondary` Whether secondary applies to this operation.
    ///
    /// Returns the last bar if it is available.
    pub(super) fn last_bar(self, secondary: bool) -> Option<Bar> {
        if secondary {
            self.secondary
        } else {
            self.primary
        }
        .last_written
    }

    /// Obtain the image writes for the HUD bar history.
    ///
    /// Returns the image writes values in the order shown by the signature.
    pub(super) fn image_writes(self) -> [u64; 4] {
        [
            self.portraits[0].writes,
            self.primary.writes,
            self.portraits[1].writes,
            self.secondary.writes,
        ]
    }
}

impl LiveAssets {
    /// Obtain the valid portrait for the live assets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `icon` The icon used by this operation.
    ///
    /// Returns the valid portrait if it is available.
    fn valid_portrait(&self, assets: &GameAssets, icon: u16) -> Option<u16> {
        (icon != 0).then_some(icon).filter(|&id| {
            assets
                .battlefield
                .sprites
                .slots
                .get(usize::from(id))
                .is_some_and(|s| {
                    s.kind == SpriteKind::Portrait
                        && matches!(s.class, 0xfe | 0xff)
                        && s.graphic.is_some()
                })
        })
    }
    /// Stateless preview of the selected-object HUD. The live callback
    /// uses the raw requests with retained state instead.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the selected HUD.
    pub fn selected_hud(
        &self,
        assets: &GameAssets,
        world: &World,
        control: &Control,
    ) -> SelectedHud {
        let mut out = self.hud_requests(assets, world, control);
        out.primary_icon = out
            .primary_icon
            .and_then(|id| self.valid_portrait(assets, id));
        out.secondary_icon = out
            .secondary_icon
            .and_then(|id| self.valid_portrait(assets, id));
        out.health = out
            .health
            .and_then(|b| Bar::new(b.current, b.maximum, b.kind));
        out.secondary_bar = out
            .secondary_bar
            .and_then(|b| Bar::new(b.current, b.maximum, b.kind));
        out
    }

    /// Obtain the HUD requests for the live assets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the HUD requests.
    fn hud_requests(&self, assets: &GameAssets, world: &World, control: &Control) -> SelectedHud {
        let mut out = SelectedHud::default();
        let bar = |current, maximum, kind| {
            Some(Bar {
                current,
                maximum,
                kind,
            })
        };
        let field_icon = |kind: usize| self.field.get(kind).map(|v| v.icon);
        let building_icon = |kind: usize| self.building.get(kind).map(|v| v.icon);
        match control.selection {
            Some(Selection::Unit(id)) => {
                let Some(u) = world
                    .unit(id)
                    .filter(|u| u.health != 0 && u.position().is_some())
                else {
                    return out;
                };
                let k = u.kind.id();
                out.primary_icon = if u.owner == House::Fremen && k != 25 {
                    Some(if k == 3 { 94 } else { 104 })
                } else {
                    field_icon(k)
                };
                out.health = bar(
                    u.health,
                    assets.catalog.fields[k].stats.max_health,
                    BarKind::Health,
                );
                if k == 16 {
                    out.secondary_bar = bar(u.spice.load as i8 as i16 as u16, 100, BarKind::Cargo);
                }
            }
            Some(Selection::Building(id)) => {
                let Some(b) = world.building(id) else {
                    return out;
                };
                let k = b.kind.id();
                let def = &assets.catalog.buildings[k].stats;
                out.primary_icon = building_icon(k);
                out.health = bar(b.health, def.max_health, BarKind::Health);
                if b.owner != world.mission.house {
                    return out;
                }
                let s = &b.construction;
                let hs = world.houses[b.owner.id()];
                let status = world.building_status(assets, id, true);
                out.restricted = status.is_some_and(|s| s.hud_restricted);
                out.message = status.map(|s| s.message);
                if let Some(upgrade) = s.upgrade {
                    out.secondary_icon = Some(64);
                    out.secondary_bar = bar(
                        100u16.wrapping_sub(u16::from(upgrade.remaining)),
                        100,
                        BarKind::Production,
                    );
                } else if k == 11 {
                    if world.starport.projected_pending
                        || !world.starport.pending[b.owner.id()].is_empty()
                    {
                        let maximum = assets.world_rules.starport_delay[b.owner.id()];
                        out.secondary_bar = bar(
                            maximum.wrapping_sub(world.starport.delivery_timer[b.owner.id()]),
                            maximum,
                            BarKind::Countdown,
                        );
                    }
                } else if def.flags & 2 != 0 {
                    // The ordinary selected faction retains its catalog
                    // choice (including the empty-catalog reset to zero).
                    // A captured producer instead observes its linked child.
                    let choice = usize::from(world.captured_product_kind(b).unwrap_or(s.choice));
                    out.secondary_icon = if k == 8 {
                        building_icon(choice)
                    } else {
                        field_icon(choice)
                    };
                    if let Some(p) = s.production.filter(|p| {
                        p.remaining != 0
                            && status.is_some_and(|s| s.message.shows_production_progress())
                    }) {
                        let maximum = if k == 8 {
                            assets.catalog.buildings[choice].stats.build_duration
                        } else {
                            assets.catalog.fields[choice].stats.build_duration
                        };
                        out.secondary_bar = bar(
                            maximum.wrapping_sub(p.remaining >> 8),
                            maximum,
                            BarKind::Production,
                        );
                    }
                } else if k == 13 {
                    if let Some(u) = b.access.occupant.and_then(|id| world.unit(id)) {
                        out.secondary_icon = field_icon(u.kind.id());
                        out.secondary_bar = bar(
                            s.repair_total.wrapping_sub(s.repair_remaining),
                            s.repair_total,
                            BarKind::Production,
                        );
                    }
                } else if k == 2 {
                    out.secondary_icon = if b.owner == House::Atreides {
                        Some(94)
                    } else {
                        field_icon(usize::from(
                            assets.world_rules.palace_weapon[b.owner.id()].field_kind(),
                        ))
                    };
                    if s.palace.delay == 0 && s.palace.cooldown != 0 {
                        let maximum = assets.world_rules.palace_cooldown[b.owner.id()];
                        out.secondary_bar = bar(
                            maximum.wrapping_sub(s.palace.cooldown),
                            maximum,
                            BarKind::Production,
                        );
                    }
                } else if k == 9 {
                    let used = (hs.power_used as u16).max(1);
                    out.secondary_bar = bar(used, hs.power_produced as u16, BarKind::Countdown);
                } else if matches!(k, 12 | 17) {
                    out.secondary_bar = Some(cargo_bar(hs.credits, hs.storage));
                }
            }
            None => {}
        }
        out
    }

    /// Four source tile columns, six visible rows starting at row two.
    /// Preserve all 32 mask combinations, including zero and overflow
    /// cases, instead of clamping a synthesized percentage.
    ///
    /// - `bar` The bar used by this operation.
    ///
    /// Returns the bar graphic values in the order shown by the signature.
    pub fn bar_graphic(&self, bar: Bar) -> [u8; 128] {
        let index = bar.index();
        let part = index >> 3;
        let rem = index & 7;
        let color = match bar.kind {
            BarKind::Health => self.colors[part],
            BarKind::Cargo => 0x33333333,
            BarKind::Production | BarKind::Countdown => 0x77777777,
        };
        let mut bytes = [0; 128];
        for i in 0..4 {
            let (fill, outer) = if i < part {
                (color, 0xcccccccc)
            } else if i == part {
                (
                    color & self.fills[rem] | self.edges[rem],
                    0xcccccccc & self.fills[rem] | self.edges[rem],
                )
            } else {
                (0, 0)
            };
            for j in 0..6 {
                let value = if j == 0 || j == 5 {
                    outer
                } else if i == 0 {
                    (fill & 0x0fffffff) | 0xc0000000
                } else {
                    fill
                };
                let at = i * 32 + (j + 2) * 4;
                bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
            }
        }
        bytes
    }
}

#[cfg(test)]
mod tests;
