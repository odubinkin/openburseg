//! Combat state separates weapon timing, projectile payload and actor death.
//! Effects are logical cues; descriptor and audio playback are separate hosts.
mod damage;
pub mod effect;
mod projectile;
mod targeting;
pub(super) use targeting::Scan;
pub use projectile::Shot;

use super::{geometry::Position, traversal::Target, UnitId};
use crate::mission::House;

/// A live bloom destroys its occupant and publishes an impact. Resource
/// generation in a forced construction context only spreads spice and
/// may notify the selected house; it must not destroy existing actors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BloomMode {
    /// Use the burst operating mode.
    Burst,
    /// Use the resource only operating mode.
    ResourceOnly,
}

/// The combat state maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct CombatState {
    /// Shared source reload/lifetime byte, decremented on the motion cadence.
    pub reload: u8,
    /// Whether alternate reload applies to this combat state.
    pub alternate_reload: bool,
    /// Whether damaged applies to this combat state.
    pub damaged: bool,
    /// Whether dying applies to this combat state.
    pub dying: bool,
    /// Lethal damage hides the primary body descriptor before the death
    /// script frees the actor. Crushing alone does not set this latch.
    pub body_hidden: bool,
    /// A selected-house lethal hit clears source target status before
    /// the allocated actor finishes its death animation.
    pub target_disabled: bool,
    /// Whether crushed applies to this combat state.
    pub crushed: bool,
    /// Whether firing applies to this combat state.
    pub firing: bool,
    /// A player command at source terrain class fourteen returns the actor
    /// to area guard after the first successfully allocated shot.
    pub guard_after_fire: bool,
    /// Shared player command effect and target feedback, independent of EMC.
    pub effect: effect::FieldEffect,
    /// The queued order associated with this combat state, when present.
    pub queued_order: Option<crate::mission::Order>,
    /// Projectile originator (unit or building), independently of its aim.
    pub source: Option<Target>,
    /// Whether heavy bullet applies to this combat state.
    pub heavy_bullet: bool,
    /// Whether strong projectile applies to this combat state.
    pub strong_projectile: bool,
    /// A sandworm starts with three attacks; this is not spice cargo.
    pub worm_meals_remaining: u8,
}
impl CombatState {
    /// Obtain the for kind for the combat state.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the constructed combat state.
    pub fn for_kind(kind: usize) -> Self {
        Self {
            worm_meals_remaining: if kind == 25 { 3 } else { 0 },
            ..Self::default()
        }
    }
}
/// The combat statistics used by the combat module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct CombatStatistics {
    /// The score stored for this combat statistics.
    pub score: u16,
    /// The unit losses stored for this combat statistics.
    pub unit_losses: u16,
    /// The unit kills stored for this combat statistics.
    pub unit_kills: u16,
    /// The building losses stored for this combat statistics.
    pub building_losses: u16,
    /// The building kills stored for this combat statistics.
    pub building_kills: u16,
}

impl CombatStatistics {
    /// A loss deducts at most the current signed mission score. A
    /// previously wrapped negative score returns to zero on a loss.
    ///
    /// - `value` The value supplied for conversion or assignment.
    pub(super) fn deduct_loss(&mut self, value: u16) {
        self.score = (i32::from(self.score as i16) - i32::from(value)).max(0) as u16;
    }
}

/// The impact cue used by the combat module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct ImpactCue {
    /// The effect stored for this impact cue.
    pub effect: u16,
    /// The position at which to perform the operation.
    pub position: Position,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The duration associated with this impact cue, when present.
    pub duration: Option<u16>,
}
/// Details of the fire result from this operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireResult {
    /// The action stored for this fire result.
    pub action: FireAction,
    /// The reload stored for this fire result.
    pub reload: u8,
}
/// The possible fire action values used by combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireAction {
    /// The projectile alternative for fire action.
    Projectile(UnitId),
    /// The worm bite alternative for fire action.
    WormBite {
        /// The victim associated with this worm bite, when present.
        victim: Option<UnitId>,
    },
}
impl FireResult {
    /// Obtain the projectile for the fire result.
    ///
    /// Returns the projectile if it is available.
    pub fn projectile(self) -> Option<UnitId> {
        match self.action {
            FireAction::Projectile(id) => Some(id),
            FireAction::WormBite { .. } => None,
        }
    }
    /// Obtain the script delay for the fire result.
    ///
    /// Returns the script delay if it is available.
    pub fn script_delay(self) -> Option<u16> {
        match self.action {
            FireAction::Projectile(_) => None,
            FireAction::WormBite { .. } => Some(12),
        }
    }
}
