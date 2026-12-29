//! Logical mission clock and the four-phase stock gameplay loop.
//!
//! One observed game tick runs FIELD and then one secondary phase. Deadlines
//! are anchored to the observed tick (not a catch-up loop). A pending actor
//! transaction stops the pass without replaying already committed actors.
mod clocks;
pub(super) use clocks::{deadline, DeadlineOrder};
pub use clocks::{
    BuildingClock, BuildingDue, CreditChange, CreditCounter, HouseClock, HouseDue, OutcomeClock,
};
mod frame;
mod panel;
mod results;
mod session;

use super::{
    allocation::{ActiveRosterCursor, BuildVisit, BuildingPresence},
    economy::{outcome, CreditWarning, MissionOutcome, OutcomeInput},
    host::{HostError, ScriptRun},
    live::{FieldClock, FieldDue, LiveError, MotionTick, PendingEffect},
    scripts::{GameRandom, PassEnd, TeamClock, Viewport},
    teams::TeamId,
    BuildingId, UnitId, World,
};
use crate::{
    assets::GameAssets,
    audio::dispatch::{Command, Dispatcher, Preferences},
    emc::CallbackRequest,
    mission::House,
};

/// Rotating secondary actor passes that follow the field-unit pass.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Phase {
    /// Observe active team scripts.
    #[default]
    Teams,
    /// Observe the first building and construction pass.
    Buildings,
    /// Observe house-level economy and mission state.
    Houses,
    /// Observe the second building pass before returning to teams.
    BuildingsAgain,
}

impl Phase {
    /// Determine which secondary phase should run after this observation.
    ///
    /// - `interrupted` Whether new gameplay input interrupted the current phase.
    ///
    /// Returns the same phase when interrupted, otherwise the next phase in the four-pass cycle.
    pub fn next(self, interrupted: bool) -> Self {
        if interrupted {
            return self;
        }
        match self {
            Self::Teams => Self::Buildings,
            Self::Buildings => Self::Houses,
            Self::Houses => Self::BuildingsAgain,
            Self::BuildingsAgain => Self::Teams,
        }
    }
}

/// The simulation participant or world service associated with an observed pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    /// A field unit identified by its stable unit ID.
    Unit(UnitId),
    /// A building identified by its structure ID.
    Building(BuildingId),
    /// A retained terrain-construction record classified by its building kind.
    RetainedTerrain(crate::mission::BuildingKind),
    /// A team observed at its roster index.
    Team(usize),
    /// The house whose periodic update is running.
    House(House),
    /// The mission reinforcement service.
    Reinforcements,
    /// The palace weapon and recharge service.
    Palace,
    /// The battlefield visibility update.
    Visibility,
}
/// A completed logical work boundary at which a newly observed gameplay
/// command may interrupt the pass. A host with no new observation returns
/// false; no CPU/device interrupt or synthetic time budget is involved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassBoundary {
    /// An individual actor has completed its current work.
    Actor(Actor),
    /// The field pass has finished before the secondary phase begins.
    FieldsFinished,
}

/// A host failure or pending callback that suspends the current pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    /// A host error prevented the actor from completing.
    Host(HostError),
    /// An EMC callback requires a subsequent observation.
    Callback {
        /// Callback request retained so the same operation can resume.
        request: CallbackRequest,
        /// Optional world effect waiting for the callback to complete.
        effect: Option<PendingEffect>,
    },
}
/// The actor and cause recorded when an observed pass cannot continue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blocked {
    /// Participant that was active when the pass suspended.
    pub actor: Actor,
    /// Host error or callback boundary that prevented completion.
    pub reason: BlockReason,
}
impl From<HostError> for BlockReason {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed block reason.
    fn from(value: HostError) -> Self {
        Self::Host(value)
    }
}
impl From<LiveError> for BlockReason {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed block reason.
    fn from(value: LiveError) -> Self {
        Self::Host(value.into())
    }
}
/// Translate an observed EMC run into the scheduler's completion or suspension state.
///
/// - `run` Host result of the unit, building, or retained script.
///
/// Returns whether the script halted, or the callback boundary that blocked completion.
fn script_result(run: ScriptRun) -> Result<bool, BlockReason> {
    match run {
        ScriptRun::Finished { reason, .. } => Ok(reason == PassEnd::Halted),
        ScriptRun::Pending {
            request, effect, ..
        } => Err(BlockReason::Callback { request, effect }),
    }
}

/// Details of the frame report from this operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameReport {
    /// The logical tick at which to perform the operation.
    pub tick: u64,
    /// The number of elapsed logical ticks.
    pub elapsed_ticks: u64,
    /// The phase stored for this frame report.
    pub phase: Phase,
    /// A new gameplay command was observed during this pass.
    pub interrupted: bool,
    /// FIELD returned with the interrupt latch before phase selection.
    pub secondary_skipped: bool,
    /// The field due stored for this frame report.
    pub field_due: FieldDue,
    /// The building due associated with this frame report, when present.
    pub building_due: Option<BuildingDue>,
    /// The house due associated with this frame report, when present.
    pub house_due: Option<HouseDue>,
    /// Whether team due applies to this frame report.
    pub team_due: bool,
    /// The units stored for this frame report.
    pub units: usize,
    /// The skipped frigates stored for this frame report.
    pub skipped_frigates: usize,
    /// The moved stored for this frame report.
    pub moved: usize,
    /// The buildings stored for this frame report.
    pub buildings: usize,
    /// The teams stored for this frame report.
    pub teams: usize,
    /// The houses stored for this frame report.
    pub houses: usize,
    /// The reinforcement associated with this frame report, when present.
    pub reinforcement: Option<super::transport::ReinforcementReport>,
    /// The replenished associated with this frame report, when present.
    pub replenished: Option<usize>,
    /// The credit associated with this frame report, when present.
    pub credit: Option<CreditChange>,
    /// The outcome associated with this frame report, when present.
    pub outcome: Option<MissionOutcome>,
}

/// The possible progress values used by scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// The operation is waiting for its next observation.
    Waiting,
    /// The operation cannot continue at this boundary.
    Blocked {
        /// The accumulated report of the operation.
        report: FrameReport,
        /// The at stored for this blocked.
        at: Blocked,
    },
    /// The requested operation completed.
    Completed(FrameReport),
    /// The ended alternative for progress.
    Ended(MissionOutcome),
    /// The restart requested alternative for progress.
    RestartRequested,
}

/// The possible work values used by scheduler.
#[derive(Debug, Clone)]
enum Work {
    /// The fields alternative for work.
    Fields {
        /// The current pointer position or cursor state.
        cursor: ActiveRosterCursor,
    },
    /// The buildings alternative for work.
    Buildings {
        /// The current pointer position or cursor state.
        cursor: ActiveRosterCursor,
    },
    /// The teams alternative for work.
    Teams {
        /// The current pointer position or cursor state.
        cursor: usize,
    },
    /// The houses alternative for work.
    Houses {
        /// The current pointer position or cursor state.
        cursor: usize,
        /// Whether missile done applies to this houses.
        missile_done: bool,
        /// Whether reinforcement done applies to this houses.
        reinforcement_done: bool,
        /// Whether cap done applies to this houses.
        cap_done: bool,
    },
    /// The field return alternative for work.
    FieldReturn,
    /// The tail alternative for work.
    Tail,
}

/// The frame used by the scheduler module.
#[derive(Debug, Clone)]
struct Frame {
    /// The visible battlefield bounds for this operation.
    viewport: Viewport,
    /// The schedule tick stored for this frame.
    schedule_tick: u64,
    /// The accumulated report of the operation.
    report: FrameReport,
    /// The work stored for this frame.
    work: Work,
}

/// The input caller is suspended after its elapsed-clock and display
/// observation. The window owns display time, not a second gameplay pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum PanelContinuation {
    /// The opening starport alternative for panel continuation.
    OpeningStarport,
    /// The selecting alternative for panel continuation.
    Selecting,
    /// The product alternative for panel continuation.
    Product(i16),
    /// The starport alternative for panel continuation.
    Starport,
    /// The restored alternative for panel continuation.
    Restored,
}

/// The suspended panel pass used by the scheduler module.
#[derive(Debug, Clone, Copy, save_derive::Save)]
struct SuspendedPanelPass {
    /// The facility producing or offering the selected item.
    producer: super::BuildingId,
    /// The logical tick at which to perform the operation.
    tick: u64,
    /// The number of elapsed ticks since the last observation.
    elapsed: u64,
    /// The visible battlefield bounds for this operation.
    viewport: Viewport,
    /// The continuation stored for this suspended panel pass.
    continuation: PanelContinuation,
}

/// The possible gameplay callback values used by scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum GameplayCallback {
    /// The operation is waiting to complete.
    Pending,
    /// The deferred alternative for gameplay callback.
    Deferred,
    /// The operation is active.
    Active,
}

/// Session gameplay time advances only when a gameplay or ceremony
/// callback is active. Local host passes and display observations are
/// separate clocks; the first hover installs the ordinary callback.
#[derive(Debug, Clone, Copy, save_derive::Save)]
struct RuntimeClock {
    /// The current tick on this operation's clock.
    now: u64,
    /// The credit now stored for this runtime clock.
    credit_now: u64,
    /// The mission start stored for this runtime clock.
    mission_start: u64,
    /// The callback invoked when the associated operation is reached.
    callback: GameplayCallback,
}

impl RuntimeClock {
    /// Observe the gameplay.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `mission_active` Whether mission active applies to this operation.
    fn observe_gameplay(&mut self, elapsed: u64, mission_active: bool) {
        self.credit_now = self.credit_now.saturating_add(elapsed);
        if mission_active {
            self.now = self.now.saturating_add(elapsed);
        }
    }
}

/// Logical scheduler deadlines, useful for tracing a mission transition
/// without exposing actor internals or source memory layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissionTiming {
    /// The current tick on this operation's clock.
    pub now: u64,
    /// The credit now stored for this mission timing.
    pub credit_now: u64,
    /// The phase stored for this mission timing.
    pub phase: Phase,
    /// The field stored for this mission timing.
    pub field: [u64; 6],
    /// The structure to inspect or update.
    pub building: [u64; 4],
    /// The house selected for this operation.
    pub house: [u64; 6],
    /// The team stored for this mission timing.
    pub team: u64,
    /// The stock stored for this mission timing.
    pub stock: u64,
    /// The outcome stored for this mission timing.
    pub outcome: u64,
    /// The upkeep start stored for this mission timing.
    pub upkeep_start: u64,
}

/// Immutable scheduling decisions. Campaign restores omit this field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Schedule {
    /// Interruptible passes, scenario outcome and latched owner cap.
    #[default]
    Campaign,
    /// Complete every pass. The authority runs bots and resolves elimination.
    Match,
}

impl Schedule {
    /// Apply the cap to the session's owner set at the HOUSE boundary.
    /// - `world` Live balances, storage and participation.
    /// - `current` Last owner visited by the scheduler.
    fn cap(self, world: &mut World, current: House) {
        match self {
            Self::Campaign => world.cap_house_credits(current),
            Self::Match => {
                for h in House::ALL {
                    if world.houses[h.id()].active {
                        world.cap_house_credits(h);
                    }
                }
            }
        }
    }
}

/// File-only mission driver. All mutable simulation state and the random
/// stream are owned here. UI input/rendering and audio are not synthesized.
/// Automation is a latched world-state gate, with explicit caller control
/// for test fixtures; non-human ownership alone does not enable it.
#[derive(Debug, Clone, save_derive::Save)]
pub struct MissionSimulation {
    /// Fixed before the first pass, reconstructed as campaign on load.
    #[transient]
    schedule: Schedule,
    /// The mission world with the current entity and terrain state.
    world: World,
    /// The mission random number stream, advanced when a draw is needed.
    random: GameRandom,
    /// The phase stored for this mission simulation.
    phase: Phase,
    /// The last tick stored for this mission simulation.
    last_tick: u64,
    /// The start tick stored for this mission simulation.
    start_tick: u64,
    /// The display tick stored for this mission simulation.
    display_tick: u32,
    /// The session display tick stored for this mission simulation.
    session_display_tick: u32,
    /// The credit elapsed stored for this mission simulation.
    credit_elapsed: u16,
    /// The marker observations since pass stored for this mission simulation.
    marker_observations_since_pass: u64,
    /// The market elapsed since pass stored for this mission simulation.
    market_elapsed_since_pass: u64,
    /// The suspended panel associated with this mission simulation, when present.
    suspended_panel: Option<SuspendedPanelPass>,
    /// The runtime clock associated with this mission simulation, when present.
    runtime_clock: Option<RuntimeClock>,
    /// The field stored for this mission simulation.
    field: FieldClock,
    /// The structure to inspect or update.
    building: BuildingClock,
    /// The house selected for this operation.
    house: HouseClock,
    /// The team stored for this mission simulation.
    team: TeamClock,
    /// The ending stored for this mission simulation.
    ending: OutcomeClock,
    /// The credit stored for this mission simulation.
    credit: CreditCounter,
    /// The outcome to read or propagate.
    result: MissionOutcome,
    /// Whether restart requested applies to this mission simulation.
    restart_requested: bool,
    /// The upkeep start stored for this mission simulation.
    upkeep_start: u64,
    /// Mission deadline on the clock that advances this mission simulation.
    mission_deadline: u64,
    /// The current owner stored for this mission simulation.
    current_owner: House,
    /// The building counts stored for this mission simulation.
    building_counts: [usize; 2],
    /// The frame to render, decode, or advance.
    #[transient]
    frame: Option<Frame>,
    /// The audio associated with this mission simulation, when present.
    audio: Option<Dispatcher>,
    /// The preferences stored for this mission simulation.
    preferences: Preferences,
}

impl MissionSimulation {
    /// Obtain the world for the mission simulation.
    ///
    /// Returns the world.
    pub fn world(&self) -> &World {
        &self.world
    }
    /// Input and external changes are allowed only between complete passes.
    ///
    /// Returns the world mut if it is available.
    pub fn world_mut(&mut self) -> Option<&mut World> {
        (self.frame.is_none()
            && self.suspended_panel.is_none()
            && self.result == MissionOutcome::Running)
            .then_some(&mut self.world)
    }

    /// Commit selected HUD status and the cursor's FIELD write gate before actor work.
    ///
    /// - `control` The player's selection and input state.
    pub fn observe_selected_hud(&mut self, control: &super::control::Control) {
        if self.frame.is_none()
            && self.result == MissionOutcome::Running
            && self
                .suspended_panel
                .is_none_or(|p| p.continuation == PanelContinuation::Restored)
        {
            self.world.observe_selected_production_status(control);
            self.world
                .observe_selection_marker_motion(control.selection);
        }
    }

    /// Sample the pointer at the input tail, before actors are run. A
    /// resumed panel continues with the pointer restored by its loader.
    ///
    /// - `y` The vertical coordinate.
    pub fn observe_battlefield_cursor_y(&mut self, y: i32) {
        if self.frame.is_none()
            && self.result == MissionOutcome::Running
            && self
                .suspended_panel
                .is_none_or(|p| p.continuation == PanelContinuation::Restored)
        {
            self.world.battlefield_cursor_y = Some(y as u16);
        }
    }

    /// Obtain the battlefield cursor vertical coordinate for the mission simulation.
    ///
    /// Returns the battlefield cursor vertical coordinate if it is available.
    pub fn battlefield_cursor_y(&self) -> Option<i32> {
        self.world.battlefield_cursor_y.map(|y| i32::from(y as i16))
    }

    /// Observe the prior grid direction and the current slow-pan countdown
    /// before FIELD can change them.
    ///
    /// - `pan` The pan, if supplied.
    pub fn observe_battlefield_grid_pan(&mut self, pan: Option<super::camera::GridPanState>) {
        if self.frame.is_none()
            && self.result == MissionOutcome::Running
            && self
                .suspended_panel
                .is_none_or(|p| p.continuation == PanelContinuation::Restored)
        {
            self.world.battlefield_grid_pan = pan;
        }
    }

    /// Exclusive interactive display motion. Ordinary gameplay samples it
    /// inside the observation, after music and before actor work.
    /// A blocked frame may not consume another display observation.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `pan_request` Whether to pan request.
    ///
    /// Returns the camera displacement if it is available.
    pub fn camera_displacement(
        &mut self,
        origin: (i32, i32),
        pan_request: bool,
    ) -> Option<(i32, i32)> {
        if self.frame.is_some() || self.result != MissionOutcome::Running {
            return None;
        }
        let rng = self
            .world
            .skirmish
            .as_mut()
            .map_or(&mut self.random, |net| &mut net.cosmetic);
        self.world
            .camera_effects
            .step_gameplay(origin, pan_request, rng)
    }

    /// Read the random recorded in the mission simulation.
    ///
    /// Returns the random.
    pub fn random(&self) -> GameRandom {
        self.random
    }
    /// Read the phase recorded in the mission simulation.
    ///
    /// Returns the phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    /// Obtain the tick for the mission simulation.
    ///
    /// Returns the tick.
    pub fn tick(&self) -> u64 {
        self.last_tick
    }
    /// Read the credit recorded in the mission simulation.
    ///
    /// Returns the credit.
    pub fn credit(&self) -> CreditCounter {
        self.credit
    }
    /// Obtain the outcome for the mission simulation.
    ///
    /// Returns the outcome.
    pub fn outcome(&self) -> MissionOutcome {
        self.result
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod gameplay_tests;

#[cfg(test)]
mod replay_tests;

/// Authored renderer workload, excluded from production builds.
#[cfg(any(test, feature = "test-support"))]
pub mod scenario;
