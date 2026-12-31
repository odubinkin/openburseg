//! Runtime movement over typed positions and occupancy. Unsupported nested
//! effects are explicit transaction boundaries, not successful no-ops.
mod motion;

use super::{
    geometry::{cell_distance, Position},
    motion::{MotionProposal, MotionState, Speed, TurnUpdate},
    route::RouteError,
    scheduler::{deadline, DeadlineOrder},
    scripts::GameRandom,
    traversal::{StepDecision, Target},
    Unit, UnitId, UnitLocation, World,
};
use crate::assets::GameAssets;
use std::fmt;

/// The possible pending effect values used by live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingEffect {
    /// The transport alternative for pending effect.
    Transport,
    /// The construction alternative for pending effect.
    Construction,
    /// The building entry alternative for pending effect.
    BuildingEntry,
    /// The crush alternative for pending effect.
    Crush(UnitId),
    /// The projectile alternative for pending effect.
    Projectile,
    /// The world exit alternative for pending effect.
    WorldExit,
    /// The sabotage alternative for pending effect.
    Sabotage,
    /// The temporary control alternative for pending effect.
    TemporaryControl,
    /// The damage alternative for pending effect.
    Damage,
    /// The target link alternative for pending effect.
    TargetLink,
    /// The harvester target alternative for pending effect.
    HarvesterTarget,
    /// The unreachable route alternative for pending effect.
    UnreachableRoute,
    /// The fremen reaction alternative for pending effect.
    FremenReaction,
    /// The palace alternative for pending effect.
    Palace,
    /// The harvester animation alternative for pending effect.
    HarvesterAnimation,
}

/// The possible live error values used by live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveError {
    /// Failure caused by missing unit.
    MissingUnit,
    /// Failure caused by invalid position.
    InvalidPosition,
    /// Failure caused by route.
    Route(RouteError),
    /// The operation is waiting to complete.
    Pending(PendingEffect),
}
impl fmt::Display for LiveError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "field runtime: {self:?}")
    }
}
impl std::error::Error for LiveError {}
impl From<RouteError> for LiveError {
    /// Convert the supplied value into this type.
    ///
    /// - `error` The source error to convert or report.
    ///
    /// Returns the constructed live error.
    fn from(error: RouteError) -> Self {
        Self::Route(error)
    }
}

/// The possible route progress values used by live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteProgress {
    /// The already moving alternative for route progress.
    AlreadyMoving,
    /// The invalid target alternative for route progress.
    InvalidTarget,
    /// The arrived alternative for route progress.
    Arrived,
    /// The turning alternative for route progress.
    Turning,
    /// The started alternative for route progress.
    Started,
    /// The rejected alternative for route progress.
    Rejected,
    /// The no path alternative for route progress.
    NoPath,
}
impl RouteProgress {
    /// Obtain the script result for the route progress.
    ///
    /// Returns the script result.
    pub fn script_result(self) -> i16 {
        i16::from(matches!(
            self,
            Self::AlreadyMoving
                | Self::InvalidTarget
                | Self::Turning
                | Self::Started
                | Self::NoPath
        ))
    }
}

/// `UNIT[12]` may also modify its incoming operand and its script delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteOutcome {
    /// The progress stored for this route outcome.
    pub progress: RouteProgress,
    /// Whether clear argument applies to this route outcome.
    pub clear_argument: bool,
    /// The delay associated with this route outcome, when present.
    pub delay: Option<u16>,
}
impl RouteOutcome {
    /// Construct the route outcome with the supplied initial state.
    ///
    /// - `progress` The progress used by this operation.
    ///
    /// Returns the constructed route outcome.
    fn new(progress: RouteProgress) -> Self {
        Self {
            progress,
            clear_argument: false,
            delay: None,
        }
    }
    /// Obtain the script result for the route outcome.
    ///
    /// Returns the script result.
    pub fn script_result(self) -> i16 {
        self.progress.script_result()
    }
}

/// Details of the move result from this operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveResult {
    /// The from stored for this move result.
    pub from: Position,
    /// The to stored for this move result.
    pub to: Position,
    /// Whether arrived applies to this move result.
    pub arrived: bool,
    /// Whether restored ground applies to this move result.
    pub restored_ground: bool,
}
/// The possible motion tick values used by live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionTick {
    /// No operation is active.
    Idle,
    /// The turned alternative for motion tick.
    Turned(TurnUpdate),
    /// The moved alternative for motion tick.
    Moved(MoveResult),
}

/// Source collision-window predicate over in-world subcell positions.
/// The original's lower Y bound is also its nonzero result.
///
/// - `first` The first item in the operation.
/// - `second` The second used by this operation.
///
/// Returns whether the collision window test or action succeeded.
pub fn collision_window(first: Position, second: Position) -> bool {
    first.y != 256 && first.x.abs_diff(second.x) <= 256 && first.y.abs_diff(second.y) <= 256
}

/// The six field deadlines are independent game clocks, not render frames.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct FieldClock {
    /// The deadlines stored for this field clock.
    deadlines: [u64; 6],
}
/// The field due used by the live module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldDue {
    /// Whether motion applies to this field due.
    pub motion: bool,
    /// Whether turning applies to this field due.
    pub turning: bool,
    /// Whether aim applies to this field due.
    pub aim: bool,
    /// Whether scripts applies to this field due.
    pub scripts: bool,
    /// The animation state or sequence to use.
    pub animation: bool,
    /// The player's selection and input state.
    pub control: bool,
}
impl FieldClock {
    /// Periods used by field clock.
    pub const PERIODS: [u64; 6] = [3, 2, 20, 5, 5, 60];
    /// Read the deadlines recorded in the field clock.
    ///
    /// Returns the deadlines values in the order shown by the signature.
    pub fn deadlines(self) -> [u64; 6] {
        self.deadlines
    }
    /// Advance the field clock.
    ///
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the advance.
    pub fn advance(&mut self, now: u64) -> FieldDue {
        use DeadlineOrder::{Signed, Unsigned};
        let order = [Unsigned, Unsigned, Unsigned, Signed, Signed, Signed];
        let due: [bool; 6] = std::array::from_fn(|i| {
            deadline(now, &mut self.deadlines[i], Self::PERIODS[i], order[i])
        });
        FieldDue {
            motion: due[0],
            turning: due[1],
            aim: due[2],
            scripts: due[3],
            animation: due[4],
            control: due[5],
        }
    }
}

impl World {
    /// Obtain the unit mut for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the matching field unit, or a live-world error if the action cannot be resolved.
    pub(super) fn unit_mut(&mut self, id: UnitId) -> Result<&mut Unit, LiveError> {
        self.units
            .get_mut(id.0)
            .filter(|u| u.allocated())
            .ok_or(LiveError::MissingUnit)
    }

    /// Assign the simple explicit cell target. Occupied targets must use
    /// the full object/link path, not be silently treated as empty ground.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn set_ground_destination(
        &mut self,
        id: UnitId,
        cell: crate::mission::Cell,
    ) -> Result<(), LiveError> {
        if cell.x >= 64 || cell.y >= 64 {
            return Err(LiveError::InvalidPosition);
        }
        let t = self.map.at(cell);
        if (t.has_registered_object() && t.unit != Some(id)) || t.has_building_object() {
            return Err(LiveError::Pending(PendingEffect::TargetLink));
        }
        let u = self.unit_mut(id)?;
        if u.movement_target != Some(Target::Cell(cell)) {
            u.movement_target = Some(Target::Cell(cell));
            u.motion.route.clear();
        }
        Ok(())
    }

    /// 0452C2: an empty terminated route is a genuine source branch,
    /// not a successful movement. It can clear targets, order or transport.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the routing outcome and progress state, or a live-world error if the action cannot be resolved.
    pub fn route_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
        random: &mut GameRandom,
    ) -> Result<RouteOutcome, LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let result = w.route_inner(assets, id, target, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(result)
    }
    /// Route the inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the routing outcome and progress state, or a live-world error if the action cannot be resolved.
    pub(super) fn route_inner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
        rng: &mut GameRandom,
    ) -> Result<RouteOutcome, LiveError> {
        use crate::mission::Order;
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        if u.motion.destination.is_some() {
            return Ok(RouteOutcome::new(RouteProgress::AlreadyMoving));
        }
        let Some(target) = target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(RouteOutcome::new(RouteProgress::InvalidTarget));
        };
        let Some(goal) = self.route_destination(id, target) else {
            // A still-allocated suspended target without a map coordinate
            // reaches the source outside-rectangle return, not the
            // invalid-status early return.
            let actor = self.unit_mut(id)?;
            actor.motion.route.clear();
            actor.movement_target = None;
            return Ok(RouteOutcome::new(RouteProgress::Arrived));
        };
        let start = u.cell().ok_or(LiveError::InvalidPosition)?;
        let mut clear_argument = false;
        if u.kind.id() == 16 && !matches!(target, Target::Building(_)) {
            // The Harvester reads the tile's slot even when the marker
            // belongs to a building, then looks up a FIELD at that index.
            let tile = self.map.at(goal);
            // The shared admission can exist even with no issued FIELD
            // identity, or while the BUILD admission is detached/retired.
            let rank = tile.shared_admission().or_else(|| {
                let building = tile.building?;
                self.buildings.get(building.0)?.admission
            });
            let marker = match rank {
                Some(rank) => self
                    .field_allocations
                    .retained_field_at_index(rank)
                    .and_then(|id| self.issued_unit(id)),
                None => self.field_marker_actor(goal),
            };
            if let Some(q) = marker {
                if matches!(
                    q.order,
                    Order::AreaGuard | Order::Return | Order::Ambush | Order::Sabotage
                ) {
                    let u = self.unit_mut(id)?;
                    u.motion.route.clear();
                    u.movement_target = None;
                    clear_argument = true;
                }
            }
        }
        let mut outcome = RouteOutcome::new(RouteProgress::NoPath);
        outcome.clear_argument = clear_argument;
        if start == goal || !self.map.active(goal) {
            let u = self.unit_mut(id)?;
            u.motion.route.clear();
            u.movement_target = None;
            outcome.progress = RouteProgress::Arrived;
            return Ok(outcome);
        }
        let actor = self.unit(id).unwrap().clone();
        let mut motion = actor.motion.clone();
        if motion.route.next().is_none() {
            let path = self.plan_unit_route_for(assets, id, target, actor.movement_target)?;
            motion.route.install(&path);
            if motion.route.next().is_none() {
                self.unit_mut(id)?.motion = motion;
                self.unit_mut(id)?.movement_target = None;
                if actor.kind.id() == 25 {
                    outcome.delay = Some(720);
                }
                if !self.map.active(start) {
                    if actor.attack_target.is_some() {
                        self.release_unit(assets, id)?;
                    }
                } else if actor.attack_target.is_some() && actor.kind.id() != 16 {
                    if matches!(actor.transport.link, Some(Target::Building(b)) if self.buildings.get(b.0).is_some_and(|v| v.kind.id() == 13))
                    {
                        self.request_route_transport(assets, id, rng)?;
                    } else if self.manual_owner(actor.owner) {
                        self.unit_mut(id)?.attack_target = None;
                        // Replacing the UNIT context clears any delay written
                        // by the failed route before this order dispatch.
                        if self.dispatch_combat_order(assets, id, 3)? {
                            outcome.delay = None;
                        }
                    } else if actor.order == Order::Deploy {
                        self.unit_mut(id)?.attack_target = None;
                    } else if self.dispatch_combat_order(assets, id, 4)? {
                        outcome.delay = None;
                    }
                } else {
                    self.request_route_transport(assets, id, rng)?;
                }
                return Ok(outcome);
            }
        } else if matches!(actor.movement_target, Some(Target::Unit(_))) {
            motion
                .route
                .truncate_for_target_distance(cell_distance(goal, start));
        }
        let Some(direction) = motion.route.next() else {
            // coverage-exclude-start: A newly installed route was checked above, and a cached route is truncated to a positive distance after the start == goal return.
            self.unit_mut(id)?.motion = motion;
            return Ok(outcome);
        }; // coverage-exclude-end
        let meta = &assets.catalog.fields[actor.kind.id()];
        if motion.primary.current != direction.heading() {
            motion
                .primary
                .request(direction.heading(), false, meta.turn_rate_base);
            self.unit_mut(id)?.motion = motion;
            outcome.progress = RouteProgress::Turning;
        } else {
            outcome.progress =
                self.commit_prepared_step(assets, id, actor.movement_target, motion)?;
        }
        Ok(outcome)
    }
}

/// One visited FIELD actor, including its motion, turn and script results.
/// The outer scheduler owns the live roster cursor and actor transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldUnitReport {
    /// The motion associated with this field unit report, when present.
    pub motion: Option<MotionTick>,
    /// The turns associated with this field unit report, when present.
    pub turns: Option<[TurnUpdate; 2]>,
    /// The script associated with this field unit report, when present.
    pub script: Option<super::host::ScriptRun>,
}

impl World {
    /// One motion-deadline reload/steering suffix, shared by ordinary
    /// aircraft and projectiles. Guidance uses the position written by
    /// movement, including a retained Sonic endpoint after removal. Only
    /// eligible air targets replace the short destination for aiming.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    pub(super) fn tick_field_reload(&mut self, assets: &GameAssets, id: UnitId) {
        let Some(u) = self.issued_unit(id).filter(|u| u.combat.reload != 0) else {
            return;
        };
        let meta = &assets.catalog.fields[u.kind.id()];
        if meta.movement_class == 4 && meta.movement_flags & 0x8000 == 0 {
            let mut aim = u.motion.destination.unwrap_or_default();
            if let Some(Target::Unit(target)) = u.attack_target {
                // The saved operand reads its FIELD admission even after reuse.
                if let Some(aircraft) = self
                    .field_operand_record(target)
                    .filter(|record| assets.catalog.fields[record.kind.id()].movement_class == 4)
                {
                    aim = aircraft.marker_position();
                }
            }
            let angle = assets.geometry.bearing(u.marker_position(), aim);
            self.units[id.0]
                .motion
                .primary
                .request(angle, false, meta.turn_rate_base);
        }
        self.units[id.0].combat.reload -= 1;
    }

    /// Source FIELD phase order: reaction, target feedback, aim, motion,
    /// turning, ownership, registration, animation, UNIT, queued order,
    /// then special-action expiry. A newly suspended actor still owns its
    /// context and must finish the reached suffix of this visit. An actor
    /// already suspended at entry, or retired by a child, cannot run it.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `due` The due used by this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns the resulting `FieldUnitReport`, or a host error if the script operation cannot complete.
    pub fn field_unit_pass_elapsed(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        due: FieldDue,
        viewport: super::scripts::Viewport,
        random: &mut super::scripts::GameRandom,
        elapsed: u16,
    ) -> Result<FieldUnitReport, super::host::HostError> {
        self.field_visit::<true>(assets, id, due, viewport, random, elapsed)
    }

    /// The scheduler rolls back the whole actor, including scripts and the tail.
    /// Every error must propagate to the enclosing world and RNG transaction.
    ///
    /// - `assets` Game rules and entity definitions.
    /// - `id` Actor to advance.
    /// - `random` Simulation random stream.
    /// - `viewport` Map region visible to scripts.
    /// - `due` Scheduled updates for this visit.
    /// - `elapsed` Ticks since the previous visit.
    ///
    /// Returns the actor report or the first failed update.
    pub(super) fn scheduled_field_visit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        due: FieldDue,
        viewport: super::scripts::Viewport,
        random: &mut super::scripts::GameRandom,
        elapsed: u16,
    ) -> Result<FieldUnitReport, super::host::HostError> {
        self.field_visit::<false>(assets, id, due, viewport, random, elapsed)
    }

    /// Standalone callers roll back only the prefix preceding UNIT execution.
    ///
    /// - `assets` Game rules and entity definitions.
    /// - `id` Actor to advance.
    /// - `random` Simulation random stream.
    /// - `viewport` Map region visible to scripts.
    /// - `due` Scheduled updates for this visit.
    /// - `elapsed` Ticks since the previous visit.
    ///
    /// Returns the actor report or the first failed update.
    fn field_visit<const STANDALONE: bool>(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        due: FieldDue,
        viewport: super::scripts::Viewport,
        random: &mut super::scripts::GameRandom,
        elapsed: u16,
    ) -> Result<FieldUnitReport, super::host::HostError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let mut report = FieldUnitReport {
            motion: None,
            turns: None,
            script: None,
        };
        if actor.position().is_none() || self.frigate_blocked(&actor) {
            return Ok(report);
        }
        let checkpoint = STANDALONE.then(|| (self.clone(), *random));
        let result = (|| {
            if actor.kind.id() == 26 && actor.transport.frigate_waiting {
                self.unit_mut(id)?.transport.frigate_waiting = false;
            }
            let meta = &assets.catalog.fields[actor.kind.id()];
            if actor.owner == crate::mission::House::Fremen
                && matches!(actor.kind.id(), 3 | 5)
                && actor.order != crate::mission::Order::Deploy
                && i32::from(actor.health as i16) < i32::from(meta.stats.max_health as i16) * 2
            {
                self.request_combat_order(assets, id, 11)?;
                let target = self.choose_combat_target(assets, id, 4)?;
                self.assign_combat_target(assets, id, target)?;
            }
            self.tick_target_effect(id, elapsed);
            if due.aim && meta.stats.flags & 0x40 != 0 {
                // Periodic aiming reads the saved admission even during vacancy.
                if let Some(to) = self
                    .unit(id)
                    .and_then(|u| u.attack_target)
                    .and_then(|target| self.retained_operand_position(assets, target))
                {
                    let from = self
                        .unit(id)
                        .ok_or(LiveError::MissingUnit)?
                        .script_position();
                    self.request_turn(assets, id, assets.geometry.bearing(from, to), true)?;
                    self.refresh_unit_sprite(assets, id)?;
                    self.unit_mut(id)?.combat.firing = false;
                }
            }
            if due.motion {
                report.motion = Some(if matches!(actor.kind.id(), 18..=24) {
                    self.tick_projectile_in_transaction(assets, id, random)?
                } else {
                    let moved = self.tick_motion_inner::<true>(assets, id, random)?;
                    self.tick_field_reload(assets, id);
                    moved
                });
            }
            if self.unit(id).is_none() {
                // Retirement removes occupancy and sprites immediately.
                // When turning is due, the visit still advances the axes
                // in the retained FIELD record before leaving it.
                if due.turning {
                    let motion = &mut self.units[id.0].motion;
                    let primary = motion.primary.advance();
                    let secondary = if meta.stats.flags & 0x40 != 0 {
                        motion.secondary.advance()
                    } else {
                        TurnUpdate::default()
                    };
                    report.turns = Some([primary, secondary]);
                }
                return Ok(());
            }
            if due.turning {
                report.turns = Some(self.turn_unit(assets, id)?);
                self.unit_mut(id)?.combat.firing = false;
            }
            if due.control {
                self.expire_control(assets, id, 1)?;
            }
            let unit = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
            if assets.catalog.fields[unit.kind.id()].movement_class != 4 {
                if let Some(position) = unit.position() {
                    // FIELD's combined lookup can name a valid admission
                    // before it has ever held a live actor.
                    if position == Position::OFF_MAP
                        || position
                            .cell()
                            .is_some_and(|c| !self.map.at(c).has_registered_object())
                    {
                        self.register_field_at(assets, id, position)?;
                    }
                }
            }
            if due.animation {
                self.tick_unit_animation(assets, id)?;
            }
            Ok::<(), LiveError>(())
        })();
        if let Err(error) = result {
            if let Some((world, rng)) = checkpoint {
                *self = world;
                *random = rng;
            }
            return Err(error.into());
        }
        if due.scripts && self.unit(id).is_some() {
            report.script =
                Some(self.run_unit_script_inner::<STANDALONE>(assets, id, viewport, random, None)?);
        }
        // Source FIELD tail follows UNIT, never an incomplete callback.
        // Its visit gate was evaluated before movement, not after arrival.
        if !matches!(report.script, Some(super::host::ScriptRun::Pending { .. })) {
            self.finish_queued_order(assets, id)?;
            self.tick_special_effect(assets, id, elapsed)?;
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests;
