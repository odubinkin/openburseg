//! Execution and resumption of the ordered mission actor passes.

use super::*;

impl MissionSimulation {
    /// Poll the outcome.
    ///
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the outcome if it is available.
    pub(super) fn poll_outcome(&mut self, now: u64) -> Option<MissionOutcome> {
        if self.world.skirmish.is_some() {
            return None;
        }
        let selected = self.world.mission.house;
        let result = self.ending.poll(
            now,
            self.world.mission.conditions,
            OutcomeInput {
                stage: self.world.mission.stage,
                own_buildings: self.building_counts[0],
                other_buildings: self.building_counts[1],
                displayed_credits: (self.credit.displayed != u32::from(u16::MAX))
                    .then_some(self.credit.displayed),
                credit_goal: self.world.houses[selected.id()].credit_goal,
                elapsed_ticks: now,
                deadline: self.mission_deadline,
            },
        );
        if let Some(outcome) = result {
            self.result = outcome;
        }
        result
    }
    /// Set the automated.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `enabled` Whether enabled applies to this operation.
    ///
    /// Returns whether the automated test or action succeeded.
    pub fn set_automated(&mut self, owner: House, enabled: bool) -> bool {
        if self.frame.is_some() {
            return false;
        }
        self.world.house_automation[owner.id()] = enabled;
        true
    }
    /// Start the frame.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `ceremony` Whether ceremony applies to this operation.
    ///
    /// Returns the frame.
    pub(super) fn start_frame(
        &mut self,
        now: u64,
        viewport: Viewport,
        elapsed: u64,
        ceremony: bool,
    ) -> Frame {
        // Cues describe this pass; the map owns persistent animation state.
        self.world.impact_cues.clear();
        if !ceremony {
            self.credit_elapsed = elapsed as u16;
        }
        // Headless callers can run a mission pass without the display
        // adapter. Account for only the observations not already supplied
        // by sound_tick. The stopped ceremony does not run the ordinary
        // marker callback at all, even though its tile-animation tail runs.
        let observed = std::mem::take(&mut self.marker_observations_since_pass);
        let missing = elapsed.saturating_sub(observed);
        let callback_free = self.first_callback_pending();
        if let Some(clock) = self.runtime_clock.as_mut() {
            if ceremony {
                // The ceremony callback advances both clocks without testing
                // the ordinary gameplay gates.
                clock.observe_gameplay(elapsed, true);
            } else {
                match clock.callback {
                    GameplayCallback::Pending => clock.callback = GameplayCallback::Active,
                    GameplayCallback::Deferred => clock.callback = GameplayCallback::Pending,
                    GameplayCallback::Active => clock.observe_gameplay(
                        missing,
                        self.world.control_mode() != super::super::control::ControlMode::Inactive,
                    ),
                }
            }
        }
        if !ceremony && !callback_free {
            self.world.map.advance_marker_display(missing);
            self.world.advance_field_effect_display(missing);
        }
        let schedule_tick = self.runtime_clock.map_or(now, |clock| clock.now);
        let field_due = self.field.advance(schedule_tick);
        // A live observed prefix already aged the market before input.
        // A headless pass supplies its missing elapsed interval here.
        let market_observed = std::mem::take(&mut self.market_elapsed_since_pass);
        self.world
            .starport
            .elapse(elapsed.saturating_sub(market_observed) as u16);
        Frame {
            viewport,
            schedule_tick,
            report: FrameReport {
                tick: now,
                elapsed_ticks: elapsed,
                phase: self.phase,
                interrupted: false,
                secondary_skipped: false,
                field_due,
                building_due: None,
                house_due: None,
                team_due: false,
                units: 0,
                skipped_frigates: 0,
                moved: 0,
                buildings: 0,
                teams: 0,
                houses: 0,
                reinforcement: None,
                replenished: None,
                credit: None,
                outcome: None,
            },
            work: Work::Fields {
                cursor: ActiveRosterCursor::default(),
            },
        }
    }
    /// Begin the secondary.
    ///
    /// - `frame` The frame to render, decode, or advance.
    pub(super) fn begin_secondary(&mut self, frame: &mut Frame) {
        let now = frame.schedule_tick;
        frame.work = match frame.report.phase {
            Phase::Teams => {
                let due = self.team.begin(now, &mut self.random);
                frame.report.team_due = due;
                if due {
                    Work::Teams { cursor: 0 }
                } else {
                    Work::Tail
                }
            }
            Phase::Buildings | Phase::BuildingsAgain => {
                frame.report.building_due =
                    Some(self.building.advance(now, self.world.mission.stage));
                self.building_counts = [0; 2];
                Work::Buildings {
                    cursor: ActiveRosterCursor::default(),
                }
            }
            Phase::Houses => {
                let due = self.house.advance(now, self.upkeep_start);
                frame.report.house_due = Some(due);
                if due.stock {
                    let kind = usize::from(self.random.range(0, 26));
                    if let Some(stock) = &mut self.world.starport_stock[kind] {
                        if *stock < 10 {
                            *stock += 1;
                            frame.report.replenished = Some(kind);
                        }
                    }
                }
                Work::Houses {
                    cursor: 0,
                    missile_done: !due.palace,
                    reinforcement_done: !due.reinforcements,
                    cap_done: false,
                }
            }
        };
    }
    /// One actor is an atomic source work boundary, including any nested
    /// effects and RNG use. Never publish a callback that did not return.
    ///
    /// - `f` The actor operation applied to the trial world and RNG.
    ///
    /// Returns the computed value, or an error if the operation cannot complete.
    pub(in crate::world) fn transaction<T>(
        &mut self,
        f: impl FnOnce(&mut World, &mut GameRandom) -> Result<T, BlockReason>,
    ) -> Result<T, BlockReason> {
        let mut world = self.world.clone();
        let mut random = self.random;
        let result = f(&mut world, &mut random)?;
        self.world = world;
        self.random = random;
        Ok(result)
    }

    /// Obtain the team pass for the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
    pub(super) fn team_pass(
        &mut self,
        assets: &GameAssets,
        index: usize,
    ) -> Result<bool, BlockReason> {
        let owner = self.world.teams()[index].owner;
        if !self.world.house_automation[owner.id()] {
            return Ok(false);
        }
        self.transaction(|w, rng| {
            script_result(w.run_team_script_in_transaction(assets, TeamId(index), rng, None)?)
        })
    }

    /// Return a complete pass, wait for a new tick, or report the exact
    /// blocked work item. On retry the tick and viewport remain latched.
    /// No implicit skipping or extra elapsed-time catch-up occurs.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `now` The current tick on this operation's clock.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the advance.
    pub fn advance(&mut self, assets: &GameAssets, now: u64, viewport: Viewport) -> Progress {
        self.advance_observed(assets, now, viewport, |_| false)
    }

    /// Restart the requested.
    ///
    /// Returns whether the requested test or action succeeded.
    pub fn restart_requested(&self) -> bool {
        self.restart_requested
    }

    /// Supply newly observed input at committed actor boundaries. Already
    /// queued input must be applied before entering FIELD. Interruption is
    /// a normal returned pass, not a blocked actor or a request to replay
    /// completed work; the caller may dispatch the input after the tail.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `now` The current tick on this operation's clock.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `input_pending` The input pending used by this operation.
    ///
    /// Returns the observed.
    pub fn advance_observed(
        &mut self,
        assets: &GameAssets,
        now: u64,
        viewport: Viewport,
        mut input_pending: impl FnMut(PassBoundary) -> bool,
    ) -> Progress {
        if self.restart_requested {
            return Progress::RestartRequested;
        }
        if self.result != MissionOutcome::Running {
            return Progress::Ended(self.result);
        }
        if self.suspended_panel.is_some() {
            return Progress::Waiting;
        }
        if self.frame.is_none() && now <= self.last_tick {
            return Progress::Waiting;
        }
        let mut frame = self
            .frame
            .take()
            .unwrap_or_else(|| self.start_frame(now, viewport, now - self.last_tick, false));
        let local = self.world.skirmish.is_none();
        let result = self.run_frame(assets, &mut frame, false, &mut |at| {
            local && input_pending(at)
        });
        self.collect_sound(assets);
        match result {
            Err(at) => {
                let report = frame.report;
                self.frame = Some(frame);
                Progress::Blocked { report, at }
            }
            Ok(()) if self.restart_requested => Progress::RestartRequested,
            Ok(()) => {
                self.phase = self.phase.next(frame.report.secondary_skipped);
                self.last_tick = frame.report.tick;
                Progress::Completed(frame.report)
            }
        }
    }

    /// Run the frame.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `frame` The frame to render, decode, or advance.
    /// - `ceremony` Whether ceremony applies to this operation.
    /// - `input_pending` The input pending to update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn run_frame(
        &mut self,
        assets: &GameAssets,
        frame: &mut Frame,
        ceremony: bool,
        input_pending: &mut impl FnMut(PassBoundary) -> bool,
    ) -> Result<(), Blocked> {
        loop {
            match &mut frame.work {
                Work::Fields { cursor } => {
                    let Some(id) = cursor.field(&self.world) else {
                        frame.work = Work::FieldReturn;
                        continue;
                    };
                    // The ordinary source field iterator excludes suspended
                    // cargo/reserve actors. A waiting frigate is skipped before
                    // the actor prefix, including effects and owner latching.
                    if let Some(unit) = self.world.unit(id).filter(|u| u.position().is_some()) {
                        if unit.kind.id() == 26
                            && unit.transport.frigate_waiting
                            && self.world.starport.outstanding != 0
                        {
                            frame.report.skipped_frigates += 1;
                            cursor.advance();
                            continue;
                        }
                        let owner = unit.owner;
                        let (due, viewport) = (frame.report.field_due, frame.viewport);
                        let elapsed = frame.report.elapsed_ticks as u16;
                        let moved = self
                            .transaction(|w, rng| {
                                let r = w.field_unit_pass_elapsed(
                                    assets, id, due, viewport, rng, elapsed,
                                )?;
                                if let Some(run) = r.script {
                                    script_result(run)?;
                                }
                                Ok(matches!(r.motion, Some(MotionTick::Moved(_))))
                            })
                            .map_err(|reason| Blocked {
                                actor: Actor::Unit(id),
                                reason,
                            })?;
                        self.current_owner = owner;
                        frame.report.units += 1;
                        frame.report.moved += usize::from(moved);
                        frame.report.interrupted |=
                            input_pending(PassBoundary::Actor(Actor::Unit(id)));
                        if frame.report.interrupted {
                            // Return normally, preserving the due clocks and
                            // committed work. Do not begin a secondary phase.
                            frame.work = Work::FieldReturn;
                            continue;
                        }
                    }
                    cursor.advance();
                }
                Work::FieldReturn => {
                    // The final ordered contact drain is its own retry boundary;
                    // an interrupted actor is never replayed if it blocks.
                    self.transaction(|w, _| Ok(w.publish_map_contacts(assets)?))
                        .map_err(|reason| Blocked {
                            actor: Actor::Visibility,
                            reason,
                        })?;
                    if !frame.report.interrupted {
                        frame.report.interrupted = input_pending(PassBoundary::FieldsFinished);
                    }
                    if frame.report.interrupted {
                        frame.report.secondary_skipped = true;
                        frame.work = Work::Tail;
                    } else {
                        self.begin_secondary(frame);
                    }
                }
                Work::Buildings { cursor } => {
                    let mut next = *cursor;
                    let Some(visit) =
                        next.next_build_visit(&self.world, BuildingPresence::Placed, None, None)
                    else {
                        frame.work = Work::Tail;
                        continue;
                    };
                    let due = frame.report.building_due.expect("building phase deadline");
                    let (actor, owner, count_group, result) = match visit {
                        BuildVisit::Building(id) => {
                            let b = self.world.building(id).expect("placed roster entry");
                            let owner = b.owner;
                            // BUILD latches sight before economy can convert the
                            // structure; the reveal callback still uses its live footprint.
                            let sight_at_visit = assets.world_rules.buildings[b.kind.id()].sight;
                            let other = owner != self.world.mission.house || b.health == 0;
                            let group =
                                (!matches!(b.kind.id(), 15 | 16)).then_some(usize::from(other));
                            let result = self.transaction(|w, rng| {
                                w.tick_building_state(
                                    assets,
                                    id,
                                    frame.report.elapsed_ticks as u8,
                                    frame.viewport,
                                    rng,
                                )?;
                                let b = w.building(id).expect("live building");
                                // A Palace still recharges while its placed record
                                // awaits the demolition script later in the visit.
                                if due.palace && b.kind.id() == 2 {
                                    w.palace_tick(assets, id, frame.viewport, rng)?;
                                }
                                if due.foundation {
                                    w.foundation_decay(assets, id)?;
                                }
                                if due.economy {
                                    let b = w
                                        .building(id)
                                        .expect("foundation does not release buildings");
                                    let idle = !b.destroying
                                        && !b.construction.repairing
                                        && b.construction.upgrade.is_none();
                                    w.economy_inner(assets, id, rng)?;
                                    // The visual update can reveal a hostile FIELD and
                                    // enable this owner's economy within the same visit.
                                    if w.skirmish.is_none()
                                        && idle
                                        && w.house_automation[owner.id()]
                                    {
                                        w.ai_start_production(assets, id, rng)?;
                                    }
                                }
                                if due.scripts {
                                    return script_result(w.run_building_script_for_visit(
                                        assets,
                                        id,
                                        rng,
                                        None,
                                        Some(sight_at_visit),
                                    )?);
                                }
                                Ok(false)
                            });
                            (Actor::Building(id), owner, group, result)
                        }
                        BuildVisit::RetainedTerrain { kind, owner } => {
                            let result = if due.scripts {
                                self.transaction(|w, rng| {
                                    script_result(
                                        w.run_retained_terrain_script(assets, kind, owner, rng)?,
                                    )
                                })
                            } else {
                                Ok(false)
                            };
                            (Actor::RetainedTerrain(kind), owner, None, result)
                        }
                    };
                    let halt = result.map_err(|reason| Blocked { actor, reason })?;
                    self.current_owner = owner;
                    if let Some(group) = count_group {
                        self.building_counts[group] += 1;
                    }
                    frame.report.buildings += 1;
                    if halt {
                        frame.work = Work::Tail;
                        continue;
                    }
                    frame.report.interrupted |= input_pending(PassBoundary::Actor(actor));
                    // C5FE continues BUILD. A zero count is restored to
                    // one if the corresponding relation group still exists.
                    if frame.report.interrupted {
                        for group in 0..2 {
                            if self.building_counts[group] == 0
                                && self
                                    .world
                                    .related_buildings(&assets.world_rules, group == 0)
                                    .next()
                                    .is_some()
                            {
                                self.building_counts[group] = 1;
                            }
                        }
                    }
                    *cursor = next;
                }
                Work::Teams { cursor } => {
                    if *cursor >= self.world.teams().len() {
                        frame.work = Work::Tail;
                        continue;
                    }
                    let index = *cursor;
                    let owner = self.world.teams()[index].owner;
                    let halted = self.team_pass(assets, index).map_err(|reason| Blocked {
                        actor: Actor::Team(index),
                        reason,
                    })?;
                    self.current_owner = owner;
                    frame.report.teams += 1;
                    *cursor += 1;
                    if !halted {
                        frame.report.interrupted |=
                            input_pending(PassBoundary::Actor(Actor::Team(index)));
                    }
                    if halted || frame.report.interrupted {
                        frame.work = Work::Tail;
                    }
                }
                Work::Houses {
                    cursor,
                    missile_done,
                    reinforcement_done,
                    cap_done,
                } => {
                    let due = frame.report.house_due.expect("house phase deadline");
                    let viewport = frame.viewport;
                    if !*missile_done {
                        self.transaction(|w, rng| Ok(w.palace_house_tick(assets, viewport, rng)?))
                            .map_err(|reason| Blocked {
                                actor: Actor::Palace,
                                reason,
                            })?;
                        *missile_done = true;
                    }
                    if !*reinforcement_done {
                        let report = self
                            .transaction(|w, rng| Ok(w.reinforcement_pass(assets, viewport, rng)?))
                            .map_err(|reason| Blocked {
                                actor: Actor::Reinforcements,
                                reason,
                            })?;
                        frame.report.reinforcement = Some(report);
                        *reinforcement_done = true;
                    }
                    if !*cap_done {
                        if self.world.skirmish.is_some() {
                            for h in House::ALL {
                                if self.world.houses[h.id()].active {
                                    self.world.cap_house_credits(h);
                                }
                            }
                        } else {
                            self.world.cap_house_credits(self.current_owner);
                        }
                        *cap_done = true;
                    }
                    // Use the same compact roster as visibility cleanup and
                    // scenario finalization. The cursor advances only when
                    // the current owner's transaction has committed.
                    let owner = self.world.active_houses().nth(*cursor);
                    let Some(owner) = owner else {
                        if self.world.houses[self.world.mission.house.id()].credits < 1000 {
                            self.world.credit_floor = 1000;
                        }
                        frame.work = Work::Tail;
                        continue;
                    };
                    self.transaction(|w, rng| {
                        if due.maintenance {
                            if owner == w.mission.house
                                && w.credit_floor < w.houses[owner.id()].storage
                            {
                                w.credit_floor = 0;
                            }
                            w.ensure_harvester(assets, owner, viewport, rng)?;
                        }
                        if due.starport {
                            w.starport_house_tick(assets, owner, viewport, rng)?;
                        }
                        if due.maintenance {
                            w.recompute_owner_capacity(assets, owner);
                            w.power_degradation(assets, owner)?;
                            let h = &mut w.houses[owner.id()];
                            h.attack_warning = h.attack_warning.saturating_sub(1);
                            h.contact_warning = h.contact_warning.saturating_sub(1);
                            w.retry_harvester(assets, owner, viewport, rng)?;
                        }
                        if due.upkeep {
                            w.houses[owner.id()].pay_upkeep();
                        }
                        Ok(())
                    })
                    .map_err(|reason| Blocked {
                        actor: Actor::House(owner),
                        reason,
                    })?;
                    self.current_owner = owner;
                    frame.report.houses += 1;
                    *cursor += 1;
                    frame.report.interrupted |=
                        input_pending(PassBoundary::Actor(Actor::House(owner)));
                    if frame.report.interrupted {
                        // HOUSE still executes its selected-credit floor tail.
                        if self.world.houses[self.world.mission.house.id()].credits < 1000 {
                            self.world.credit_floor = 1000;
                        }
                        frame.work = Work::Tail;
                    }
                }
                Work::Tail => {
                    if ceremony {
                        self.world
                            .advance_visual_animations(assets, frame.report.elapsed_ticks as u16);
                        return Ok(());
                    }
                    // Radar and credit display observe the map before the
                    // sprite and terrain animation phases of this pass.
                    if self
                        .world
                        .advance_radar(&assets.radar, frame.report.elapsed_ticks as u16)
                    {
                        self.restart_requested = true;
                        return Ok(());
                    }
                    let selected = self.world.mission.house;
                    let h = self.world.houses[selected.id()];
                    let now = frame.schedule_tick;
                    let credit_now = self.runtime_clock.map_or(now, |clock| clock.credit_now);
                    frame.report.credit = self.credit.advance_with_warning(
                        credit_now,
                        h.credits.max(0) as u32,
                        frame.report.elapsed_ticks as u16,
                        &mut self.world.credit_warning,
                    );
                    if frame.report.credit.is_some() {
                        self.world.map.stage_mission_image(
                            crate::battlefield::sprites::SpriteImageUpdate::Credits(
                                self.credit.glyphs(),
                            ),
                        );
                    }
                    if let Some(sound) = frame.report.credit.and_then(|c| c.sound) {
                        self.world
                            .sound_cues
                            .push(crate::audio::dispatch::Cue::Effect(sound));
                    }
                    self.world
                        .advance_visual_animations(assets, frame.report.elapsed_ticks as u16);
                    frame.report.outcome = self.poll_outcome(now);
                    return Ok(());
                }
            }
        }
    }
}
