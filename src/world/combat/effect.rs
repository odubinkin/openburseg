//! Shared command feedback and special-action timer for a field actor.
//! The game duration is serviced by FIELD; the pulse is advanced by
//! observed display publications, not by the renderer or EMC deadlines.
use crate::audio::dispatch::Cue;

/// The possible effect purpose values used by effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectPurpose {
    /// The special action alternative for effect purpose.
    SpecialAction,
    /// The target feedback alternative for effect purpose.
    TargetFeedback,
}

/// The possible effect tick values used by effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTick {
    /// The running alternative for effect tick.
    Running(Option<Cue>),
    /// The expired alternative for effect tick.
    Expired,
}

/// The pulse used by the effect module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
struct Pulse {
    /// The period stored for this pulse.
    period: u8,
    /// The until pulse stored for this pulse.
    until_pulse: u8,
    /// The sound stored for this pulse.
    sound: u16,
    /// Whether visible applies to this pulse.
    visible: bool,
}

/// One shared pulse/duration, with independent source action and target
/// latches. Starting either purpose replaces the shared timer but does
/// not discard the other latch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct FieldEffect {
    /// Whether special applies to this field effect.
    pub(in crate::world) special: bool,
    /// Whether targeted applies to this field effect.
    targeted: bool,
    /// The remaining stored for this field effect.
    remaining: u8,
    /// The pulse associated with this field effect, when present.
    pulse: Option<Pulse>,
}

impl FieldEffect {
    /// Check the armed condition for the field effect.
    ///
    /// Returns whether the armed test or action succeeded.
    pub fn armed(self) -> bool {
        self.special
    }

    /// Check the targeted condition for the field effect.
    ///
    /// Returns whether the targeted test or action succeeded.
    pub fn targeted(self) -> bool {
        self.targeted
    }

    /// Read the remaining recorded in the field effect.
    ///
    /// Returns the remaining.
    pub fn remaining(self) -> u8 {
        self.remaining
    }

    /// Display the countdown.
    ///
    /// Returns the countdown.
    pub fn display_countdown(self) -> u8 {
        self.pulse.map_or(0, |p| p.until_pulse)
    }

    /// Check whether the field effect has display pulse.
    ///
    /// Returns true when the field effect has display pulse.
    pub(crate) fn has_display_pulse(self) -> bool {
        self.pulse.is_some()
    }

    /// Last projected visibility; an ordinary stock actor is hidden for
    /// one display observation at each pulse boundary.
    ///
    /// Returns whether the visible test or action succeeded.
    pub fn visible(self) -> bool {
        self.pulse.is_none_or(|p| p.visible)
    }

    /// Start the field effect.
    ///
    /// - `purpose` The purpose used by this operation.
    /// - `duration` The duration used by this operation.
    /// - `period` The period used by this operation.
    /// - `sound` The sound used by this operation.
    ///
    /// Returns the start.
    pub fn start(&mut self, purpose: EffectPurpose, duration: u8, period: u8, sound: u16) -> Cue {
        match purpose {
            EffectPurpose::SpecialAction => self.special = true,
            EffectPurpose::TargetFeedback => self.targeted = true,
        }
        self.remaining = duration;
        self.pulse = Some(Pulse {
            period,
            until_pulse: period,
            sound,
            visible: true,
        });
        Cue::Effect(sound)
    }

    /// The source stop path clears the common timer. An A command
    /// disarms the special action; B deliberately leaves it armed so
    /// FIELD consumes the zero-duration action on its next pass.
    ///
    /// - `disarm` Whether disarm applies to this operation.
    pub fn stop_special(&mut self, disarm: bool) {
        if disarm {
            self.special = false;
        }
        self.remaining = 0;
        self.pulse = None;
    }

    /// Advance the display.
    ///
    /// - `observations` The observations used by this operation.
    pub fn advance_display(&mut self, observations: u64) {
        if let Some(pulse) = &mut self.pulse {
            if observations == 0 {
                return;
            }
            let period = u64::from(pulse.period) + 1;
            let until = u64::from(pulse.until_pulse);
            // Countdown zero is consumed at the NEXT projection. This
            // makes a period-eight pulse nine display observations apart.
            let offset = (observations - 1) % period;
            pulse.visible = offset != until;
            pulse.until_pulse = ((until + period - observations % period) % period) as u8;
        }
    }

    /// A reached FIELD effect call uses the full elapsed word and the
    /// *live* display countdown. The pulse clock itself is not advanced
    /// by this call. Return the sound request before the actor's next
    /// action; no sound is generated by expiry.
    ///
    /// - `purpose` The purpose used by this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns the service.
    pub fn service(&mut self, purpose: EffectPurpose, elapsed: u16) -> EffectTick {
        let active = match purpose {
            EffectPurpose::SpecialAction => self.special,
            EffectPurpose::TargetFeedback => self.targeted,
        };
        if !active {
            return EffectTick::Running(None);
        }
        if i16::from(self.remaining) <= elapsed as i16 {
            self.remaining = 0;
            self.pulse = None;
            match purpose {
                EffectPurpose::SpecialAction => self.special = false,
                EffectPurpose::TargetFeedback => self.targeted = false,
            }
            return EffectTick::Expired;
        }
        // Normal stock elapsed intervals are positive. Preserve the
        // source's visible low-byte remainder for wrapped observations.
        self.remaining = u16::from(self.remaining).wrapping_sub(elapsed) as u8;
        let cue = self
            .pulse
            .filter(|p| (p.until_pulse as i8) <= 0 && p.sound != 0)
            .map(|p| Cue::Effect(p.sound));
        EffectTick::Running(cue)
    }
}

use crate::{
    assets::GameAssets,
    world::{live::LiveError, UnitId, World},
};

impl World {
    /// Start the field effect.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `purpose` The purpose used by this operation.
    /// - `duration` The duration used by this operation.
    /// - `period` The period used by this operation.
    /// - `sound` The sound used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(crate) fn start_field_effect(
        &mut self,
        id: UnitId,
        purpose: EffectPurpose,
        duration: u8,
        period: u8,
        sound: u16,
    ) -> Result<(), LiveError> {
        let cue = self
            .unit_mut(id)?
            .combat
            .effect
            .start(purpose, duration, period, sound);
        self.sound_cues.push(cue);
        Ok(())
    }

    /// Apply feedback for the selected target.
    /// - `id` Local actor identifier.
    /// - `issuer` House issuing the command.
    /// Returns success or a target resolution error.
    pub(in crate::world) fn acknowledge_target(
        &mut self,
        issuer: crate::mission::House,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let purpose = EffectPurpose::TargetFeedback;
        let (duration, period, sound) = (24, 6, 36);
        if let Some(net) = self.skirmish.as_mut() {
            let cue = net.targets[issuer.id()]
                .entry(id)
                .or_default()
                .start(purpose, duration, period, sound);
            self.sound_cues.push(cue);
            Ok(())
        } else {
            self.start_field_effect(id, purpose, duration, period, sound)
        }
    }

    /// Advance the field effect display.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(crate) fn advance_field_effect_display(&mut self, elapsed: u64) {
        if let Some(net) = self.skirmish.as_mut() {
            for pulse in net
                .targets
                .iter_mut()
                .flat_map(|entries| entries.values_mut())
            {
                pulse.advance_display(elapsed);
            }
        }
        let map = &self.map;
        for u in self.units.matching_mut(|u| {
            u.position().is_some()
                && !u.combat.body_hidden
                && u.combat.effect.has_display_pulse()
                && map
                    .sprite_publication(crate::world::map::MissionSprite::Body(u.id))
                    .is_some()
        }) {
            u.combat.effect.advance_display(elapsed);
        }
    }

    /// Advance the visited field effects.
    ///
    /// - `visited` The visited used by this operation.
    pub(crate) fn advance_visited_field_effects(&mut self, visited: &[UnitId]) {
        for id in visited {
            self.units[id.0].combat.effect.advance_display(1);
        }
    }

    /// Advance one pulse at its actor visit before choosing a delivery channel.
    /// - `pulse` Issuer-local or campaign effect.
    /// - `elapsed` FIELD elapsed time.
    /// Returns the next logical sound, if any.
    fn target_cue(pulse: &mut FieldEffect, elapsed: u16) -> Option<Cue> {
        match pulse.service(EffectPurpose::TargetFeedback, elapsed) {
            EffectTick::Running(cue) => cue,
            EffectTick::Expired => None,
        }
    }

    /// Target feedback is serviced in the reached actor prefix, before motion.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(crate) fn tick_target_effect(&mut self, id: UnitId, elapsed: u16) {
        if let Some(net) = self.skirmish.as_mut() {
            for (house, targets) in net.targets.iter_mut().enumerate() {
                if let Some(pulse) = targets.get_mut(&id) {
                    if let Some(Cue::Effect(sound)) = Self::target_cue(pulse, elapsed) {
                        net.feedback
                            .push((1 << house, crate::network::Cue::Effect(sound)));
                    }
                }
            }
        }
        if let Some(u) = self.units.get_mut(id.0).filter(|u| u.allocated()) {
            if let Some(cue) = Self::target_cue(&mut u.combat.effect, elapsed) {
                self.sound_cues.push(cue);
            }
        }
    }

    /// Special actions expire after movement and the UNIT callback.
    /// Request the real order rather than synthesizing an explosion:
    /// the stock Devastator EMC context owns the subsequent blast chain.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(crate) fn tick_special_effect(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        elapsed: u16,
    ) -> Result<(), LiveError> {
        let Some(u) = self.units.get_mut(id.0) else {
            return Ok(());
        };
        let kind = u.kind.id();
        let allocated = u.allocated();
        // A bloom can release the MCV during this visit without cancelling
        // its pending conversion. The descriptor has already been removed.
        match u
            .combat
            .effect
            .service(EffectPurpose::SpecialAction, elapsed)
        {
            EffectTick::Running(Some(cue)) if allocated => {
                let owner = u.owner;
                match cue {
                    Cue::Effect(sound) => self.owner_effect(owner, sound),
                    _ => self.sound_cues.push(cue),
                }
            }
            EffectTick::Running(_) => (),
            EffectTick::Expired => match kind {
                17 => {
                    let deployed = if let Some(site) = u.marker_position().cell() {
                        self.deploy_mcv_at(assets, id, site)?.is_some()
                    } else {
                        self.sound_cues.push(Cue::Effect(47));
                        false
                    };
                    if !deployed {
                        // FIELD adds a second failure cue after the constructor.
                        self.sound_cues.push(Cue::Effect(47));
                    }
                }
                11 if allocated => self.request_combat_order(assets, id, 10)?,
                _ => (),
            },
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{Cell, FieldKind, Heading, House, Order},
        test_fixtures,
        world::{allocation::FieldPresence, scripts::GameRandom, UnitLocation},
    };

    #[test]
    fn field_effect_services_play_due_sounds_then_start_the_expired_special_order() {
        let assets = test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let actor = world
            .create_positioned_ground(
                &assets,
                owner,
                FieldKind::from_id(11).unwrap(),
                Cell { x: 34, y: 39 },
                Heading::from_byte(51),
                FieldPresence::Deployed,
                &mut GameRandom::new([31, 119, 199]),
            )
            .unwrap()
            .unwrap();
        world
            .start_field_effect(actor, EffectPurpose::TargetFeedback, 6, 1, 67)
            .unwrap();
        world.advance_visited_field_effects(&[actor]);
        world.sound_cues.clear();
        world.tick_target_effect(actor, 1);
        assert_eq!(world.sound_cues, [Cue::Effect(67)]);
        world.tick_target_effect(actor, 5);
        assert!(!world.unit(actor).unwrap().combat.effect.targeted());

        world
            .start_field_effect(actor, EffectPurpose::SpecialAction, 5, 1, 71)
            .unwrap();
        world.advance_visited_field_effects(&[actor]);
        world.sound_cues.clear();
        world.tick_special_effect(&assets, actor, 2).unwrap();
        assert_eq!(world.sound_cues, [Cue::Effect(71)]);
        assert!(world.unit(actor).unwrap().combat.effect.armed());
        world.tick_special_effect(&assets, actor, 3).unwrap();
        assert_eq!(world.unit(actor).unwrap().order, Order::Hunt);
        assert!(!world.unit(actor).unwrap().combat.effect.armed());
        assert_eq!(world.sound_cues, [Cue::Effect(71)]);

        world
            .start_field_effect(actor, EffectPurpose::SpecialAction, 2, 3, 71)
            .unwrap();
        world.release_unit_slot(&assets, actor).unwrap();
        let cues = world.sound_cues.clone();
        world.tick_target_effect(actor, 1);
        world.tick_special_effect(&assets, actor, 2).unwrap();
        assert!(!world.issued_unit(actor).unwrap().combat.effect.armed());
        assert_eq!(world.sound_cues, cues);
    }

    #[test]
    fn an_armed_mcv_without_a_retained_site_expires_with_two_failure_cues() {
        let assets = test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let actor = world
            .create_transport_actor(
                &assets,
                owner,
                FieldKind::from_id(17).unwrap(),
                UnitLocation::Reserve,
                Heading::from_byte(49),
                &mut GameRandom::new([41, 109, 197]),
            )
            .unwrap()
            .unwrap();
        world
            .start_field_effect(actor, EffectPurpose::SpecialAction, 2, 3, 73)
            .unwrap();
        world.sound_cues.clear();
        world
            .tick_special_effect(&assets, UnitId(usize::MAX), 2)
            .unwrap();
        assert!(world.sound_cues.is_empty());
        world.tick_special_effect(&assets, actor, 2).unwrap();
        assert_eq!(world.sound_cues, [Cue::Effect(47), Cue::Effect(47)]);
        assert_eq!(world.unit(actor).unwrap().location, UnitLocation::Reserve);
        assert!(!world.unit(actor).unwrap().combat.effect.armed());
    }
}
