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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FieldEffect {
    /// Whether special applies to this field effect.
    special: bool,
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

    /// Advance the field effect display.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(crate) fn advance_field_effect_display(&mut self, elapsed: u64) {
        for u in &mut self.units {
            // Source projection rejects hidden descriptors before touching
            // their periodic countdown. A retained but unadmitted body is
            // not traversed either; FIELD still services its duration.
            if u.position().is_some()
                && !u.combat.body_hidden
                && self.map.sprite_publication(crate::world::map::MissionSprite::Body(u.id)).is_some()
            {
                u.combat.effect.advance_display(elapsed);
            }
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

    /// Target feedback is serviced in the reached actor prefix, before motion.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(crate) fn tick_target_effect(&mut self, id: UnitId, elapsed: u16) {
        if let Some(u) = self.units.get_mut(id.0).filter(|u| u.allocated()) {
            if let EffectTick::Running(Some(cue)) = u
                .combat
                .effect
                .service(EffectPurpose::TargetFeedback, elapsed)
            {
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
            EffectTick::Running(Some(cue)) if allocated => self.sound_cues.push(cue),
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
