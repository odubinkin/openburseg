//! Native sprite-animation lifetime. AEDA/B224 use a source clip stream,
//! newest-first logical list and one transition per elapsed interval.
use super::{WorldMap, TERRAIN_ANIMATION_LIMIT};
use crate::{
    battlefield::{
        sprites::{
            FieldImage, SharedSpriteBank, SharedSpriteImages, SpriteImageUpdate, SpritePriority,
        },
        BattlefieldAssets,
    },
    mission::{Cell, House},
    world::{combat::ImpactCue, geometry::Position, ActorRecords, BuildingId, Unit, UnitId},
};
use std::collections::BTreeMap;

/// Persistent UI count used to bound this operation.
const PERSISTENT_UI_COUNT: usize = 11;

/// The possible mission sprite values used by effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, save_derive::Save)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
struct SpriteAdmission {
    /// The publication stored for this sprite admission.
    publication: u64,
    /// The slot index to inspect or use.
    slot: usize,
}

/// Admission is an event, not a property of the final rendered snapshot.
/// Drawing can occur multiple times per observation. Keep ordering and
/// stable publication identities in the visual state.
#[derive(Debug, Clone, Default, PartialEq, Eq, save_derive::Save)]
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
        let Some(bank) = SharedSpriteBank::for_slot(slot) else {
            return;
        };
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
    /// Returns the new publication identity.
    fn admit(&mut self, identity: MissionSprite, key: SpritePriority) -> u64 {
        debug_assert!(!self.admitted.contains_key(&identity));
        let publication = self.next_publication;
        self.next_publication += 1;
        let slot = self
            .released_slots
            .pop()
            .unwrap_or(self.admitted.len() + PERSISTENT_UI_COUNT);
        self.admitted
            .insert(identity, SpriteAdmission { publication, slot });
        self.keys.insert(identity, key);
        // The eleven permanent UI roles have higher classes than every
        // stock mission actor/effect/marker. Source insertion after that
        // head walks right until the first strictly lower successor.
        // Existing keys need not be sorted: stop at that first successor.
        let at = self
            .order
            .iter()
            .position(|id| key > self.keys[id])
            .unwrap_or(self.order.len());
        self.order.insert(at, identity);
        publication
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
        let Some(admission) = self.admitted.remove(&identity) else {
            return false;
        };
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
        self.admitted
            .get(&identity)
            .map(|admission| admission.publication)
    }
}

/// Some network builds prefixed every effect ID with the dead unit's house.
/// - `input` Encoded input to consume.
/// Returns the animation identity when decoding succeeds.
fn read_effect_id(input: &mut crate::save::Input<'_>) -> Option<u64> {
    use crate::save::Save;
    if input.network_victims {
        Option::<House>::read(input)?;
    }
    u64::read(input)
}

/// The sprite animation used by the effects module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct SpriteAnimation {
    /// Identity of the active clip, independent of recycled source storage.
    #[read_with(read_effect_id)]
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
    /// Whether this visual effect counts against the existing terrain update rule.
    pub(super) counts_for_terrain: bool,
}

impl WorldMap {
    /// Mirror the host’s combat frames, including effects over shroud. A missing contact is never
    /// interpreted as a kill. The host decides when to play an explosion.
    /// - `battlefield` Battlefield graphics and animation definitions.
    /// - `view` Current display projection.
    pub(in crate::world) fn sync_seat_effects(
        &mut self,
        battlefield: &BattlefieldAssets,
        view: &crate::network::PlayerWorldView,
    ) {
        use crate::network::{Handle, EFFECT};
        let residency = &mut self.sprite_residency;
        self.sprite_animations.retain(|clip| {
            let handle = Handle {
                kind: EFFECT,
                serial: clip.id as u32,
            };
            let keep = view.entities.get(&handle).is_some_and(|e| {
                e.model == clip.effect && usize::from(e.animation) == clip.frame_index
            });
            if !keep {
                residency.release(MissionSprite::Effect(clip.id));
            }
            keep
        });
        for (handle, e) in &view.entities {
            if handle.kind != EFFECT {
                continue;
            }
            let id = u64::from(handle.serial);
            if self.sprite_animations.iter().any(|a| a.id == id) {
                continue;
            }
            let Some(pose) = &e.pose else { continue };
            let position = Position {
                x: pose.x,
                y: pose.y,
            };
            let frame_index = usize::from(e.animation);
            let Some(frame) = battlefield
                .animations
                .sprite_clips
                .get(usize::from(e.model))
                .and_then(|clip| clip.frames.get(frame_index))
                .filter(|frame| frame.duration > 0)
            else {
                continue;
            };
            let Some(slot) = battlefield.sprites.slots.get(usize::from(frame.id)) else {
                continue;
            };
            residency.select_shared_image(frame.id);
            let publication = slot.frame.as_ref().map(|image| {
                residency.admit(
                    MissionSprite::Effect(id),
                    SpritePriority::for_frame(slot.class, position.y, image),
                )
            });
            self.sprite_animations.push(SpriteAnimation {
                id,
                publication,
                effect: e.model,
                position,
                owner: House::ALL[usize::from(e.owner)],
                slot: frame.id,
                remaining: frame.duration,
                frame_index,
                counts_for_terrain: false,
            });
        }
    }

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
        self.sprite_residency
            .image_updates
            .as_ref()
            .map_or(0, Vec::len)
    }

    /// Take the sprite images.
    ///
    /// Returns the collection of sprite images.
    pub(crate) fn take_sprite_images(&mut self) -> Vec<SpriteImageUpdate> {
        std::mem::take(
            self.sprite_residency
                .image_updates
                .get_or_insert_with(Vec::new),
        )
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
    pub(in crate::world) fn admit_building_marker(&mut self, id: BuildingId, key: SpritePriority) {
        self.sprite_residency.admit(MissionSprite::Marker(id), key);
    }

    /// Update the building marker key.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `key` The key or lookup key to resolve.
    pub(in crate::world) fn update_building_marker_key(
        &mut self,
        id: BuildingId,
        key: SpritePriority,
    ) {
        self.sprite_residency
            .update_key(MissionSprite::Marker(id), key);
    }

    /// Check the marker blocks adjacent panel refresh condition for the world map.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the marker blocks adjacent panel refresh test or action succeeded.
    pub(in crate::world) fn marker_blocks_adjacent_panel_refresh(&self, id: BuildingId) -> bool {
        self.sprite_residency
            .admitted
            .get(&MissionSprite::Marker(id))
            .is_some_and(|admission| {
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
    pub(in crate::world) fn admit_result_flag(
        &mut self,
        assets: &crate::assets::GameAssets,
        units: &ActorRecords<Unit>,
        flag: &crate::campaign::FlagMotion,
    ) {
        self.refresh_field_keys(&assets.battlefield, units);
        self.sprite_residency.admit(
            MissionSprite::ResultFlag,
            flag.priority(&assets.campaign.flag),
        );
    }

    /// Update the result flag.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub(in crate::world) fn update_result_flag(
        &mut self,
        assets: &crate::assets::GameAssets,
        flag: &crate::campaign::FlagMotion,
    ) {
        self.sprite_residency.update_key(
            MissionSprite::ResultFlag,
            flag.priority(&assets.campaign.flag),
        );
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
    pub(in crate::world) fn refresh_field_keys(
        &mut self,
        battlefield: &BattlefieldAssets,
        units: &ActorRecords<Unit>,
    ) {
        let sprites = &battlefield.sprites;
        for (&identity, key) in &mut self.sprite_residency.keys {
            let id = match identity {
                MissionSprite::Body(id) | MissionSprite::Secondary(id) => id,
                _ => continue,
            };
            let Some(unit) = units.get(id.0).filter(|u| u.allocated()) else {
                continue;
            };
            let frame = match identity {
                MissionSprite::Body(_) => sprites.field_frame(unit.sprite).map(|(frame, _)| frame),
                MissionSprite::Secondary(_) if unit.kind.id() == 16 => {
                    unit.spice.terrain_sprite.frame(sprites)
                }
                _ => None,
            };
            if let Some(frame) = frame {
                // Retain the last coordinate of hidden payloads.
                *key = SpritePriority::for_frame(
                    unit.sprite_priority_class,
                    unit.script_position().y,
                    frame,
                );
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
        units: &ActorRecords<Unit>,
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
                self.sprite_residency
                    .admit(secondary, SpritePriority::for_frame(slot.class, y, frame));
                self.sprite_residency.update_key(
                    secondary,
                    SpritePriority::for_frame(unit.sprite_priority_class, y, frame),
                );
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
            self.sprite_residency.admit(
                MissionSprite::Body(unit.id),
                SpritePriority::for_frame(base.class, y, frame),
            );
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

    /// Count animations that participate in the terrain admission rule.
    ///
    /// Returns the count of concurrent sprite and construction animations
    /// used to decide whether a construction animation can edit the map.
    pub(super) fn terrain_animation_load(&self) -> usize {
        self.construction_animations.len()
            + self
                .sprite_animations
                .iter()
                .filter(|a| a.counts_for_terrain)
                .count()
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
        if frame.duration <= 0 {
            return;
        }
        // The first successful AEDA insertion returns zero, although it
        // links an active node. AF64 therefore cannot change its duration.
        let counts_for_terrain = self.terrain_animation_load() < TERRAIN_ANIMATION_LIMIT;
        let remaining = if self.sprite_animations.iter().any(|a| a.counts_for_terrain) {
            cue.duration.map_or(frame.duration, |n| n as i16)
        } else {
            frame.duration
        };
        let id = self.next_sprite_animation;
        self.next_sprite_animation += 1;
        let slot = &battlefield.sprites.slots[usize::from(frame.id)];
        // The image upload precedes drawable allocation and survives its failure.
        self.sprite_residency.select_shared_image(frame.id);
        let publication = slot.frame.as_ref().map(|image| {
            self.sprite_residency.admit(
                MissionSprite::Effect(id),
                SpritePriority::for_frame(slot.class, cue.position.y, image),
            )
        });
        self.sprite_animations.push(SpriteAnimation {
            id,
            publication,
            effect: cue.effect,
            position: cue.position,
            owner: cue.owner,
            slot: frame.id,
            remaining,
            frame_index: 0,
            counts_for_terrain,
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
                .iter()
                .rfind(|a| a.counts_for_terrain)
                .or_else(|| self.sprite_animations.last())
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
            residency.release(identity);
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
            residency.select_shared_image(frame.id);
            a.publication = slot.frame.as_ref().map(|image| {
                residency.admit(
                    identity,
                    SpritePriority::for_frame(slot.class, a.position.y, image),
                )
            });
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
        self.map
            .refresh_field_keys(&assets.battlefield, &self.units);
        self.map
            .advance_sprite_animations(&assets.battlefield, elapsed);
        self.map
            .advance_construction_animations(&assets.battlefield, elapsed);
    }

    /// Reserve the result flag's drawable before any ceremony actor pass.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub fn admit_result_flag(
        &mut self,
        assets: &crate::assets::GameAssets,
        flag: &crate::campaign::FlagMotion,
    ) {
        self.map.admit_result_flag(assets, &self.units, flag);
    }

    /// Change the live ordering key without relinking the resident.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub fn update_result_flag(
        &mut self,
        assets: &crate::assets::GameAssets,
        flag: &crate::campaign::FlagMotion,
    ) {
        self.map.update_result_flag(assets, flag);
    }

    /// Retire the ceremony drawable when leaving the battlefield.
    pub fn release_result_flag(&mut self) {
        self.map.release_result_flag();
    }
}

#[cfg(test)]
mod tests;
