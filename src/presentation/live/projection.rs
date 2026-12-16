//! Logical publication rules shared by battlefield sprite descriptors.
//! Counts belong to a display observation, not to individual render calls.
use super::hud::{Bar, BarKind, HudBarHistory};
use crate::{
    assets::GameAssets,
    battlefield::sprites::SpritePiece,
    world::{control::{Control, Selection}, BuildingId, UnitId, World},
};

use std::collections::BTreeMap;

/// Piece capacity used to bound this operation.
pub const PIECE_CAPACITY: usize = 80;
/// The logical mission list retains at most 208 descriptor identities.
pub use crate::world::map::MISSION_DESCRIPTOR_CAPACITY;
/// Original product/Starport logical descriptor allocation capacity.
pub const MODAL_DESCRIPTOR_CAPACITY: usize = 32;
/// Band count used to bound this operation.
const BAND_COUNT: usize = 8;

/// Shared with simulation-owned allocation, not a display-time sort key.
pub use crate::battlefield::sprites::SpritePriority as Priority;

/// The stock mission UI allocates these roles once, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UiRole {
    /// The credits alternative for UI role.
    Credits,
    /// The notice alternative for UI role.
    Notice,
    /// The primary alternative for UI role.
    Primary,
    /// The primary bar alternative for UI role.
    PrimaryBar,
    /// The status alternative for UI role.
    Status,
    /// The secondary alternative for UI role.
    Secondary,
    /// The secondary bar alternative for UI role.
    SecondaryBar,
    /// The radar cursor alternative for UI role.
    RadarCursor,
    /// The radar alternative for UI role.
    Radar,
    /// The cursor alternative for UI role.
    Cursor,
    /// The selection alternative for UI role.
    Selection,
}
impl UiRole {
    /// Obtain the class for the UI role.
    ///
    /// Returns the class.
    pub const fn class(self) -> u8 {
        match self {
            Self::Credits
            | Self::Notice
            | Self::Primary
            | Self::PrimaryBar
            | Self::Status
            | Self::Secondary
            | Self::SecondaryBar => 255,
            Self::RadarCursor => 252,
            Self::Radar => 251,
            Self::Cursor => 253,
            Self::Selection => 250,
        }
    }
}
/// The possible modal role values used by projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModalRole {
    /// The credits alternative for modal role.
    Credits,
    /// The cursor alternative for modal role.
    Cursor,
    /// The power alternative for modal role.
    Power,
    /// The slot alternative for modal role.
    Slot(u8),
    /// The label alternative for modal role.
    Label(u8),
    /// The crane alternative for modal role.
    Crane,
    /// The flight alternative for modal role.
    Flight,
    /// The damage alternative for modal role.
    Damage,
}
impl ModalRole {
    /// Obtain the class for the modal role.
    ///
    /// Returns the class.
    pub const fn class(self) -> u8 {
        match self {
            Self::Credits | Self::Cursor => 255,
            Self::Power => 253,
            Self::Damage => 128,
            Self::Slot(_) | Self::Label(_) | Self::Crane | Self::Flight => 0,
        }
    }
}

/// The possible descriptor ID values used by projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DescriptorId {
    /// The UI alternative for descriptor ID.
    Ui(UiRole),
    /// The modal alternative for descriptor ID.
    Modal(ModalRole),
    /// The unit body alternative for descriptor ID.
    UnitBody(UnitId),
    /// The unit secondary alternative for descriptor ID.
    UnitSecondary(UnitId),
    /// The building marker alternative for descriptor ID.
    BuildingMarker(BuildingId, u64),
    /// The effect alternative for descriptor ID.
    Effect(u64, usize),
    /// The flag alternative for descriptor ID.
    Flag,
}

/// A retained semantic list, independent of source pool addresses. Only a
/// newly allocated descriptor is relinked: movement and image changes do
/// not globally sort the existing list. Equal successors precede the new
/// descriptor, including when existing live keys no longer form a sorted list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptorOrder<K> {
    /// The IDs stored for this descriptor order.
    ids: Vec<K>,
}
impl<K> Default for DescriptorOrder<K> {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed descriptor order.
    fn default() -> Self {
        Self { ids: Vec::new() }
    }
}
impl<K: Copy + Ord> DescriptorOrder<K> {
    /// Inspect actual residents without admitting new candidates.
    ///
    /// - `identity` The identity used by this operation.
    ///
    /// Returns whether the contains test or action succeeded.
    pub fn contains(&self, identity: K) -> bool {
        self.ids.contains(&identity)
    }

    /// Obtain the identities for the descriptor order.
    ///
    /// Returns the identities.
    pub fn identities(&self) -> &[K] {
        &self.ids
    }

    /// Append a subset whose membership and retained order are already
    /// established at the simulation boundary.
    ///
    /// - `identities` The identities used by this operation.
    pub(super) fn append_preordered(&mut self, identities: impl IntoIterator<Item = K>) {
        self.ids.extend(identities);
    }

    /// Obtain the reconcile for the descriptor order.
    ///
    /// - `descriptors` The descriptors used by this operation.
    ///
    /// Returns the reconcile.
    pub fn reconcile(&mut self, descriptors: &[(K, Priority)]) -> &[K] {
        self.reconcile_bounded(descriptors, usize::MAX)
    }
    /// Existing nodes remain resident; exhaustion rejects new allocations
    /// rather than truncating the priority-sorted list or evicting a node.
    ///
    /// - `descriptors` The descriptors used by this operation.
    /// - `capacity` The capacity used by this operation.
    ///
    /// Returns the bounded.
    pub fn reconcile_bounded(&mut self, descriptors: &[(K, Priority)], capacity: usize) -> &[K] {
        let mut keys: BTreeMap<_, _> = descriptors
            .iter()
            .map(|&(id, priority)| (id, (priority, false)))
            .collect();
        self.ids.retain(|id| {
            if let Some((_, admitted)) = keys.get_mut(id) {
                *admitted = true;
                true
            } else {
                false
            }
        });
        for &(id, key) in descriptors {
            if self.ids.len() >= capacity {
                break;
            }
            let (_, admitted) = keys.get_mut(&id).expect("descriptor has an index entry");
            if *admitted {
                continue;
            }
            *admitted = true;
            if self.ids.is_empty() {
                self.ids.push(id);
                continue;
            }
            let mut i = 1;
            self.ids.insert(i, id);
            loop {
                if i + 1 < self.ids.len() && key <= keys[&self.ids[i + 1]].0 {
                    self.ids.swap(i, i + 1);
                    i += 1;
                } else if i > 0 && key > keys[&self.ids[i - 1]].0 {
                    self.ids.swap(i, i - 1);
                    i -= 1;
                } else {
                    break;
                }
            }
        }
        &self.ids
    }
}

/// The congestion used by the projection module.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Congestion {
    // The preceding display's excess, including negative width/count
    // excess when only the other threshold was exceeded.
    /// The bands stored for this congestion.
    bands: [Option<BandExcess>; BAND_COUNT],
}
/// The band excess used by the projection module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BandExcess {
    /// The number of records or iterations to process.
    count: i8,
    /// The width of the requested area.
    width: i8,
    /// Whether odd applies to this band excess.
    odd: bool,
}
/// The demand used by the projection module.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Demand {
    /// The number of records or iterations to process.
    count: i8,
    /// The width of the requested area.
    width: i8,
}

/// A descriptor's source display-clock behaviour. The initial delay is
/// distinct from the reload period: selection starts at zero, whereas
/// building indicators are allocated with a full countdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulseSpec {
    /// Initial delay on the clock that advances this pulse spec.
    pub initial_delay: u8,
    /// The period stored for this pulse spec.
    pub period: u8,
    /// Whether toggle applies to this pulse spec.
    pub toggle: bool,
}
/// The pulse used by the projection module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pulse {
    /// The spec stored for this pulse.
    spec: PulseSpec,
    /// The delay stored for this pulse.
    delay: u8,
    /// Whether suppressed applies to this pulse.
    suppressed: bool,
}
impl Pulse {
    /// Construct the pulse with the supplied initial state.
    ///
    /// - `spec` The spec used by this operation.
    ///
    /// Returns the constructed pulse.
    fn new(spec: PulseSpec) -> Self {
        Self {
            spec,
            delay: spec.initial_delay,
            suppressed: false,
        }
    }
    /// Check the observe condition for the pulse.
    ///
    /// Returns whether the observe test or action succeeded.
    fn observe(&mut self) -> bool {
        if self.delay != 0 {
            self.delay -= 1;
            return !self.suppressed;
        }
        self.delay = self.spec.period;
        let visible = self.suppressed;
        if self.spec.toggle {
            self.suppressed = !self.suppressed;
        }
        visible
    }
}

/// The published state maintained across observations.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct PublishedState {
    /// The congestion stored for this published state.
    congestion: Congestion,
    /// The pulses stored for this published state.
    pulses: BTreeMap<DescriptorId, Pulse>,
}

/// One source-order traversal. Demand includes rejected pieces, while the
/// output capacity counts only published pieces. A protected descriptor
/// contributes demand but is never suppressed by the previous band pressure.
#[derive(Debug, Default, Clone)]
pub struct SpritePass {
    /// The prior stored for this sprite pass.
    prior: Congestion,
    /// The pulses stored for this sprite pass.
    pulses: BTreeMap<DescriptorId, Pulse>,
    /// The demand stored for this sprite pass.
    demand: [Demand; BAND_COUNT],
    /// The emitted stored for this sprite pass.
    emitted: usize,
}
impl SpritePass {
    /// Check the full condition for the sprite pass.
    ///
    /// Returns whether the full test or action succeeded.
    pub fn full(&self) -> bool {
        self.emitted >= PIECE_CAPACITY
    }
    /// Read the emitted recorded in the sprite pass.
    ///
    /// Returns the emitted.
    pub fn emitted(&self) -> usize {
        self.emitted
    }
    /// Retain the pulses.
    ///
    /// - `ids` The IDs used by this operation.
    pub(super) fn retain_pulses(&mut self, ids: &BTreeMap<DescriptorId, PulseSpec>) {
        self.pulses.retain(|id, _| ids.contains_key(id));
        for (&id, &spec) in ids {
            self.pulses.entry(id).or_insert_with(|| Pulse::new(spec));
        }
    }
    /// Source hides pause the pulse. A descriptor beyond the publication
    /// cap is not visited at all. Replacing the image does not restart it.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `visible` Whether visible applies to this operation.
    /// - `spec` The spec, if supplied.
    ///
    /// Returns whether the descriptor visible test or action succeeded.
    pub fn descriptor_visible(
        &mut self,
        id: DescriptorId,
        visible: bool,
        spec: Option<PulseSpec>,
    ) -> bool {
        if !visible || self.full() {
            return false;
        }
        spec.is_none_or(|spec| {
            self.pulses
                .entry(id)
                .or_insert_with(|| Pulse::new(spec))
                .observe()
        })
    }
    /// The caller has already clipped the descriptor piece to the screen.
    /// screen_y is its upper edge, not its actor's anchor. Width uses the
    /// source clipping extent, not the decoded tile count.
    ///
    /// - `screen_y` The vertical coordinate of the screen.
    /// - `piece` The piece used by this operation.
    /// - `discardable` Whether discardable applies to this operation.
    ///
    /// Returns whether the accept test or action succeeded.
    pub fn accept(&mut self, screen_y: i32, piece: SpritePiece, discardable: bool) -> bool {
        if self.full() {
            return false;
        }
        if (-31..224).contains(&screen_y) {
            let row = (screen_y.div_euclid(32) + 1) as usize;
            let demand = &mut self.demand[row];
            // Signed, bounded source counters are visible under extreme
            // congestion; preserve that policy without modelling RAM.
            demand.count = demand.count.wrapping_add(1);
            demand.width = demand
                .width
                .wrapping_add(((piece.cull_width as u16) >> 3) as i8);
            if discardable {
                if let Some(excess) = self.prior.bands[row] {
                    let over = demand.count > excess.count && demand.width > excess.width;
                    let accept = if !over {
                        excess.odd
                    } else if !excess.odd {
                        true
                    } else {
                        demand.count > excess.count.wrapping_mul(2)
                            && demand.width > excess.width.wrapping_mul(2)
                    };
                    if !accept {
                        return false;
                    }
                }
            }
        }
        self.emitted += 1;
        true
    }
    /// Obtain the finish for the sprite pass.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns the finish.
    fn finish(self, tick: u32) -> PublishedState {
        let congestion = Congestion {
            bands: self.demand.map(|d| {
                (d.width > 32 || d.count > 16).then_some(BandExcess {
                    count: d.count.wrapping_sub(16),
                    width: d.width.wrapping_sub(32),
                    odd: tick & 1 != 0,
                })
            }),
        };
        PublishedState {
            congestion,
            pulses: self.pulses,
        }
    }
}

/// Per-mission observation history. Repainting a texture at the same
/// logical tick does not consume another observation or advance congestion.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SpriteTimeline {
    /// The logical tick at which to perform the operation.
    tick: Option<u32>,
    /// The previous stored for this sprite timeline.
    previous: PublishedState,
    /// The latest stored for this sprite timeline.
    latest: PublishedState,
    /// The order to assign or inspect.
    order: DescriptorOrder<DescriptorId>,
    /// The HUD associated with this sprite timeline, when present.
    hud: Option<HudBarHistory>,
    /// The HUD selection associated with this sprite timeline, when present.
    hud_selection: Option<Selection>,
}
impl SpriteTimeline {
    /// Obtain the reload for the sprite timeline.
    ///
    /// Returns the constructed sprite timeline.
    pub(super) fn reload(&self) -> Self {
        Self { hud: self.hud.map(HudBarHistory::reload), ..Self::default() }
    }

    /// Complete the logical selected-object HUD refresh. A raster replay
    /// must not overwrite these retained images or invalidate their keys.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    pub fn refresh_hud(&mut self, assets: &GameAssets, world: &World, control: &Control) {
        let reset_secondary = match control.selection {
            Some(Selection::Unit(_)) => {
                // Only the initial FIELD selection invalidates the HUD
                // cache. A direct switch from an inspected FIELD does not.
                self.hud_selection != control.selection
                    && !matches!(self.hud_selection, Some(Selection::Unit(id))
                        if Control::unit_selection_is_live(world, id))
            }
            Some(Selection::Building(id)) => world.building(id).is_some_and(|b| {
                b.owner == world.mission.house
                    && b.kind.id() == 11
                    && b.construction.upgrade.is_none()
            }),
            None => false,
        };
        // The first selected status observation of a completed order
        // publishes its full bar. The input tail commits the announcement
        // on the order itself, so repainting cannot change gameplay.
        let completed = world.selected_active_production(control)
            .filter(|(_, order)| order.remaining == 0)
            .and_then(|(_, order)| {
                use crate::world::construction::Product;
                let duration = match order.product {
                    Product::Structure(k) => assets.catalog.buildings[k.id()].stats.build_duration,
                    Product::Field(k) => assets.catalog.fields[k.id()].stats.build_duration,
                };
                Bar::new(duration, duration, BarKind::Production)
            });
        self.hud.get_or_insert_with(HudBarHistory::default).refresh_world_with_completion(
            assets, world, control, reset_secondary, completed,
        );
        self.hud_selection = control.selection;
    }

    /// Hide the secondary HUD.
    pub(super) fn hide_secondary_hud(&mut self) {
        if let Some(hud) = &mut self.hud {
            hud.hide_secondary();
        }
    }

    /// Hide the production indicator.
    pub(super) fn hide_production_indicator(&mut self) {
        if let Some(hud) = &mut self.hud {
            hud.hide_restriction();
        }
    }

    /// Obtain the HUD history for the sprite timeline.
    ///
    /// Returns the HUD history if it is available.
    pub fn hud_history(&self) -> Option<HudBarHistory> {
        self.hud
    }

    /// Countdown and blink suppression after the most recent projection.
    ///
    /// Returns the selection blink if it is available.
    pub fn selection_blink(&self) -> Option<(u8, bool)> {
        self.latest.pulses.get(&DescriptorId::Ui(UiRole::Selection))
            .map(|pulse| (pulse.delay, pulse.suppressed))
    }

    /// A modal owns a separate descriptor list and pulse state but the
    /// initial projection inherits the preceding display's row pressure.
    ///
    /// Returns the constructed sprite timeline.
    pub fn enter_modal(&self) -> Self {
        Self {
            latest: PublishedState {
                congestion: self.latest.congestion,
                ..PublishedState::default()
            },
            ..Self::default()
        }
    }
    /// End the modal projection history without resetting the retained
    /// mission identities or their pulses.
    pub fn resume_after_modal(&mut self) {
        self.tick = None;
        self.latest.congestion = Congestion::default();
        self.previous = self.latest.clone();
    }
    /// Check whether the sprite timeline has observed.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns true when the sprite timeline has observed.
    pub fn has_observed(&self, tick: u32) -> bool {
        self.tick == Some(tick)
    }
    /// Obtain the retained order for the sprite timeline.
    ///
    /// Returns the retained order.
    pub fn retained_order(&self) -> DescriptorOrder<DescriptorId> {
        self.order.clone()
    }
    /// Commit the order.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    /// - `pass` The pass used by this operation.
    /// - `order` The order to assign or inspect.
    pub fn commit_order(
        &mut self,
        tick: u32,
        pass: SpritePass,
        order: DescriptorOrder<DescriptorId>,
    ) {
        self.commit_order_at(tick, tick, pass, order);
    }

    /// A display callback projects before the interrupt clock increments.
    /// The completed host tick identifies the observation; the earlier
    /// projection tick determines the original alternating pressure gate.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    /// - `projection_tick` The projection tick used by this operation.
    /// - `pass` The pass used by this operation.
    /// - `order` The order to assign or inspect.
    pub(super) fn commit_order_at(
        &mut self, tick: u32, projection_tick: u32, pass: SpritePass,
        order: DescriptorOrder<DescriptorId>,
    ) {
        if !self.has_observed(tick) {
            self.order = order;
            self.previous = std::mem::replace(&mut self.latest, pass.finish(projection_tick));
            self.tick = Some(tick);
        }
    }

    /// Obtain the begin for the sprite timeline.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns the begin.
    pub fn begin(&self, tick: u32) -> SpritePass {
        let state = if self.has_observed(tick) {
            &self.previous
        } else {
            &self.latest
        };
        SpritePass {
            prior: state.congestion,
            pulses: state.pulses.clone(),
            ..SpritePass::default()
        }
    }
    /// Apply the commit operation to the sprite timeline.
    ///
    /// - `tick` The logical tick at which to perform the operation.
    /// - `pass` The pass used by this operation.
    pub fn commit(&mut self, tick: u32, pass: SpritePass) {
        if self.tick != Some(tick) {
            self.previous = std::mem::replace(&mut self.latest, pass.finish(tick));
            self.tick = Some(tick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battlefield::TileRef;
    fn piece(width: i16) -> SpritePiece {
        SpritePiece {
            cull_width: width,
            cull_height: 8,
            x: 0,
            y: 0,
            size: 0,
            tile: TileRef(0),
        }
    }

    #[test]
    fn hud_refresh_updates_health_when_switching_directly_between_live_units() {
        use crate::{
            mission::{Cell, House},
            world::scripts::GameRandom,
        };

        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut timeline = SpriteTimeline::default();
        let mut control = Control::default();
        let mut random = GameRandom::new([62, 160, 19]);
        let wounded = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
        assert!(!world
            .damage_unit(&assets, wounded, 14, false, &mut random)
            .unwrap());
        for site in [Cell { x: 23, y: 26 }, Cell { x: 24, y: 26 }] {
            let id = world.map.at(site).unit.unwrap();
            let actor = world.unit(id).unwrap();
            control.selection = Some(Selection::Unit(id));
            timeline.refresh_hud(&assets, &world, &control);
            assert_eq!(timeline.hud_selection, control.selection);
            let health = timeline.hud_history().unwrap().visible()[0].unwrap();
            assert_eq!(health.current, actor.health);
            assert_eq!(
                health.maximum,
                assets.catalog.fields[actor.kind.id()].stats.max_health
            );
        }
    }

    #[test]
    fn native_modal_capacity_retains_allocated_nodes_and_reuses_releases() {
        let mut order = DescriptorOrder::default();
        let mut descriptors: Vec<_> = (0..MODAL_DESCRIPTOR_CAPACITY + 1)
            .map(|i| (i, Priority::new(i as u8, 0, 0)))
            .collect();
        let full = order.reconcile_bounded(&descriptors, MODAL_DESCRIPTOR_CAPACITY);
        assert_eq!(full.len(), MODAL_DESCRIPTOR_CAPACITY);
        assert!(!full.contains(&MODAL_DESCRIPTOR_CAPACITY));
        let retained = full.to_vec();
        descriptors[0].1 = Priority::new(255, 0, 0);
        assert_eq!(
            order.reconcile_bounded(&descriptors, MODAL_DESCRIPTOR_CAPACITY),
            retained
        );
        descriptors.remove(1);
        let next = order.reconcile_bounded(&descriptors, MODAL_DESCRIPTOR_CAPACITY);
        assert_eq!(next.len(), MODAL_DESCRIPTOR_CAPACITY);
        assert!(next.contains(&MODAL_DESCRIPTOR_CAPACITY));
        assert!(!next.contains(&1));
        assert_eq!(
            next.iter()
                .copied()
                .filter(|&id| id != MODAL_DESCRIPTOR_CAPACITY)
                .collect::<Vec<_>>(),
            retained
                .into_iter()
                .filter(|&id| id != 1)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn native_modal_isolates_mission_identity_and_pulse_history() {
        let mut mission = SpriteTimeline::default();
        assert_eq!(mission.selection_blink(), None);
        let id = DescriptorId::Ui(UiRole::Selection);
        let spec = PulseSpec {
            initial_delay: 2,
            period: 3,
            toggle: true,
        };
        let mut order = mission.retained_order();
        order.reconcile(&[(id, Priority::new(250, 0, 0))]);
        let mut pass = mission.begin(2);
        assert!(pass.descriptor_visible(id, true, Some(spec)));
        for _ in 0..24 {
            assert!(pass.accept(0, piece(16), true));
        }
        mission.commit_order(2, pass, order.clone());
        assert_eq!(mission.selection_blink(), Some((1, false)));
        let saved = mission.clone();
        let mut modal = mission.enter_modal();
        assert_eq!(modal.retained_order(), DescriptorOrder::default());
        assert_eq!(modal.latest.congestion, mission.latest.congestion);
        assert!(modal.latest.pulses.is_empty());
        assert_eq!(modal.selection_blink(), None);
        let mut modal_order = modal.retained_order();
        modal_order.reconcile_bounded(
            &[(
                DescriptorId::Modal(ModalRole::Cursor),
                Priority::new(255, 0, 0),
            )],
            MODAL_DESCRIPTOR_CAPACITY,
        );
        let modal_pass = modal.begin(3);
        modal.commit_order(3, modal_pass, modal_order);
        assert_eq!(mission, saved);
        mission.resume_after_modal();
        assert_eq!(mission.retained_order(), order);
        assert_eq!(mission.latest.pulses, saved.latest.pulses);
        assert_eq!(mission.latest.congestion, Congestion::default());
        assert!(mission.begin(3).descriptor_visible(id, true, Some(spec)));
    }

    #[test]
    fn pressure_is_previous_observation_and_repaints_are_idempotent() {
        let mut timeline = SpriteTimeline::default();
        let mut p = timeline.begin(2);
        for _ in 0..24 {
            assert!(p.accept(0, piece(16), true));
        }
        timeline.commit(2, p);
        let mut repaint = timeline.begin(2);
        for _ in 0..24 {
            assert!(repaint.accept(0, piece(16), true));
        }
        timeline.commit(2, repaint);
        let mut next = timeline.begin(3);
        for i in 0..24 {
            assert_eq!(next.accept(0, piece(16), true), i >= 8);
        }
        timeline.commit(3, next);
        let mut alternate = timeline.begin(4);
        for i in 0..24 {
            assert_eq!(alternate.accept(0, piece(16), true), i < 8 || i >= 16);
        }
    }

    #[test]
    fn native_frame_publication_uses_preincrement_pressure_phase() {
        let mut timeline = SpriteTimeline::default();
        let mut first = timeline.begin(1);
        for _ in 0..24 {
            assert!(first.accept(0, piece(16), true));
        }
        // The completed host tick is odd, but the source projection was
        // performed before its increment, while the counter was even.
        timeline.commit_order_at(1, 0, first, DescriptorOrder::default());
        let mut next = timeline.begin(2);
        for i in 0..24 {
            assert_eq!(next.accept(0, piece(16), true), i >= 8);
        }
        timeline.commit_order_at(2, 1, next, DescriptorOrder::default());
        let mut next = timeline.begin(3);
        for i in 0..24 {
            assert_eq!(next.accept(0, piece(16), true), i < 8 || i >= 16);
        }
    }

    #[test]
    fn protected_pieces_and_band_boundaries_and_output_cap() {
        let mut timeline = SpriteTimeline::default();
        let mut p = timeline.begin(0);
        for _ in 0..24 {
            assert!(p.accept(-31, piece(16), true));
        }
        timeline.commit(0, p);
        let mut p = timeline.begin(1);
        assert!(p.accept(-32, piece(16), true));
        assert!(p.accept(0, piece(16), true));
        assert!(!p.accept(-31, piece(16), true));
        assert!(p.accept(-1, piece(16), false));
        for _ in 0..77 {
            assert!(p.accept(64, piece(8), false));
        }
        assert!(p.full());
        assert!(!p.accept(96, piece(8), false));
        assert_eq!(p.emitted(), PIECE_CAPACITY);
    }
}
