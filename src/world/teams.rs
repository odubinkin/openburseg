//! Typed TEAM.EMC runtime. Membership is a single logical association,
//! independent of actor slots, console descriptors and script contexts.
use super::{
    allocation::{ActiveRosterCursor, FieldPresence},
    geometry::{cell_distance, Position},
    host::{HostError, ScriptRun},
    live::LiveError,
    scripts::{
        common_callback, CallbackReply, GameRandom, PassPolicy, PassStep, ScriptPass, ScriptState,
    },
    traversal::Target,
    UnitId, World,
};
use crate::{
    assets::GameAssets,
    emc::{CallbackRequest, Module, Vm},
    mission::{Cell, Heading, House, TeamSpawn},
};

/// The team ID used by the teams module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamId(pub usize);

/// The possible staging values used by teams.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub enum Staging {
    /// No value has been selected.
    #[default]
    None,
    /// The cell alternative for staging.
    Cell(Cell),
    /// The state is ready for the next operation.
    Ready,
}

/// The team state maintained across observations.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct TeamState {
    /// The order to assign or inspect.
    pub order: u16,
    /// The initial order stored for this team state.
    pub initial_order: u16,
    /// The center point of the affected area.
    pub center: Position,
    /// The staging stored for this team state.
    pub staging: Staging,
    /// The selected entity, cell, or other target.
    pub target: Option<Target>,
    /// The members stored for this team state.
    members: Vec<UnitId>,
}
impl TeamState {
    /// Construct the team state with the supplied initial state.
    ///
    /// - `setup` The setup used by this operation.
    ///
    /// Returns the constructed team state.
    pub(super) fn new(setup: TeamSpawn) -> Self {
        Self {
            order: u16::from(setup.script_entry),
            initial_order: u16::from(setup.script_entry),
            center: Position::default(),
            staging: Staging::None,
            target: None,
            members: Vec::new(),
        }
    }
    /// Obtain the members for the team state.
    ///
    /// Returns the members.
    pub fn members(&self) -> &[UnitId] {
        &self.members
    }
    /// Obtain the count for the team state.
    ///
    /// Returns the number of elements.
    pub fn count(&self) -> u16 {
        self.members.len() as u16
    }
}

impl World {
    /// Obtain the team target word for the mission world.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the team target word.
    fn team_target_word(&self, target: Option<Target>) -> u16 {
        target
            .and_then(|target| self.script_target_word(target))
            .unwrap_or(0)
    }

    /// A new team pool has no active records, memberships or script state.
    /// The native roster is authoritative; no separate cached pointer queue
    /// needs rebuilding. Use only when resetting the mission's team pool.
    pub fn reset_teams(&mut self) {
        self.teams.clear();
        self.team_states.clear();
        self.scripts.teams.clear();
    }

    /// Obtain the team state for the mission world.
    ///
    /// - `team` The team used by this operation.
    ///
    /// Returns the team state if it is available.
    pub fn team_state(&self, team: TeamId) -> Option<&TeamState> {
        self.team_states.get(team.0)
    }

    /// Obtain the team of for the mission world.
    ///
    /// - `unit` The identity of the field unit to inspect or update.
    ///
    /// Returns the team of if it is available.
    pub fn team_of(&self, unit: UnitId) -> Option<TeamId> {
        self.unit(unit)?;
        self.team_states
            .iter()
            .position(|t| t.members.contains(&unit))
            .map(TeamId)
    }

    /// Mark the contact team.
    ///
    /// - `unit` The identity of the field unit to inspect or update.
    pub(super) fn mark_contact_team(&mut self, unit: Option<UnitId>) {
        // Unlike ordinary membership resolution, contact addresses the
        // following TEAM context, or the first one for an unteamed unit.
        let index = unit
            .and_then(|id| self.team_of(id))
            .map_or(0, |team| team.0 + 1);
        if let Some(state) = self.scripts.teams.get_mut(index) {
            state.vm.mark_team_contact();
        }
    }

    /// Obtain the team IDs for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns an iterator over team IDs.
    pub fn team_ids(&self, owner: Option<House>) -> impl Iterator<Item = TeamId> + '_ {
        self.teams
            .iter()
            .enumerate()
            .filter(move |(_, t)| owner.is_none_or(|h| t.owner == h))
            .map(|(i, _)| TeamId(i))
    }

    /// Create a bounded logical team and its script context. The original
    /// initializes both current and saved order and a zero countdown.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `setup` The setup used by this operation.
    ///
    /// Returns the team if available, or an error if the operation fails.
    pub fn create_team(
        &mut self,
        assets: &GameAssets,
        setup: TeamSpawn,
    ) -> Result<Option<TeamId>, HostError> {
        if self.teams.len() >= 16 {
            return Ok(None);
        }
        let program = assets
            .programs
            .get(&Module::Team)
            .ok_or(HostError::MissingContext)?;
        let vm = Vm::new(program, usize::from(setup.script_entry))?;
        let id = TeamId(self.teams.len());
        self.teams.push(setup);
        self.team_states.push(TeamState::new(setup));
        self.scripts.teams.push(ScriptState { vm, delay: 0 });
        Ok(Some(id))
    }

    /// Attach a valid member, transferring any previous membership. The
    /// source return is remaining capacity, including zero on the last slot.
    ///
    /// - `team` The team used by this operation.
    /// - `unit` The identity of the field unit to inspect or update.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn attach_team(&mut self, team: TeamId, unit: UnitId) -> Result<u16, LiveError> {
        let setup = *self.teams.get(team.0).ok_or(LiveError::InvalidPosition)?;
        let u = self.unit(unit).ok_or(LiveError::MissingUnit)?;
        if u.owner != setup.owner {
            return Err(LiveError::InvalidPosition);
        }
        self.detach_team(unit);
        let state = &mut self.team_states[team.0];
        state.members.push(unit);
        Ok(setup.max_members.wrapping_sub(state.count()))
    }
    /// Detach the team.
    ///
    /// - `unit` The identity of the field unit to inspect or update.
    ///
    /// Returns the team.
    pub fn detach_team(&mut self, unit: UnitId) -> u16 {
        let Some(team) = self.team_of(unit) else {
            return 0;
        };
        let state = &mut self.team_states[team.0];
        state.members.retain(|&id| id != unit);
        self.teams[team.0].max_members.wrapping_sub(state.count())
    }
    /// Apply the forget team target operation to the mission world.
    ///
    /// - `target` The selected entity, cell, or other target.
    pub(super) fn forget_team_target(&mut self, target: Target) {
        for state in &mut self.team_states {
            if state.target == Some(target) {
                state.target = None;
            }
        }
    }
    /// Set the team target.
    ///
    /// - `team` The team used by this operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `staging` The staging used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn set_team_target(
        &mut self,
        team: TeamId,
        target: Option<Target>,
        staging: Staging,
    ) -> Result<(), LiveError> {
        // TEAM stores a logical target identity, not a physical
        // deployment assertion. Impact retaliation can name an allocated
        // actor which has entered transport or started its death animation
        // since its shot was fired. Never accept a retired identity.
        if target.is_some_and(|t| match t {
            Target::Unit(id) => self.unit(id).is_none(),
            Target::Building(id) => self.allocated_building(id).is_none(),
            _ => t.inline_cell().is_none(),
        }) {
            return Err(LiveError::InvalidPosition);
        }
        let state = self
            .team_states
            .get_mut(team.0)
            .ok_or(LiveError::InvalidPosition)?;
        state.target = target;
        state.staging = match staging {
            Staging::Cell(c) if c.index() == 0 => Staging::None,
            other => other,
        };
        Ok(())
    }
    /// Obtain the deployed members for the mission world.
    ///
    /// - `team` The team used by this operation.
    ///
    /// Returns the resulting collection of `UnitId` records, or a live-world error if the action cannot be resolved.
    fn deployed_members(&self, team: TeamId) -> Result<Vec<UnitId>, LiveError> {
        let setup = self.teams.get(team.0).ok_or(LiveError::InvalidPosition)?;
        let state = &self.team_states[team.0];
        // Source TEAM uses the active FIELD iterator. Initial
        // category-seat order and subsequent append/compaction differ
        // from stable identity creation order. This controls both the
        // first member to find a target and which member consumes a draw.
        Ok(self
            .matching_fields(FieldPresence::Deployed, Some(setup.owner), None)
            .filter(|u| state.members.contains(&u.id))
            .map(|u| u.id)
            .collect())
    }

    /// Obtain the next deployed team member for the mission world.
    ///
    /// - `team` The team used by this operation.
    /// - `cursor` The current pointer position or cursor state.
    ///
    /// Returns the next deployed team member if available, or an error if the operation fails.
    fn next_deployed_team_member(
        &self,
        team: TeamId,
        cursor: &mut ActiveRosterCursor,
    ) -> Result<Option<UnitId>, LiveError> {
        let setup = self.teams.get(team.0).ok_or(LiveError::InvalidPosition)?;
        let state = &self.team_states[team.0];
        while let Some(id) =
            cursor.next_matching_field(self, FieldPresence::Deployed, Some(setup.owner), None)
        {
            if state.members.contains(&id) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Free candidates outrank borrowed candidates. Preserve the source
    /// zero-distance sentinel and strict less-than comparison on ties.
    /// Walk the current relation list head-first. Scenario-linked actors
    /// are excluded, not temporarily controlled actors. Reserved cargo
    /// counts toward membership but does not participate in deployed scans.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn recruit_team(&mut self, assets: &GameAssets, team: TeamId) -> Result<u16, LiveError> {
        let setup = *self.teams.get(team.0).ok_or(LiveError::InvalidPosition)?;
        let state = &self.team_states[team.0];
        if state.count() >= setup.max_members {
            return Ok(0);
        }
        let center = state.center;
        let (mut free, mut borrowed) = (None, None);
        let (mut free_distance, mut borrowed_distance) = (0, 0);
        let group = assets
            .world_rules
            .related(self.mission.house, setup.owner, self.mission.house);
        // 02E544 forwards the relation predicate directly to the
        // 02069E selector. That selector's logical order is opposite
        // to the constructor's relation registration: zero selects
        // the related group, one the opposing group. Keep the exact
        // owner predicate below; do not silently search the owner's
        // own group to make otherwise impossible recruitment succeed.
        for u in self.related_fields(&assets.world_rules, !group) {
            if u.owner != setup.owner
                // coverage-exclude-start: The opposite relation group cannot contain setup.owner.
                || u.scenario_linked
                || u.kind.id() == 6
                || assets.catalog.fields[u.kind.id()].movement_class
                    != u16::from(setup.movement_class)
            // coverage-exclude-end
            {
                continue;
            } // coverage-exclude: Control never reaches the end of the continue block.
              // coverage-exclude-start: Every actor in the opposite group is rejected above.
              // Deferred actors expose an accepted prospective drop point
              // or the off-map endpoint; neither is deployed occupancy.
            let pos = self
                .script_target_position(assets, Target::Unit(u.id))
                .unwrap_or(Position::OFF_MAP);
            let distance = center.source_word_distance(pos) as i16;
            if let Some(old) = self.team_of(u.id) {
                if free.is_none()
                    && self.team_states[old.0].count() <= self.teams[old.0].min_members
                    && (borrowed_distance == 0 || distance < borrowed_distance)
                {
                    borrowed = Some(u.id);
                    borrowed_distance = distance;
                }
            } else if free_distance == 0 || distance < free_distance {
                free = Some(u.id);
                free_distance = distance;
            }
            // coverage-exclude-end
        }
        match free.or(borrowed) {
            Some(id) => self.attach_team(team, id), // coverage-exclude: The filtered group supplies no candidates.
            None => Ok(0),
        }
    }

    /// Truncate the cell-coordinate means before converting to subcells.
    /// The source also truncates the mean of individually rounded distances.
    ///
    /// - `team` The team used by this operation.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn team_centroid(&mut self, team: TeamId) -> Result<u16, LiveError> {
        let ids = self.deployed_members(team)?;
        if ids.is_empty() {
            return Ok(0);
        }
        let count = ids.len() as u32;
        let (mut x, mut y) = (0u32, 0u32);
        for id in &ids {
            let c = self
                .unit(*id)
                .and_then(|u| u.cell())
                .ok_or(LiveError::InvalidPosition)?;
            x += u32::from(c.x);
            y += u32::from(c.y);
        }
        let cell = Cell {
            x: (x / count) as u8,
            y: (y / count) as u8,
        };
        let center = Position {
            x: i32::from(cell.x) * 256,
            y: i32::from(cell.y) * 256,
        };
        let sum = ids
            .iter()
            .map(|&id| {
                self.unit(id)
                    .unwrap()
                    .position()
                    .unwrap()
                    .rounded_cells(center)
            })
            .sum::<u32>();
        let target = self.team_states[team.0]
            .target
            .and_then(|t| self.script_target_cell(t));
        let state = &mut self.team_states[team.0];
        state.center = center;
        if state.staging != Staging::None && target.is_some_and(|t| cell_distance(cell, t) <= 10) {
            state.staging = Staging::Ready;
        }
        Ok((sum / count) as u16)
    }

    /// Two independently randomized points supply the x and y axes.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    /// - `radius` The distance from the center of the affected area.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn rally_team(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        radius: u16,
        random: &mut GameRandom,
    ) -> Result<u16, LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let result = trial.rally_team_inner(assets, team, radius, &mut rng)?;
        *self = trial;
        *random = rng;
        Ok(result)
    }

    /// Run the team callback in the caller's transaction.
    /// - `assets` The mission assets.
    /// - `team` The team executing this callback.
    /// - `radius` The rally radius.
    /// - `rng` The caller's transactional random stream.
    /// Returns the callback result or the error that interrupted it.
    fn rally_team_inner(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        radius: u16,
        rng: &mut GameRandom,
    ) -> Result<u16, LiveError> {
        let center = self
            .team_states
            .get(team.0)
            .ok_or(LiveError::InvalidPosition)?
            .center;
        let rounded = |from: Position, to: Position| {
            u32::from(from.source_word_distance(to).wrapping_add(128) >> 8)
        };
        let mut count = 0;
        let mut cursor = ActiveRosterCursor::default();
        while let Some(id) = self.next_deployed_team_member(team, &mut cursor)? {
            let u = self.unit(id).unwrap();
            let pos = u.position().unwrap();
            let distance = rounded(pos, center);
            // A saved destination remains readable after its admission retires.
            let (to_dest, center_dest) = u
                .movement_target
                .and_then(|t| self.retained_operand_position(assets, t))
                .map_or((64, 64), |dest| (rounded(pos, dest), rounded(center, dest)));
            let radius = u32::from(radius);
            if (to_dest < center_dest && distance > radius + 2)
                || (to_dest >= center_dest && distance > radius)
            {
                self.request_combat_order(assets, id, 1)?;
                let magnitude = (radius as u16).wrapping_shl(4);
                let a = assets.geometry.random_motion(center, magnitude, true, rng);
                let b = assets.geometry.random_motion(center, magnitude, true, rng);
                let cell = Position { x: a.x, y: b.y }.wrapped_cell();
                self.request_unit_destination(assets, id, Some(Target::Cell(cell)))?;
                count += 1;
            } else {
                self.request_combat_order(assets, id, 3)?;
            }
        }
        Ok(count)
    }

    /// Original coarse bearing and bounded four-attempt staging search.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `from` The from used by this operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the team staging cell if it is available.
    pub fn team_staging_cell(
        &self,
        assets: &GameAssets,
        from: Cell,
        target: Cell,
        random: &mut GameRandom,
    ) -> Option<Cell> {
        if from.index() == 0 || target.index() == 0 {
            return None;
        }
        let distance = cell_distance(from, target);
        if distance <= 10 {
            return None;
        }
        let bearing = assets
            .geometry
            .cell_direction(target, from)
            .heading()
            .units();
        let magnitude = distance.min(20) << 8;
        for _ in 0..4 {
            let mut offset = (random.next_byte() & 63).wrapping_add(31);
            if random.next_byte() & 1 != 0 {
                offset = offset.wrapping_neg();
            }
            let angle = Heading::from_byte(bearing.wrapping_add(offset));
            let p = assets
                .geometry
                .fixed_motion(Position::center(target), magnitude, angle);
            // Validate the projected cell before converting to an inline
            // destination. Off-map candidates must not wrap into a valid
            // staging point or terminate the random retry sequence early.
            if let Some(c) = p.impact_cell().filter(|&c| self.map.active(c)) {
                return Some(c);
            }
        }
        None
    }

    /// First member with a valid target wins. A negative encoded target
    /// word is intentionally unequal to its zero-extended counterpart.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the team target if available, or an error if the operation fails.
    pub fn find_team_target(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        random: &mut GameRandom,
    ) -> Result<Option<Target>, LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let result = trial.find_team_target_inner(assets, team, &mut rng)?;
        *self = trial;
        *random = rng;
        Ok(result)
    }

    /// Run the team callback in the caller's transaction.
    /// - `assets` The mission assets.
    /// - `team` The team executing this callback.
    /// - `rng` The caller's transactional random stream.
    /// Returns the callback result or the error that interrupted it.
    fn find_team_target_inner(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        rng: &mut GameRandom,
    ) -> Result<Option<Target>, LiveError> {
        let mode = if self
            .team_states
            .get(team.0)
            .ok_or(LiveError::InvalidPosition)?
            .order
            == 3
        {
            4
        } else {
            0
        };
        let mut cursor = ActiveRosterCursor::default();
        while let Some(id) = self.next_deployed_team_member(team, &mut cursor)? {
            if let Some(target) = self.choose_combat_target(assets, id, mode)? {
                let old = self.team_target_word(self.team_states[team.0].target);
                if i32::from(self.team_target_word(Some(target))) != i32::from(old as i16) {
                    let from = self
                        .unit(id)
                        .and_then(|u| u.cell())
                        .ok_or(LiveError::InvalidPosition)?;
                    // Target acquisition reads the retained script cell,
                    // not occupancy. In particular a visible payload with
                    // an accepted prospective drop is still a valid target.
                    let staging = self
                        .script_target_cell(target)
                        .and_then(|dest| self.team_staging_cell(assets, from, dest, rng))
                        .map_or(Staging::None, Staging::Cell);
                    self.team_states[team.0].target = Some(target);
                    self.team_states[team.0].staging = staging;
                }
                return Ok(Some(target));
            }
        }
        Ok(None)
    }

    /// Assign each member its own randomized attack offset and then the
    /// shared attack target. Occupied offsets fall back to the target cell.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn attack_team(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let result = trial.attack_team_inner(assets, team, &mut rng)?;
        *self = trial;
        *random = rng;
        Ok(result)
    }

    /// Run the team callback in the caller's transaction.
    /// - `assets` The mission assets.
    /// - `team` The team executing this callback.
    /// - `rng` The caller's transactional random stream.
    /// Returns the callback result or the error that interrupted it.
    fn attack_team_inner(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let Some(target) = self
            .team_states
            .get(team.0)
            .ok_or(LiveError::InvalidPosition)?
            .target
        else {
            return Ok(());
        };
        let Some(dest) = self.retained_operand_position(assets, target) else {
            return Ok(());
        };
        // Even an allocated suspended target has a script coordinate.
        // The order uses the inline destination projection independently
        // of whether the coordinate identifies a physical map cell.
        let target_cell = dest.wrapped_cell();
        let mut cursor = ActiveRosterCursor::default();
        while let Some(id) = self.next_deployed_team_member(team, &mut cursor)? {
            // The source rereads the current TEAM target for each
            // member, including a possible clear by a nested effect.
            let Some(target) = self.team_states[team.0].target else {
                // coverage-exclude-start: Order changes and target assignment in this loop can update transport links but do not release objects or clear team targets.
                self.request_combat_order(assets, id, 3)?;
                continue;
            }; // coverage-exclude-end
            let u = self.unit(id).unwrap();
            let range = assets.catalog.fields[u.kind.id()]
                .attack_range
                .wrapping_shl(8);
            let pos = u.position().unwrap();
            if u.order as u16 == 0
                && i32::from(self.team_target_word(u.attack_target))
                    == i32::from(self.team_target_word(Some(target)) as i16)
                && (u.movement_target.is_some()
                    || range as i16 <= pos.source_word_distance(dest) as i16)
            {
                continue;
            }
            if u.order as u16 != 0 {
                self.request_combat_order(assets, id, 0)?;
            }
            let angle = Heading::from_byte(
                assets
                    .geometry
                    .bearing(dest, pos)
                    .units()
                    .wrapping_add(rng.range(0, 127))
                    .wrapping_sub(64),
            );
            let offset = assets.geometry.fixed_motion(dest, range, angle);
            // Occupancy is checked at the unwrapped projected map index.
            // Only the subsequent inline destination encoding wraps.
            let cell = if offset
                .impact_cell()
                .is_some_and(|c| self.map.at(c).has_registered_object())
            {
                target_cell
            } else {
                offset.wrapped_cell()
            };
            self.request_unit_destination(assets, id, Some(Target::Cell(cell)))?;
            let live = self.team_states[team.0].target;
            self.assign_combat_target(assets, id, live)?;
        }
        Ok(())
    }

    /// All fifteen TEAM callback slots have an explicit native handler.
    /// Switching orders re-enters the VM without replaying its old callback.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    /// - `vm` The vm used by this operation.
    /// - `request` The request used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting `CallbackReply`, or a host error if the script operation cannot complete.
    fn team_callback(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        vm: &Vm,
        request: CallbackRequest,
        random: &mut GameRandom,
    ) -> Result<CallbackReply, HostError> {
        if request.module != Module::Team || vm.module() != Module::Team {
            return Err(HostError::WrongModule);
        }
        if let Some(reply) = common_callback(request, vm, random)? {
            return Ok(reply);
        }
        let setup = *self.teams.get(team.0).ok_or(LiveError::InvalidPosition)?;
        let result = match request.slot {
            1 | 11 | 14 => 0,
            2 => self.team_states[team.0].count(),
            3 => self.recruit_team(assets, team)?,
            4 => self.team_centroid(team)?,
            5 => self.rally_team_inner(assets, team, vm.argument(0)? as u16, random)?,
            6 => {
                let target = self.find_team_target_inner(assets, team, random)?;
                self.team_target_word(target)
            }
            7 => {
                self.attack_team_inner(assets, team, random)?;
                0
            }
            8 | 9 => {
                let new = if request.slot == 8 {
                    vm.argument(0)? as u16
                } else {
                    self.team_states[team.0].initial_order
                };
                if new != self.team_states[team.0].order {
                    let program = assets
                        .programs
                        .get(&Module::Team)
                        .ok_or(HostError::MissingContext)?;
                    self.scripts.teams[team.0]
                        .vm
                        .restart(program, usize::from(new))?;
                    self.team_states[team.0].order = new;
                }
                0
            }
            // The original +6 query is the configured minimum, despite the
            // historical "maximum" label in the research inventory.
            12 => setup.min_members,
            13 => self.team_target_word(self.team_states[team.0].target),
            _ => return Err(HostError::WrongModule),
        };
        Ok(CallbackReply::value(result as i16))
    }

    /// A single TEAM instruction, with the same transactional boundary as
    /// FIELD/BUILD. Invalid input leaves the complete state and RNG untouched.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `team` The team used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `resume` The resume, if supplied.
    ///
    /// Returns the EMC run result and any suspended callback, or a host error if the script operation cannot complete.
    pub fn run_team_script(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
    ) -> Result<ScriptRun, HostError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let result = trial.run_team_script_in_transaction(assets, team, &mut rng, resume)?;
        *self = trial;
        *random = rng;
        Ok(result)
    }

    /// Execute the team instruction inside a transaction owned by the caller.
    ///
    /// - `assets` The decoded mission script and gameplay tables.
    /// - `team` The team whose instruction is due.
    /// - `random` The caller's transactional random stream.
    /// - `resume` The suspended instruction to resume, when present.
    ///
    /// Returns the instruction result or an error. The caller must discard
    /// both the trial world and random stream on failure.
    pub(in crate::world) fn run_team_script_in_transaction(
        &mut self,
        assets: &GameAssets,
        team: TeamId,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
    ) -> Result<ScriptRun, HostError> {
        let program = assets
            .programs
            .get(&Module::Team)
            .ok_or(HostError::MissingContext)?;
        let mut state = self
            .scripts
            .teams
            .get(team.0)
            .ok_or(HostError::MissingContext)?
            .clone();
        let mut pass = match resume {
            Some(pass) => pass,
            None => state.begin_pass(program, PassPolicy::Team)?,
        };
        let result = loop {
            match pass.advance(&mut state, program)? {
                PassStep::Finished { executed, reason } => {
                    break ScriptRun::Finished { executed, reason }
                }
                PassStep::Callback(request) => {
                    // A nested gameplay effect can write the live TEAM
                    // contact register, just as an order switch can re-enter
                    // the current script. Never overwrite that state with a
                    // stale pre-callback context.
                    self.scripts.teams[team.0] = state.clone();
                    let reply = self.team_callback(assets, team, &state.vm, request, random)?;
                    state = self.scripts.teams[team.0].clone();
                    pass.reply_live(&mut state, reply, false, None)?;
                }
            }
        };
        self.scripts.teams[team.0] = state;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{emc::Program, mission::Order, resources::EmcScript, test_fixtures};

    #[test]
    fn team_capacity_membership_transfer_and_reset_share_the_same_roster() {
        let assets = test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 1).unwrap();
        let unit = world
            .units()
            .iter()
            .find(|unit| unit.owner == owner)
            .unwrap()
            .id;
        let rival = world
            .units()
            .iter()
            .find(|unit| unit.owner != owner)
            .unwrap()
            .id;
        let setup = TeamSpawn {
            owner,
            script_entry: 0,
            movement_class: 1,
            min_members: 1,
            max_members: 2,
        };
        let first = world.create_team(&assets, setup).unwrap().unwrap();
        let second = world.create_team(&assets, setup).unwrap().unwrap();
        assert_eq!(
            world.attach_team(first, rival),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(world.detach_team(unit), 0);
        assert_eq!(world.attach_team(first, unit), Ok(1));
        assert_eq!(world.team_of(unit), Some(first));
        assert_eq!(world.attach_team(second, unit), Ok(1));
        assert_eq!(world.team_state(first).unwrap().count(), 0);
        assert_eq!(world.team_state(second).unwrap().members(), &[unit]);
        for _ in 2..16 {
            assert!(world.create_team(&assets, setup).unwrap().is_some());
        }
        assert_eq!(world.create_team(&assets, setup), Ok(None));
        assert_eq!(world.team_ids(Some(owner)).count(), 16);
        world.reset_teams();
        assert_eq!(world.team_of(unit), None);
        assert_eq!(world.team_ids(None).count(), 0);
        assert_eq!(world.create_team(&assets, setup), Ok(Some(first)));
    }

    #[test]
    fn team_center_and_attack_orders_follow_deployed_members() {
        let assets = test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 1).unwrap();
        let team = world
            .create_team(
                &assets,
                TeamSpawn {
                    owner,
                    script_entry: 0,
                    movement_class: 1,
                    min_members: 0,
                    max_members: 2,
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(world.team_centroid(team), Ok(0));
        let cells = [Cell { x: 23, y: 26 }, Cell { x: 24, y: 26 }];
        let ids = cells.map(|cell| world.map.at(cell).unit.unwrap());
        for unit in ids {
            world.attach_team(team, unit).unwrap();
        }
        let mut random = GameRandom::new([19, 141, 58]);
        let target_cell = Cell { x: 28, y: 29 };
        let target = Target::Cell(target_cell);
        world
            .set_team_target(team, Some(target), Staging::Cell(Cell { x: 0, y: 0 }))
            .unwrap();
        assert_eq!(world.team_state(team).unwrap().staging, Staging::None);
        world
            .set_team_target(team, Some(target), Staging::Cell(cells[0]))
            .unwrap();
        world.team_centroid(team).unwrap();
        assert_eq!(
            world.team_state(team).unwrap().center,
            Position {
                x: 23 * 256,
                y: 26 * 256
            }
        );
        assert_eq!(world.team_state(team).unwrap().staging, Staging::Ready);
        assert_eq!(
            world.team_staging_cell(&assets, cells[0], target_cell, &mut random),
            None
        );
        let far = Cell { x: 40, y: 31 };
        let staging = world
            .team_staging_cell(&assets, cells[0], far, &mut random)
            .unwrap();
        assert!(world.map.active(staging));
        assert!(cell_distance(staging, far) <= 21);

        assert_eq!(world.rally_team(&assets, team, 10, &mut random), Ok(0));
        assert_eq!(world.rally_team(&assets, team, 0, &mut random), Ok(2));
        world.attack_team(&assets, team, &mut random).unwrap();
        for id in ids {
            let unit = world.unit(id).unwrap();
            assert_eq!(unit.attack_target, Some(target));
            assert_eq!(unit.order, Order::Move);
        }
        world.forget_team_target(target);
        assert_eq!(world.team_state(team).unwrap().target, None);
    }

    #[test]
    fn team_script_reads_the_configured_minimum_membership() {
        let mut assets = test_fixtures::assets();
        let owner = House::Ordos;
        let mut world = World::from_assets(&assets, owner, 1).unwrap();
        let instruction = EmcScript {
            order: vec![0],
            bytecode: vec![0x4e, 12, 0x80, 0],
        };
        let program = Program::decode(Module::Team, &instruction).unwrap();
        assets.programs.insert(Module::Team, program);
        let team = world
            .create_team(
                &assets,
                TeamSpawn {
                    owner,
                    script_entry: 0,
                    movement_class: 3,
                    min_members: 3,
                    max_members: 5,
                },
            )
            .unwrap()
            .unwrap();
        let mut random = GameRandom::new([19, 141, 58]);
        let before = random;
        assert!(matches!(
            world
                .run_team_script(&assets, team, &mut random, None)
                .unwrap(),
            ScriptRun::Finished { executed: 1, .. }
        ));
        assert_eq!(world.scripts.teams[team.0].vm.result, 3);
        assert_eq!(world.team_state(team).unwrap().count(), 0);
        assert_eq!(random, before);
    }

    mod command_tests;
}
