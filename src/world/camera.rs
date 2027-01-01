//! Source camera effects, in logical screen pixels. The display host
//! supplies the precise origin once per interactive observation.
use super::scripts::GameRandom;

/// The grid pan state maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct GridPanState {
    /// The previous direction stored for this grid pan state.
    pub previous_direction: u8,
    /// The slow remaining stored for this grid pan state.
    pub slow_remaining: u8,
}

impl super::World {
    /// Read the battlefield grid pan recorded in the mission world.
    ///
    /// Returns the battlefield grid pan if it is available.
    pub fn battlefield_grid_pan(&self) -> Option<GridPanState> {
        self.battlefield_grid_pan
    }
}

/// The shake used by the camera module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
struct Shake {
    /// The anchor stored for this shake.
    anchor: (i32, i32),
    /// The remaining stored for this shake.
    remaining: u16,
}

/// The camera effects used by the camera module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct CameraEffects {
    /// The pending associated with this camera effects, when present.
    pending: Option<u16>,
    /// The shake associated with this camera effects, when present.
    shake: Option<Shake>,
    /// Whether manual pan applies to this camera effects.
    manual_pan: bool,
    /// The observed origin associated with this camera effects, when present.
    observed_origin: Option<(i32, i32)>,
}

impl CameraEffects {
    /// Create effects for a viewport that tracks shake separately from its camera.
    pub fn for_view_offset() -> Self {
        // A replacement impact must return to zero, even mid-shake.
        Self {
            observed_origin: Some((0, 0)),
            ..Self::default()
        }
    }

    /// BUILD demolition and UNIT explosions share a single effect.
    /// A manual pan (the host's equivalent of controller C) inhibits
    /// new requests. Multiple requests in one pass retain the last one.
    ///
    /// - `duration` The duration used by this operation.
    pub fn request_shake(&mut self, duration: u16) {
        if !self.manual_pan {
            if let Some(anchor) = self.observed_origin {
                self.shake = Some(Shake {
                    anchor,
                    remaining: duration,
                });
                self.pending = None;
            } else {
                self.pending = Some(duration);
            }
        }
    }

    /// Observe the origin.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    pub(crate) fn observe_origin(&mut self, origin: (i32, i32)) {
        self.observed_origin = Some(origin);
    }

    /// Obtain the edge impact material for the camera effects.
    ///
    /// Returns the edge impact material if it is available.
    pub(super) fn edge_impact_material(&self) -> Option<u16> {
        self.shake.map(|shake| shake.anchor.0 as u16)
    }

    /// Apply the repaint shake anchor operation to the camera effects.
    ///
    /// - `ground` The ground used by this operation.
    pub(super) fn repaint_shake_anchor(&mut self, ground: u16) {
        if let Some(shake) = &mut self.shake {
            shake.anchor.0 = i32::from(((shake.anchor.0 as u16 & 0xfe00) | ground) as i16);
            shake.anchor.1 = i32::from((shake.anchor.1 as u16 & 0xc800) as i16);
        }
    }

    /// Apply the repaint shake countdown operation to the camera effects.
    ///
    /// - `ground` The ground used by this operation.
    pub(super) fn repaint_shake_countdown(&mut self, ground: u16) {
        let remaining = self
            .pending
            .as_mut()
            .or(self.shake.as_mut().map(|shake| &mut shake.remaining));
        if let Some(remaining) = remaining {
            *remaining = (*remaining & 0xfe00) | ground;
        }
    }

    /// Obtain the remaining for the camera effects.
    ///
    /// Returns the remaining if it is available.
    pub fn remaining(&self) -> Option<u16> {
        self.pending.or(self.shake.map(|s| s.remaining))
    }

    /// An observed controller sample can arrive outside the gameplay callback.
    ///
    /// - `manual_pan` Whether manual pan applies to this operation.
    pub fn observe_manual_pan(&mut self, manual_pan: bool) {
        self.manual_pan = manual_pan;
    }

    /// Observe battlefield input, advance the simulation, and publish the rendered frame.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `pan_request` Whether to pan request.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the gameplay if it is available.
    pub(super) fn step_gameplay(
        &mut self,
        origin: (i32, i32),
        pan_request: bool,
        random: &mut GameRandom,
    ) -> Option<(i32, i32)> {
        // 005E26 reads the last controller sample. An active shake
        // returns before the ordinary and grid callbacks can poll again.
        let manual_pan = if self.remaining().is_some() {
            self.manual_pan
        } else {
            pan_request
        };
        self.step(origin, manual_pan, random)
    }

    /// Returns an exclusive camera displacement while a shake is active,
    /// including the final snap back to its captured origin. Inactive
    /// observations leave the ordinary absolute-pointer pan policy alone.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `manual_pan` Whether manual pan applies to this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    pub fn step(
        &mut self,
        origin: (i32, i32),
        manual_pan: bool,
        random: &mut GameRandom,
    ) -> Option<(i32, i32)> {
        self.observe_manual_pan(manual_pan);
        if let Some(duration) = self.pending.take() {
            // The camera does not move between a completed mission pass
            // requesting the effect and the next interactive display tick.
            self.shake = Some(Shake {
                anchor: origin,
                remaining: duration,
            });
        }
        let shake = self.shake.as_mut()?;
        if manual_pan || shake.remaining == 0 {
            let delta = (shake.anchor.0 - origin.0, shake.anchor.1 - origin.1);
            self.shake = None;
            return Some(delta);
        }
        let mut axis = |current: i32, anchor: i32| {
            let n = i32::from(random.range(0, 4));
            let test = current - anchor + n - 2;
            if (-4..=4).contains(&test) {
                n
            } else {
                -n
            }
        };
        let delta = (
            axis(origin.0, shake.anchor.0),
            axis(origin.1, shake.anchor.1),
        );
        shake.remaining -= 1;
        Some(delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_shake_consumes_live_build_and_unit_requests() {
        use crate::{
            mission::House,
            world::{scheduler::MissionSimulation, World},
        };

        let assets = crate::test_fixtures::assets();
        let stock = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let building = stock
            .buildings()
            .iter()
            .find(|b| b.kind.id() == 9)
            .unwrap()
            .id;
        let unit = stock
            .units()
            .iter()
            .find(|u| {
                u.cell()
                    .is_some_and(|c| (4..60).contains(&c.x) && (4..60).contains(&c.y))
                    && u.kind.id() >= 2
                    && u.kind.id() <= 16
            })
            .unwrap()
            .id;
        for (demolition, duration) in [(true, 60), (false, 16)] {
            for manual in [false, true] {
                let mut world = stock.clone();
                let mut rng = GameRandom::new([0x12, 0x34, 0x56]);
                let anchor = (512, 768);
                assert_eq!(world.camera_effects.step(anchor, manual, &mut rng), None);
                if demolition {
                    world
                        .destruction_effects(&assets, building, &mut rng)
                        .unwrap();
                } else {
                    world.explosion_chain(&assets, unit, &mut rng).unwrap();
                }
                let mut sim = MissionSimulation::new(world, rng, 0, u64::MAX);
                assert_eq!(
                    sim.world().camera_effects.remaining(),
                    (!manual).then_some(duration)
                );
                if manual {
                    assert_eq!(sim.camera_displacement(anchor, false), None);
                    assert_eq!(sim.random(), rng);
                    continue;
                }
                let mut origin = anchor;
                for _ in 0..=duration {
                    let (dx, dy) = sim.camera_displacement(origin, false).unwrap();
                    origin.0 += dx;
                    origin.1 += dy;
                }
                assert_eq!(origin, anchor);
                assert_eq!(sim.camera_displacement(origin, false), None);
                for _ in 0..duration {
                    rng.range(0, 4);
                    rng.range(0, 4);
                }
                assert_eq!(sim.random(), rng);
            }
        }
    }

    #[test]
    fn camera_shake_replacement_manual_gate_and_exact_return() {
        let mut effect = CameraEffects::default();
        let mut rng = GameRandom::new([0x12, 0x34, 0x56]);
        let initial_rng = rng;
        let anchor = (512, 765);
        assert_eq!(effect.step(anchor, true, &mut rng), None);
        effect.request_shake(60);
        assert_eq!(effect.remaining(), None);
        assert_eq!(rng, initial_rng);
        assert_eq!(effect.step(anchor, false, &mut rng), None);
        effect.request_shake(60);
        effect.request_shake(16);
        let mut origin = anchor;
        let mut expected_rng = rng;
        for remaining in (0..16).rev() {
            let delta = effect.step(origin, false, &mut rng).unwrap();
            expected_rng.range(0, 4);
            expected_rng.range(0, 4);
            origin = (origin.0 + delta.0, origin.1 + delta.1);
            assert_eq!(effect.remaining(), Some(remaining));
            assert_eq!(rng, expected_rng);
        }
        let delta = effect.step(origin, false, &mut rng).unwrap();
        assert_eq!((origin.0 + delta.0, origin.1 + delta.1), anchor);
        assert_eq!(effect.remaining(), None);
        assert_eq!(rng, expected_rng);
        assert_eq!(effect.step(anchor, false, &mut rng), None);
        effect.request_shake(60);
        let delta = effect.step(anchor, false, &mut rng).unwrap();
        origin = (anchor.0 + delta.0, anchor.1 + delta.1);
        let before = rng;
        let delta = effect.step(origin, true, &mut rng).unwrap();
        assert_eq!((origin.0 + delta.0, origin.1 + delta.1), anchor);
        assert_eq!(rng, before);
        effect.request_shake(16);
        assert_eq!(effect.remaining(), None);
    }
}
