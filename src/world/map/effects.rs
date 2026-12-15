//! Native sprite-animation lifetime. AEDA/B224 use a source clip stream,
//! newest-first logical list and one transition per elapsed interval.
use super::{WorldMap, ANIMATION_CAPACITY};
use crate::{
    battlefield::{
        sprites::{FieldImage, SharedSpriteBank, SharedSpriteImages, SpriteImageUpdate, SpritePriority},
        BattlefieldAssets,
    },
    mission::{Cell, House},
    world::{combat::ImpactCue, geometry::Position, BuildingId, Unit, UnitId},
};
use std::collections::BTreeMap;

/// The shared mission budget includes eleven persistent interface roles.
/// Modal screens have an independent budget; they do not own these seats.
pub const MISSION_DESCRIPTOR_CAPACITY: usize = 208;
/// Persistent UI count used to bound this operation.
const PERSISTENT_UI_COUNT: usize = 11;

/// The possible mission sprite values used by effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MissionSprite {
    /// The body alternative for mission sprite.
    Body(UnitId),
    /// The secondary alternative for mission sprite.
    Secondary(UnitId),
    /// The marker alternative for mission sprite.
    Marker(BuildingId),
    /// The effect alternative for mission sprite.
    Effect(u64),
    /// The result flag alternative for mission sprite.
    ResultFlag,
}

/// The sprite admission used by the effects module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpriteAdmission {
    /// The publication stored for this sprite admission.
    publication: u64,
    /// The slot index to inspect or use.
    slot: usize,
}

/// Admission is an event, not a property of the final rendered snapshot.
/// A rejected object cannot appear merely because some other object exits
/// before the next observation. Stable logical identities are never recycled.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SpriteResidency {
    /// The admitted stored for this sprite residency.
    admitted: BTreeMap<MissionSprite, SpriteAdmission>,
    /// The released slots stored for this sprite residency.
    released_slots: Vec<usize>,
    /// The keys stored for this sprite residency.
    keys: BTreeMap<MissionSprite, SpritePriority>,
    /// The order to assign or inspect.
    order: Vec<MissionSprite>,
    /// The next publication stored for this sprite residency.
    next_publication: u64,
    /// The frigate variant associated with this sprite residency, when present.
    frigate_variant: Option<u8>,
    /// The shared sprite images stored for this sprite residency.
    shared_sprite_images: SharedSpriteImages,
    /// The image updates associated with this sprite residency, when present.
    image_updates: Option<Vec<SpriteImageUpdate>>,
}
impl SpriteResidency {
    /// Select the shared image.
    ///
    /// - `slot` The slot index to inspect or use.
    fn select_shared_image(&mut self, slot: u16) {
        let Some(bank) = SharedSpriteBank::for_slot(slot) else { return };
        self.shared_sprite_images.select(slot);
        self.stage_image(SpriteImageUpdate::Shared { bank, slot });
    }

    /// Select the frigate image.
    ///
    /// - `variant` The variant used by this operation.
    fn select_frigate_image(&mut self, variant: u8) {
        self.frigate_variant = Some(variant);
        self.stage_image(SpriteImageUpdate::Frigate(variant));
    }

    /// Stage the image.
    ///
    /// - `update` The update used by this operation.
    fn stage_image(&mut self, update: SpriteImageUpdate) {
        if let Some(updates) = &mut self.image_updates {
            updates.push(update);
        }
    }

    /// Obtain the admit for the sprite residency.
    ///
    /// - `identity` The identity used by this operation.
    /// - `key` The key or lookup key to resolve.
    ///
    /// Returns the admit if it is available.
    fn admit(&mut self, identity: MissionSprite, key: SpritePriority) -> Option<u64> {
        debug_assert!(!self.admitted.contains_key(&identity));
        if self.admitted.len() + PERSISTENT_UI_COUNT >= MISSION_DESCRIPTOR_CAPACITY {
            return None;
        }
        let publication = self.next_publication;
        self.next_publication += 1;
        let slot = self.released_slots.pop().unwrap_or(self.admitted.len() + PERSISTENT_UI_COUNT);
        self.admitted.insert(identity, SpriteAdmission { publication, slot });
        self.keys.insert(identity, key);
        // The eleven permanent UI roles have higher classes than every
        // stock mission actor/effect/marker. Source insertion after that
        // head walks right until the first strictly lower successor.
        // Existing keys need not be sorted: stop at that first successor.
        let at = self.order.iter().position(|id| key > self.keys[id])
            .unwrap_or(self.order.len());
        self.order.insert(at, identity);
        Some(publication)
    }
    /// Update the key.
    ///
    /// - `identity` The identity used by this operation.
    /// - `key` The key or lookup key to resolve.
    fn update_key(&mut self, identity: MissionSprite, key: SpritePriority) {
        if let Some(existing) = self.keys.get_mut(&identity) {
            *existing = key;
        }
    }
    /// Release the sprite residency.
    ///
    /// - `identity` The identity used by this operation.
    ///
    /// Returns whether the release test or action succeeded.
    fn release(&mut self, identity: MissionSprite) -> bool {
        let Some(admission) = self.admitted.remove(&identity) else { return false };
        self.released_slots.push(admission.slot);
        self.keys.remove(&identity);
        self.order.retain(|id| *id != identity);
        true
    }
    /// Obtain the publication for the sprite residency.
    ///
    /// - `identity` The identity used by this operation.
    ///
    /// Returns the publication if it is available.
    fn publication(&self, identity: MissionSprite) -> Option<u64> {
        self.admitted.get(&identity).map(|admission| admission.publication)
    }
}


/// The sprite animation used by the effects module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteAnimation {
    /// Identity of the active clip, independent of recycled source storage.
    pub id: u64,
    /// Order of descriptor allocation, including replacement frames.
    pub publication: Option<u64>,
    /// The effect stored for this sprite animation.
    pub effect: u16,
    /// The position at which to perform the operation.
    pub position: Position,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The slot index to inspect or use.
    pub slot: u16,
    /// The remaining stored for this sprite animation.
    pub remaining: i16,
    /// Frame index recorded for this sprite animation.
    pub frame_index: usize,
}

impl WorldMap {
    /// Obtain the sprite animations for the world map.
    ///
    /// Returns the sprite animations.
    pub fn sprite_animations(&self) -> &[SpriteAnimation] {
        &self.sprite_animations
    }

    /// Retained publication identity; None means no drawable allocation.
    ///
    /// - `identity` The identity used by this operation.
    ///
    /// Returns the sprite publication if it is available.
    pub fn sprite_publication(&self, identity: MissionSprite) -> Option<u64> {
        self.sprite_residency.publication(identity)
    }

    /// Retained world order, excluding the permanent interface roles.
    ///
    /// Returns the sprite order.
    pub fn sprite_order(&self) -> &[MissionSprite] {
        &self.sprite_residency.order
    }

    /// The selected frigate image outlives its drawable and is available to
    /// the next display publication, even if the actor has been released.
    ///
    /// Returns the frigate variant if it is available.
    pub(crate) fn frigate_variant(&self) -> Option<u8> {
        self.sprite_residency.frigate_variant
    }

    /// Obtain the shared sprite images for the world map.
    ///
    /// Returns the shared sprite images.
    pub(crate) fn shared_sprite_images(&self) -> SharedSpriteImages {
        self.sprite_residency.shared_sprite_images
    }

    /// Obtain the pending sprite images for the world map.
    ///
    /// Returns the pending sprite images.
    pub(crate) fn pending_sprite_images(&self) -> usize {
        self.sprite_residency.image_updates.as_ref().map_or(0, Vec::len)
    }

    /// Take the sprite images.
    ///
    /// Returns the collection of sprite images.
    pub(crate) fn take_sprite_images(&mut self) -> Vec<SpriteImageUpdate> {
        std::mem::take(self.sprite_residency.image_updates.get_or_insert_with(Vec::new))
    }

    /// Stage the mission image.
    ///
    /// - `update` The update used by this operation.
    pub(in crate::world) fn stage_mission_image(&mut self, update: SpriteImageUpdate) {
        self.sprite_residency.stage_image(update);
    }

    /// Restore the common frigate graphics.
    pub(in crate::world) fn restore_common_frigate_graphics(&mut self) {
        // The common mission art restores the docked image to the shared
        // frigate bank before any modal-specific image refresh.
        self.sprite_residency.select_frigate_image(3);
    }

    /// Select the frigate graphic.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `image` The image used by this operation.
    pub(in crate::world) fn select_frigate_graphic(&mut self, id: UnitId, image: FieldImage) {
        if let FieldImage::Frigate { variant, .. } = image {
            if self.sprite_publication(MissionSprite::Body(id)).is_some() {
                self.sprite_residency.select_frigate_image(variant);
            }
        }
    }

    /// Refresh the field graphic.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `image` The image used by this operation.
    pub(in crate::world) fn refresh_field_graphic(&mut self, id: UnitId, image: FieldImage) {
        if let FieldImage::Slot(slot) = image {
            if self.sprite_publication(MissionSprite::Body(id)).is_some() {
                self.sprite_residency.select_shared_image(slot);
            }
        }
        self.select_frigate_graphic(id, image);
    }

    /// Obtain the admit building marker for the world map.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `key` The key or lookup key to resolve.
    ///
    /// Returns the admit building marker if it is available.
    pub(in crate::world) fn admit_building_marker(&mut self, id: BuildingId, key: SpritePriority) -> Option<u64> {
        self.sprite_residency.admit(MissionSprite::Marker(id), key)
    }

    /// Update the building marker key.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `key` The key or lookup key to resolve.
    pub(in crate::world) fn update_building_marker_key(&mut self, id: BuildingId, key: SpritePriority) {
        self.sprite_residency.update_key(MissionSprite::Marker(id), key);
    }

    /// Check the marker blocks adjacent panel refresh condition for the world map.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the marker blocks adjacent panel refresh test or action succeeded.
    pub(in crate::world) fn marker_blocks_adjacent_panel_refresh(&self, id: BuildingId) -> bool {
        self.sprite_residency.admitted.get(&MissionSprite::Marker(id)).is_some_and(|admission| {
            // The retained marker slot alternates between eight-slot
            // groups. The mission list starts six slots before the first
            // group that permits its neighbor's ordinary panel refresh.
            ((admission.slot + 2) / 8) % 2 == 0
        })
    }

    /// Release the building marker.
    ///
    /// - `id` The identity of the structure involved in the operation.
    pub(in crate::world) fn release_building_marker(&mut self, id: BuildingId) {
        self.sprite_residency.release(MissionSprite::Marker(id));
    }

    /// Check the admit result flag condition for the world map.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `units` The units used by this operation.
    /// - `flag` The flag used by this operation.
    ///
    /// Returns whether the admit result flag test or action succeeded.
    pub(in crate::world) fn admit_result_flag(
        &mut self,
        assets: &crate::assets::GameAssets,
        units: &[Unit],
        flag: &crate::campaign::FlagMotion,
    ) -> bool {
        self.refresh_field_keys(&assets.battlefield, units);
        self.sprite_residency.admit(MissionSprite::ResultFlag, flag.priority(&assets.campaign.flag)).is_some()
    }

    /// Update the result flag.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub(in crate::world) fn update_result_flag(&mut self, assets: &crate::assets::GameAssets, flag: &crate::campaign::FlagMotion) {
        self.sprite_residency.update_key(MissionSprite::ResultFlag, flag.priority(&assets.campaign.flag));
    }

    /// Release the result flag.
    pub(in crate::world) fn release_result_flag(&mut self) {
        self.sprite_residency.release(MissionSprite::ResultFlag);
    }

    /// Sample retained field payloads at an allocation boundary, never
    /// resorting already linked identities. A move or image change may
    /// cross other keys without moving its descriptor in the list.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `units` The units used by this operation.
    pub(in crate::world) fn refresh_field_keys(&mut self, battlefield: &BattlefieldAssets, units: &[Unit]) {
        let sprites = &battlefield.sprites;
        for unit in units.iter().filter(|u| u.allocated()) {
            // Hidden payloads keep the source coordinate of their last
            // placement attempt or facility interior, without map occupancy.
            let y = unit.script_position().y;
            let class = unit.sprite_priority_class;
            if let Some((frame, _)) = sprites.field_frame(unit.sprite) {
                self.sprite_residency.update_key(MissionSprite::Body(unit.id), SpritePriority::for_frame(class, y, frame));
            }
            if unit.kind.id() == 16 {
                if let Some(frame) = unit.spice.terrain_sprite.frame(sprites) {
                    self.sprite_residency.update_key(MissionSprite::Secondary(unit.id), SpritePriority::for_frame(class, y, frame));
                }
            }
        }
    }

    /// The hidden harvester secondary is allocated first with its own
    /// class. The body constructor then changes the shared payload class
    /// before inserting its base descriptor, not the refreshed pose.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `units` The units used by this operation.
    /// - `unit` The field unit to inspect or update.
    /// - `with_harvester_secondary` Whether with harvester secondary applies to this operation.
    pub(in crate::world) fn admit_field_sprites(
        &mut self,
        battlefield: &BattlefieldAssets,
        units: &[Unit],
        unit: &Unit,
        with_harvester_secondary: bool,
    ) {
        self.refresh_field_keys(battlefield, units);
        let sprites = &battlefield.sprites;
        let y = unit.script_position().y;
        let secondary = MissionSprite::Secondary(unit.id);
        if with_harvester_secondary && unit.kind.id() == 16 {
            let slot = &sprites.slots[0xdf];
            if let Some(frame) = &slot.frame {
                self.sprite_residency.admit(secondary, SpritePriority::for_frame(slot.class, y, frame));
                self.sprite_residency.update_key(secondary, SpritePriority::for_frame(unit.sprite_priority_class, y, frame));
            }
        }
        let selector = battlefield.animations.fields[unit.kind.id()].base;
        let base = &sprites.slots[usize::from(selector)];
        // The base image upload happens before allocation, even if no
        // descriptor is available. A successful post-init can replace it.
        self.sprite_residency.select_shared_image(selector);
        if matches!(unit.sprite.image, FieldImage::Frigate { .. }) {
            self.sprite_residency.select_frigate_image(0);
        }
        if let Some(frame) = &base.frame {
            self.sprite_residency.admit(MissionSprite::Body(unit.id), SpritePriority::for_frame(base.class, y, frame));
        }
        self.refresh_field_graphic(unit.id, unit.sprite.image);
    }

    /// Release the field sprites.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    pub(in crate::world) fn release_field_sprites(&mut self, id: UnitId) {
        self.sprite_residency.release(MissionSprite::Body(id));
        self.sprite_residency.release(MissionSprite::Secondary(id));
    }

    /// Start the sprite animation.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `cue` The cue used by this operation.
    pub(in crate::world) fn start_sprite_animation(
        &mut self,
        battlefield: &BattlefieldAssets,
        cue: ImpactCue,
    ) {
        let Some(frame) = battlefield
            .animations
            .sprite_clips
            .get(usize::from(cue.effect))
            .and_then(|c| c.frames.first())
        else {
            return;
        };
        if frame.duration <= 0
            || self.sprite_animations.len() + self.construction_animations.len()
                >= ANIMATION_CAPACITY
        {
            return;
        }
        // The first successful AEDA insertion returns zero, although it
        // links an active node. AF64 therefore cannot change its duration.
        let remaining = if self.sprite_animations.is_empty() {
            frame.duration
        } else {
            cue.duration.map_or(frame.duration, |n| n as i16)
        };
        let id = self.next_sprite_animation;
        self.next_sprite_animation += 1;
        let slot = &battlefield.sprites.slots[usize::from(frame.id)];
        // The image upload precedes drawable allocation and survives its failure.
        self.sprite_residency.select_shared_image(frame.id);
        let publication = slot.frame.as_ref().and_then(|image| {
            self.sprite_residency.admit(MissionSprite::Effect(id),
                SpritePriority::for_frame(slot.class, cue.position.y, image))
        });
        // When the source graphics pool is empty its raw return may alias
        // non-descriptor memory. Keep the logical clip lifetime but do not
        // fabricate a drawable identity or retry it at display time.
        self.sprite_animations.push(SpriteAnimation {
            id,
            publication,
            effect: cue.effect,
            position: cue.position,
            owner: cue.owner,
            slot: frame.id,
            remaining,
            frame_index: 0,
        });
    }

    /// Advance the sprite animations.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(in crate::world) fn advance_sprite_animations(
        &mut self,
        battlefield: &BattlefieldAssets,
        elapsed: u16,
    ) {
        // The signed nonpositive elapsed fallback reads the current head.
        let delta = if (elapsed as i16) <= 0 {
            self.sprite_animations
                .last()
                .map_or(elapsed as i16, |a| a.remaining)
        } else {
            elapsed as i16
        };
        // B224 walks the newest node first. Each replacement is a fresh
        // descriptor allocation, so its order is not the clip's age.
        let residency = &mut self.sprite_residency;
        self.sprite_animations.reverse();
        self.sprite_animations.retain_mut(|a| {
            let old = a.remaining;
            a.remaining = old.wrapping_sub(delta);
            if old > delta {
                return true;
            }
            let identity = MissionSprite::Effect(a.id);
            let had_descriptor = residency.release(identity);
            let Some(frame) = battlefield.animations.sprite_clips[usize::from(a.effect)]
                .frames
                .get(a.frame_index + 1)
            else {
                // coverage-exclude-start: Decoded sprite clips end with a terminator. Only positive-duration frames can stay active for another visit.
                return false;
                // coverage-exclude-end
            };
            if frame.duration <= 0 || (frame.id as i16) < 0 {
                return false;
            }
            a.frame_index += 1;
            let slot = &battlefield.sprites.slots[usize::from(frame.id)];
            a.publication = if had_descriptor {
                residency.select_shared_image(frame.id);
                slot.frame.as_ref().and_then(|image| residency.admit(identity,
                    SpritePriority::for_frame(slot.class, a.position.y, image)))
            } else { None };
            a.remaining = frame.duration;
            a.slot = frame.id;
            // B224's replacement descriptor receives owner zero, not
            // the original owner's palette selector.
            a.owner = House::Harkonnen;
            true
        });
        // Keep the public logical clip list in insertion order.
        self.sprite_animations.reverse();
    }

    /// Placement removes all sprite effects in the original centered cell,
    /// and the tile-animation entry rooted at that cell.
    ///
    /// - `cell` The map cell to inspect or update.
    pub(in crate::world) fn remove_animations_at(&mut self, cell: Cell) {
        let residency = &mut self.sprite_residency;
        self.sprite_animations.retain(|a| {
            if a.position.cell() == Some(cell) {
                residency.release(MissionSprite::Effect(a.id));
                false
            } else {
                true
            }
        });
        self.construction_animations.retain(|a| a.origin != cell);
    }
}

impl crate::world::World {
    /// Run both visual clocks at the mission tail. Replacement frames
    /// enter the drawable list against the live field keys at this phase.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub fn advance_visual_animations(&mut self, assets: &crate::assets::GameAssets, elapsed: u16) {
        self.map.refresh_field_keys(&assets.battlefield, &self.units);
        self.map.advance_sprite_animations(&assets.battlefield, elapsed);
        self.map.advance_construction_animations(&assets.battlefield, elapsed);
    }

    /// Reserve the result flag's drawable before any ceremony actor pass.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    ///
    /// Returns whether the admit result flag test or action succeeded.
    pub fn admit_result_flag(&mut self, assets: &crate::assets::GameAssets, flag: &crate::campaign::FlagMotion) -> bool {
        self.map.admit_result_flag(assets, &self.units, flag)
    }

    /// Change the live ordering key without relinking the resident.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub fn update_result_flag(&mut self, assets: &crate::assets::GameAssets, flag: &crate::campaign::FlagMotion) {
        self.map.update_result_flag(assets, flag);
    }

    /// Retire the ceremony drawable when leaving the battlefield.
    pub fn release_result_flag(&mut self) {
        self.map.release_result_flag();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presentation::live::{render::render_battlefield, Camera},
        world::{control::Control, World},
    };

    #[test]
    fn native_descriptor_relinks_against_live_unsorted_keys_before_display() {
        let a = MissionSprite::Effect(1);
        let b = MissionSprite::Effect(2);
        let c = MissionSprite::Effect(3);
        let d = MissionSprite::Effect(4);
        let key = |y| SpritePriority::new(8, y, 0);
        let mut resident = SpriteResidency::default();
        resident.admit(a, key(30));
        resident.admit(b, key(10));
        assert_eq!(resident.order, [a, b]);
        // Existing descriptors cross without being relinked.
        resident.update_key(a, key(5));
        resident.update_key(b, key(40));
        resident.admit(c, key(20));
        assert_eq!(resident.order, [c, a, b]);
        // An equal successor precedes the new allocation, but later
        // high keys are not globally sorted around lower predecessors.
        resident.admit(d, key(20));
        assert_eq!(resident.order, [c, d, a, b]);
        resident.update_key(c, key(0));
        assert_eq!(resident.order, [c, d, a, b]);
        let generation = resident.publication(d).unwrap();
        assert!(resident.release(d));
        assert_eq!(resident.order, [c, a, b]);
        assert!(resident.admit(d, key(50)).unwrap() > generation);
        assert_eq!(resident.order, [d, c, a, b]);
    }

    #[test]
    fn native_descriptor_hidden_harvester_image_controls_later_admission() {
        use crate::{
            mission::{FieldKind, Heading, MissionDefinition, Order, Setup},
            world::{allocation::FieldPresence, scripts::GameRandom, UnitLocation},
        };
        let mut assets = crate::test_fixtures::assets();
        let sprites = &mut assets.battlefield.sprites;
        sprites.secondary[10].pieces[0].y = -6;
        sprites.slots[usize::from(assets.battlefield.animations.fields[9].base)]
            .frame.as_mut().unwrap().pieces[0].y = -10;
        let harvester = usize::from(assets.battlefield.animations.fields[16].base);
        for slot in &mut sprites.slots[harvester..harvester + 8] {
            slot.frame.as_mut().unwrap().pieces[0].y = -14;
        }
        for frame in &mut sprites.tanks {
            frame.pieces[0].y = -10;
        }
        let site = Cell::new(24, 24).unwrap();
        let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 1).unwrap();
        mission.setup.retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        let mut w = World::initialize(mission, &assets.catalog, &assets.battlefield,
            &assets.world_rules, &assets.programs).unwrap();
        assert!(!matches!(w.map.spice_class(&assets, site), 8 | 9));
        assert!(w.map.change_spice(&assets, site, 1));
        let mut rng = GameRandom::new([0, 6, 0]);
        let id = w.create_positioned_ground(&assets, House::Atreides, FieldKind::from_id(16).unwrap(),
            site, Heading::from_byte(64), FieldPresence::Deployed, &mut rng).unwrap().unwrap();
        w.request_combat_order(&assets, id, Order::Return as u16).unwrap();
        let secondary = MissionSprite::Secondary(id);
        let body = MissionSprite::Body(id);
        let publication = w.map.sprite_publication(secondary);
        w.tick_unit_animation(&assets, id).unwrap();
        let shown = w.unit(id).unwrap().spice.terrain_sprite.visible_frame().unwrap();
        assert_eq!(shown, 10);
        w.request_combat_order(&assets, id, Order::Stop as u16).unwrap();
        w.tick_unit_animation(&assets, id).unwrap(); // finish display delay
        w.tick_unit_animation(&assets, id).unwrap(); // source hide
        assert!(w.unit(id).unwrap().spice.terrain_sprite.visible_frame().is_none());
        w.suspend_payload(&assets, id, UnitLocation::Reserve).unwrap();
        let hidden = w.unit(id).unwrap().spice.terrain_sprite;
        assert_eq!(hidden.retained_frame(), Some(shown));
        assert!(hidden.visible_frame().is_none());
        assert_eq!(w.map.sprite_publication(secondary), publication);
        let tank = w.create_transport_actor(&assets, House::Atreides,
            FieldKind::from_id(9).unwrap(), UnitLocation::Reserve,
            Heading::from_byte(0), &mut rng).unwrap().unwrap();
        // At the off-map coordinate the retained secondary offset wraps
        // above the tank. Its constructor frame would sort below the tank.
        assert_eq!(w.map.sprite_order(), &[secondary, MissionSprite::Body(tank), body]);
        // A return-order harvester redeployed on spice may publish a
        // new frame immediately. Use an admissible non-spice destination
        // to exercise preservation of the last hidden image instead.
        let margin = w.map.region.margin();
        let end = 64 - margin;
        let destination = (margin..end).flat_map(|y| (margin..end).map(move |x| Cell { x, y }))
            .find(|&c| !matches!(w.map.spice_class(&assets, c), 8 | 9)
                && w.cargo_placement(&assets, id, c).unwrap()).unwrap();
        assert!(w.deploy_payload(&assets, id, destination, Heading::from_byte(64)).unwrap());
        assert_eq!(w.map.sprite_publication(secondary), publication);
        let state = w.unit(id).unwrap().spice.terrain_sprite;
        assert!(state.visible_frame().is_none());
        assert_eq!(state.retained_frame(), Some(shown));
        assert_eq!(w.map.sprite_order(), &[secondary, MissionSprite::Body(tank), body]);
    }

    #[test]
    fn native_descriptor_mission_order_survives_unobserved_movement() {
        use crate::{
            mission::{FieldKind, Heading, MissionDefinition, Setup},
            presentation::live::{navigation::Navigation, observe_battlefield,
                projection::{DescriptorId, SpriteTimeline}},
            world::{scripts::GameRandom, UnitLocation},
        };
        let assets = crate::test_fixtures::assets();
        let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
        mission.setup.retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        let mut w = World::initialize(mission, &assets.catalog, &assets.battlefield,
            &assets.world_rules, &assets.programs).unwrap();
        let mut rng = GameRandom::new([0, 6, 0]);
        let kind = FieldKind::from_id(0).unwrap();
        let pos = |y| Position::center(Cell { x: 24, y });
        let spawn = |w: &mut World, rng: &mut GameRandom, y| {
            w.create_transport_actor(&assets, House::Atreides, kind,
                UnitLocation::Deployed(pos(y)), Heading::from_byte(0), rng)
                .unwrap().unwrap()
        };
        let a = spawn(&mut w, &mut rng, 30);
        let b = spawn(&mut w, &mut rng, 10);
        assert_eq!(w.map.sprite_order(), &[MissionSprite::Body(a), MissionSprite::Body(b)]);
        // Simulate two completed air movements before the next draw.
        w.units[a.0].location = UnitLocation::Deployed(pos(5));
        w.units[b.0].location = UnitLocation::Deployed(pos(40));
        let c = spawn(&mut w, &mut rng, 20);
        assert_eq!(w.map.sprite_order(), &[MissionSprite::Body(c), MissionSprite::Body(a), MissionSprite::Body(b)]);
        // Later movement cannot change the order chosen when c was born.
        w.units[c.0].location = UnitLocation::Deployed(pos(1));
        let mut timeline = SpriteTimeline::default();
        let camera = Camera::new(&w);
        let nav = Navigation::new((0, 0));
        observe_battlefield(&assets, &w, camera, &Control::default(), &nav, 0, &mut timeline, 1);
        let order = timeline.retained_order();
        assert_eq!(&order.identities()[11..], &[DescriptorId::UnitBody(c), DescriptorId::UnitBody(a), DescriptorId::UnitBody(b)]);
        w.release_unit(&assets, a).unwrap();
        assert_eq!(w.map.sprite_order(), &[MissionSprite::Body(c), MissionSprite::Body(b)]);
    }

    #[test]
    fn native_indicator_competes_with_fields_and_effects_before_display() {
        use crate::{
            mission::{FieldKind, Heading},
            presentation::live::{navigation::Navigation, observe_battlefield,
                projection::{DescriptorId, SpriteTimeline}},
            world::{construction::status::{IndicatorMode, Marker}, scripts::GameRandom, UnitLocation},
        };
        let assets = crate::test_fixtures::assets();
        let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let yard = w.buildings().iter().find(|b| b.owner == House::Atreides && b.kind.id() == 8).unwrap().id;
        let mut rng = GameRandom::new([0, 6, 0]);
        let mut reserve = Vec::new();
        while w.map.sprite_residency.admitted.len() < 60 {
            reserve.push(w.create_transport_actor(&assets, House::Atreides,
                FieldKind::from_id(9).unwrap(), UnitLocation::Reserve,
                Heading::from_byte(0), &mut rng).unwrap().unwrap());
        }
        let cue = ImpactCue { effect: 21, position: Position::center(Cell { x: 28, y: 28 }),
            owner: House::Atreides, duration: None };
        while w.map.sprite_residency.admitted.len() + PERSISTENT_UI_COUNT + 1 < MISSION_DESCRIPTOR_CAPACITY {
            w.map.start_sprite_animation(&assets.battlefield, cue);
        }
        w.set_building_repair(&assets, yard, true).unwrap();
        let first = w.published_building_indicator(yard).unwrap();
        assert_eq!(first.0, Marker::Repair(3));
        assert_eq!(first.1, 7);
        w.map.start_sprite_animation(&assets.battlefield, cue);
        assert!(w.map.sprite_animations.last().unwrap().publication.is_none());
        let mut timeline = SpriteTimeline::default();
        let camera = Camera::new(&w);
        let ctl = Control::default();
        let nav = Navigation::new((0,0));
        observe_battlefield(&assets, &w, camera, &ctl, &nav, 0, &mut timeline, 0);
        assert!(timeline.retained_order().contains(DescriptorId::BuildingMarker(yard, first.2)));
        w.show_building_indicator(&assets, yard, Marker::Ready(3));
        assert_eq!(w.published_building_indicator(yard), Some((Marker::Ready(3), 7, first.2)));
        w.clear_building_indicator_mode(yard, IndicatorMode::Power);
        assert!(w.published_building_indicator(yard).is_some());
        // Clearing the older Repair latch retires the shared Ready image.
        w.set_building_repair(&assets, yard, false).unwrap();
        assert!(w.published_building_indicator(yard).is_none());
        w.map.start_sprite_animation(&assets.battlefield, cue);
        assert!(w.map.sprite_animations.last().unwrap().publication.is_some());
        w.show_building_indicator(&assets, yard, Marker::Ready(3));
        assert!(w.published_building_indicator(yard).is_none());
        w.release_unit(&assets, reserve[0]).unwrap();
        w.show_building_indicator(&assets, yard, Marker::Ready(3));
        assert!(w.published_building_indicator(yard).is_none(), "refused marker must not retry");
        w.clear_building_indicator_mode(yard, IndicatorMode::Ready);
        w.show_building_indicator(&assets, yard, Marker::Ready(3));
        let fresh = w.published_building_indicator(yard).unwrap();
        assert_eq!(fresh.1, 6);
        assert!(fresh.2 > first.2);
        observe_battlefield(&assets, &w, camera, &ctl, &nav, 0, &mut timeline, 1);
        assert!(!timeline.retained_order().contains(DescriptorId::BuildingMarker(yard, first.2)));
        assert!(timeline.retained_order().contains(DescriptorId::BuildingMarker(yard, fresh.2)));
        let hp = w.building(yard).unwrap().health;
        w.damage_building(&assets, yard, hp).unwrap();
        assert_eq!(w.map.sprite_publication(MissionSprite::Marker(yard)), None);
        assert_eq!(w.building(yard).unwrap().construction.indicator, Default::default());
        w.map.start_sprite_animation(&assets.battlefield, cue);
        assert!(w.map.sprite_animations.last().unwrap().publication.is_some());
    }

    #[test]
    fn native_descriptor_admission_detached_position_controls_later_allocation() {
        use crate::{
            mission::{FieldKind, Heading, MissionDefinition, Setup},
            world::{scripts::GameRandom, UnitLocation},
        };
        let assets = crate::test_fixtures::assets();
        for kind in [7, 16] {
            let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
            mission.setup.retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
            let mut w = World::initialize(mission, &assets.catalog, &assets.battlefield,
                &assets.world_rules, &assets.programs).unwrap();
            let mut rng = GameRandom::new([0, 6, 0]);
            let field_kind = FieldKind::from_id(kind).unwrap();
            let first = w.create_transport_actor(&assets, House::Atreides, field_kind,
                UnitLocation::Reserve, Heading::from_byte(0), &mut rng).unwrap().unwrap();
            let blocked = Cell { x: 31, y: 28 };
            w.map.at_mut(blocked).ground = 100;
            assert!(!w.cargo_placement(&assets, first, blocked).unwrap());
            let body = MissionSprite::Body(first);
            let publication = w.map.sprite_publication(body).unwrap();
            let secondary = MissionSprite::Secondary(first);
            let secondary_publication = w.map.sprite_publication(secondary);
            assert!(!w.deploy_payload(&assets, first, blocked, Heading::from_byte(0)).unwrap());
            let unit = w.unit(first).unwrap();
            assert!(unit.position().is_none());
            assert_eq!(unit.script_position(), Position::center(blocked));
            assert_ne!(w.map.at(blocked).unit, Some(first));
            let sprites = &assets.battlefield.sprites;
            let (frame, _) = sprites.field_frame(unit.sprite).unwrap();
            let expected = SpritePriority::for_frame(unit.sprite_priority_class, unit.script_position().y, frame);
            let expected_secondary = unit.spice.terrain_sprite.frame(sprites)
                .map(|frame| SpritePriority::for_frame(unit.sprite_priority_class, unit.script_position().y, frame));
            let next = w.create_transport_actor(&assets, House::Atreides, field_kind,
                UnitLocation::Reserve, Heading::from_byte(0), &mut rng).unwrap().unwrap();
            assert_eq!(w.map.sprite_residency.keys[&body], expected);
            assert_eq!(w.map.sprite_publication(body), Some(publication));
            if kind == 16 {
                assert_eq!(w.map.sprite_residency.keys[&secondary], expected_secondary.unwrap());
                assert_eq!(w.map.sprite_publication(secondary), secondary_publication);
            }
            w.release_unit(&assets, first).unwrap();
            assert_eq!(w.map.sprite_publication(body), None);
            assert_eq!(w.map.sprite_publication(secondary), None);
            assert!(w.map.sprite_publication(MissionSprite::Body(next)).is_some());
        }
    }

    #[test]
    fn native_descriptor_admission_reserve_and_rejection_are_transactional() {
        use crate::{
            mission::{FieldKind, Heading},
            presentation::live::{
                navigation::Navigation, observe_battlefield,
                projection::{DescriptorId, SpriteTimeline},
            },
            world::{scripts::GameRandom, UnitLocation},
        };
        let assets = crate::test_fixtures::assets();
        let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut rng = GameRandom::new([0, 6, 0]);
        let tank = FieldKind::from_id(9).unwrap();
        let mut reserve = Vec::new();
        while w.map.sprite_residency.admitted.len() < 60 {
            reserve.push(w.create_transport_actor(
                &assets, House::Atreides, tank, UnitLocation::Reserve,
                Heading::from_byte(0), &mut rng,
            ).unwrap().unwrap());
        }
        let site = Cell { x: 28, y: 28 };
        let cue = |effect| ImpactCue {
            effect, position: Position::center(site),
            owner: House::Atreides, duration: None,
        };
        while w.map.sprite_residency.admitted.len() + PERSISTENT_UI_COUNT + 1
            < MISSION_DESCRIPTOR_CAPACITY {
            let previous = w.map.sprite_animations.len();
            w.map.start_sprite_animation(&assets.battlefield, cue(21));
            assert_eq!(w.map.sprite_animations.len(), previous + 1);
        }
        let before = w.clone();
        let h = w.create_transport_actor(
            &assets, House::Atreides, FieldKind::from_id(16).unwrap(),
            UnitLocation::Reserve, Heading::from_byte(0), &mut rng,
        ).unwrap().unwrap();
        assert!(w.map.sprite_publication(MissionSprite::Secondary(h)).is_some());
        assert_eq!(w.map.sprite_publication(MissionSprite::Body(h)), None);
        assert_eq!(before.map.sprite_publication(MissionSprite::Secondary(h)), None);
        assert_eq!(before.map.sprite_residency.admitted.len() + 1, w.map.sprite_residency.admitted.len());
        // A missing secondary is a no-op even if its actor continues
        // ticking an animation. Releasing a seat must not resurrect it.
        let absent = w.create_transport_actor(
            &assets, House::Atreides, FieldKind::from_id(16).unwrap(),
            UnitLocation::Reserve, Heading::from_byte(0), &mut rng,
        ).unwrap().unwrap();
        assert_eq!(w.map.sprite_publication(MissionSprite::Secondary(absent)), None);
        assert_eq!(w.map.sprite_publication(MissionSprite::Body(absent)), None);
        let field = (16..48).flat_map(|y| (16..48).map(move |x| Cell { x, y }))
            .find(|&c| w.map.at(c).building.is_none()
                && w.map.at(c).unit.is_none() && matches!(w.map.spice_class(&assets, c), 8 | 9))
            .expect("stock spice site");
        w.units[absent.0].location = UnitLocation::Deployed(Position::center(field));
        w.units[absent.0].order = crate::mission::Order::Return;
        w.tick_unit_animation(&assets, absent).unwrap();
        assert_eq!(w.unit(absent).unwrap().animation_frame, 1);
        assert_eq!(w.unit(absent).unwrap().spice.terrain_sprite, Default::default());
        w.units[absent.0].location = UnitLocation::Reserve;
        w.release_unit(&assets, absent).unwrap();
        w.map.start_sprite_animation(&assets.battlefield, cue(6));
        let rejected = w.map.sprite_animations.last().unwrap().id;
        assert_eq!(w.map.sprite_publication(MissionSprite::Effect(rejected)), None);
        let freed = reserve[0];
        let last_admitted = w.map.sprite_publication(MissionSprite::Secondary(h)).unwrap();
        w.release_unit(&assets, freed).unwrap();
        assert_eq!(w.map.sprite_publication(MissionSprite::Body(freed)), None);
        w.map.advance_sprite_animations(&assets.battlefield, 20);
        let clip = w.map.sprite_animations.iter().find(|a| a.id == rejected).unwrap();
        assert_eq!(clip.frame_index, 1);
        assert_eq!(clip.publication, None);
        assert_eq!(w.map.sprite_publication(MissionSprite::Body(h)), None);
        let next = w.create_transport_actor(
            &assets, House::Atreides, tank, UnitLocation::Reserve,
            Heading::from_byte(0), &mut rng,
        ).unwrap().unwrap();
        assert!(w.map.sprite_publication(MissionSprite::Body(next)).unwrap() > last_admitted);
        let mut timeline = SpriteTimeline::default();
        observe_battlefield(
            &assets, &w, Camera::new(&w), &Control::default(), &Navigation::new((0, 0)),
            0, &mut timeline, 1,
        );
        let order = timeline.retained_order();
        assert!(order.contains(DescriptorId::UnitSecondary(h)));
        assert!(!order.contains(DescriptorId::UnitBody(h)));
        assert!(!order.contains(DescriptorId::Effect(rejected, 1)));
        assert!(order.contains(DescriptorId::UnitBody(next)));
        w.release_unit(&assets, h).unwrap();
        assert_eq!(w.map.sprite_publication(MissionSprite::Secondary(h)), None);
        w.map.remove_animations_at(site);
        assert!(w.map.sprite_animations.is_empty());
        assert!(w.map.sprite_residency.admitted.keys().all(|id| !matches!(id, MissionSprite::Effect(_))));
    }

    #[test]
        fn native_sprite_lifetime_capacity_and_rendering() {
        use crate::battlefield::animation::{Clip, Keyframe};
        let mut assets = crate::test_fixtures::assets();
        let clip = |frames: &[(u16, i16)]| Clip {
            frames: frames.iter().copied().chain([(0, 0)])
                .map(|(id, duration)| Keyframe { id, duration }).collect(),
        };
        assets.battlefield.animations.sprite_clips[6] = clip(&[(85, 13), (92, 11)]);
        assets.battlefield.animations.sprite_clips[12] = clip(&[]);

        assets.battlefield.animations.sprite_clips[21] = clip(&[(96, 117)]);
        let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let cell = Cell::new(28, 28).unwrap();
        let other = Cell::new(29, 28).unwrap();
        for y in 24..35 {
            for x in 24..39 {
                let tile = w.map.at_mut(Cell { x, y });
                tile.revealed = true;
                tile.overlay = 0;
                if tile.building.is_none() {
                    tile.ground = 127;
                }
            }
        }
        let b = &assets.battlefield;
        let cue = |effect, c, duration| ImpactCue {
            effect,
            position: Position::center(c),
            owner: House::Atreides,
            duration,
        };
        let camera = Camera {
            x: 25 * 32,
            y: 25 * 32,
        };
        let control = Control::default();
        let before = render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap();
        w.map.start_sprite_animation(b, cue(6, cell, Some(37)));
        assert_eq!(w.map.sprite_animations()[0].remaining, 13);
        w.map.start_sprite_animation(b, cue(6, other, Some(37)));
        assert_eq!(w.map.sprite_animations()[1].remaining, 37);
        w.map.start_sprite_animation(b, cue(12, cell, None));
        assert_eq!(w.map.sprite_animations().len(), 2);
        w.map.advance_sprite_animations(b, 13);
        assert_eq!(w.map.sprite_animations()[0].slot, 92);
        assert_eq!(w.map.sprite_animations()[0].owner, House::Harkonnen);
        assert_eq!(w.map.sprite_animations()[1].remaining, 24);
        assert_ne!(
            render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap(),
            before
        );
        w.map.remove_animations_at(cell);
        assert_eq!(w.map.sprite_animations().len(), 1);
        w.map.remove_animations_at(other);
        assert!(w.map.sprite_animations().is_empty());
        assert_eq!(
            render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap(),
            before
        );
        w.map.start_sprite_animation(b, cue(21, cell, None));
        w.map.advance_sprite_animations(b, 116);
        assert_eq!(w.map.sprite_animations()[0].remaining, 1);
        w.map.advance_sprite_animations(b, 1);
        assert!(w.map.sprite_animations().is_empty());

        let tile_count = w.map.construction_animations.len();
        for _ in 0..ANIMATION_CAPACITY + 1 {
            w.map.start_sprite_animation(b, cue(21, cell, None));
        }
        assert_eq!(
            w.map.sprite_animations().len() + tile_count,
            ANIMATION_CAPACITY
        );
        w.map.remove_animations_at(cell);
        assert!(w.map.sprite_animations().is_empty());
    }
}
