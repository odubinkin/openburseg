//! Building damage, destruction scheduling, and loss accounting.

use super::*;

impl World {
    /// Obtain the damage building for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn damage_building(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        amount: u16,
    ) -> Result<bool, LiveError> {
        self.building(id).ok_or(LiveError::InvalidPosition)?;
        let mut trial = self.clone();
        let dead = trial.damage_building_inner(assets, id, amount)?;
        *self = trial;
        Ok(dead)
    }

    /// F59E installs the destruction context before processing cargo.
    /// A deferred yard product receives the same context without an HP hit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn schedule_building_destruction(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<(), LiveError> {
        let kind = self
            .allocated_building(id)
            .ok_or(LiveError::InvalidPosition)?
            .kind;
        let program = assets
            .programs
            .get(&Module::Build)
            .ok_or(LiveError::InvalidPosition)?;
        let mut vm = self
            .scripts
            .buildings
            .get(&id)
            .map(|state| state.vm.clone())
            .unwrap_or_else(|| Vm::inactive(Module::Build));
        vm.restart(program, kind.id())
            .map_err(|_| LiveError::InvalidPosition)?;
        vm.registers[0] = 1;
        self.clear_building_indicator(id);
        self.scripts
            .buildings
            .insert(id, ScriptState { vm, delay: 0 });
        self.buildings[id.0].destroying = true;
        self.buildings[id.0].construction.repairing = false;
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(44));
        Ok(())
    }

    /// Obtain the damage building inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn damage_building_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        amount: u16,
    ) -> Result<bool, LiveError> {
        let b = self
            .allocated_building(id)
            .ok_or(LiveError::InvalidPosition)?
            .clone();
        if b.destroying || amount == 0 || self.damage_protected && b.owner == self.mission.house {
            return Ok(false);
        }
        let hp = b.health.wrapping_sub(amount);
        if hp as i16 > 0 {
            self.buildings[id.0].health = hp;
            return Ok(false);
        }
        self.score_building_loss(assets, b.owner, b.kind);
        self.buildings[id.0].health = 0;
        self.schedule_building_destruction(assets, id)?;
        // F59E releases the entire field cargo chain before the BUILD
        // destruction script. The later D1EA wave removes a waiting frigate.
        if let Some(q) = b.access.occupant {
            self.release_unit(assets, q)?;
        }
        for q in b.construction.cargo_tail {
            self.release_unit(assets, q)?;
        }
        if let Some(order) = b.construction.production {
            self.mark_deferred_structure_destroying(assets, order)?;
        }
        self.apply_building_death_balance(assets, b.owner, b.kind);
        let owner = b.owner;
        // A witness can see any part of the footprint. Send only one
        // announcement even when several tiles were explored.
        if let Some(net) = self.skirmish.as_mut() {
            let witnesses = b
                .footprint
                .iter()
                .fold(0u8, |mask, c| mask | net.sight[c.index()])
                & !(1 << owner.id());
            if witnesses != 0 {
                net.feedback
                    .push((witnesses, crate::network::Cue::Voice(21)));
            }
        }
        let b = &mut self.buildings[id.0];
        b.construction.production = None;
        b.construction.repair_remaining = 0;
        b.construction.repair_total = 0;
        b.construction.repair_saved_target = None;
        b.cargo_status = CargoStatus::Empty;
        self.announce_building_death(owner);
        self.clear_building_links(assets, id);
        self.buildings[id.0].access = Default::default();
        // Building stays in the map until its separate demolition script.
        Ok(true)
    }

    /// Score the building loss.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    pub(super) fn score_building_loss(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
    ) {
        let score = (assets.catalog.buildings[kind.id()].stats.cost / 100).max(1);
        if let Some(net) = self.skirmish.as_mut() {
            let losses = &mut net.structure_losses[owner.id()];
            *losses = losses.saturating_add(1);
        } else if assets
            .world_rules
            .related(self.mission.house, owner, self.mission.house)
        {
            self.combat_statistics.building_losses =
                self.combat_statistics.building_losses.wrapping_add(1);
            self.combat_statistics.deduct_loss(score);
        } else {
            self.combat_statistics.building_kills =
                self.combat_statistics.building_kills.wrapping_add(1);
            self.combat_statistics.score = self.combat_statistics.score.wrapping_add(score);
        }
    }

    /// Apply the building death balance.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    pub(in crate::world) fn apply_building_death_balance(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
    ) {
        let h = &mut self.houses[owner.id()];
        let balance = h.credits.max(0) as u32;
        let ratio = HealthRatio::scaled_fraction(h.storage as u16, balance as u16);
        let loss = HealthRatio::from_raw(ratio)
            .initial_health(assets.world_rules.buildings[kind.id()].storage);
        h.credits = h
            .credits
            .saturating_sub(i32::from(loss).min(h.credits.max(0)));
        if self.skirmish.is_none() && owner != self.mission.house {
            let cost = assets.catalog.buildings[kind.id()].stats.cost;
            let refund = cost + if self.mission.stage > 8 { cost / 2 } else { 0 };
            h.credits = h.credits.wrapping_add(i32::from(refund));
        }
    }

    /// Announce the building death.
    ///
    /// - `owner` The house that owns or controls the entity.
    pub(super) fn announce_building_death(&mut self, owner: House) {
        let voice = if !self.manual_owner(owner) {
            21
        } else {
            match owner {
                House::Harkonnen => 22,
                House::Atreides => 23,
                House::Ordos => 24,
                _ => -1,
            }
        };
        self.owner_voice(owner, voice);
    }

    /// The map-only selector can hit an admission after its identity has
    /// been released. Apply the hit without reinstalling its footprint or
    /// adding a BUILD visit. A remaining terrain visit can still run EMC.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    /// - `effect` The effect to update.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn impact_building(
        &mut self,
        assets: &GameAssets,
        cell: Cell,
        effect: &mut u16,
        amount: u16,
    ) -> Result<(), LiveError> {
        let tile = self.map.at(cell);
        let metadata = if let Some(id) = tile.building {
            let b = &self.buildings[id.0];
            Some((b.owner, b.kind))
        } else {
            tile.shared_admission()
                .and_then(|rank| self.structure_admission_metadata(rank))
        };
        let Some(((owner, kind), hp)) = metadata.zip(self.building_marker_health(cell)) else {
            return Ok(());
        };
        if *effect == 2
            && (assets.catalog.buildings[kind.id()].stats.max_health as i16 >> 1) > hp as i16
        {
            *effect = 15;
        }
        self.react_to_building_attack(assets, owner)?;
        self.damage_registered_building(assets, cell, amount)
    }

    /// Obtain the damage registered building for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world::combat) fn damage_registered_building(
        &mut self,
        assets: &GameAssets,
        cell: Cell,
        amount: u16,
    ) -> Result<(), LiveError> {
        if let Some(id) = self.map.building_at(cell) {
            self.damage_building_inner(assets, id, amount)?;
        } else if let Some((rank, hp)) = self
            .map
            .at(cell)
            .shared_admission()
            .zip(self.building_marker_health(cell))
        {
            match self.map_admissions[rank] {
                None | Some(MapAdmission::HitBeforeIssue { health: 1.. }) => {
                    self.damage_unissued_building(assets, rank, hp, amount)?
                }
                Some(MapAdmission::Retired { .. }) => {
                    self.damage_retired_structure(assets, rank, hp, amount)?
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Obtain the damage unissued building for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `rank` The rank used by this operation.
    /// - `health` The health value to set or compare.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn damage_unissued_building(
        &mut self,
        assets: &GameAssets,
        rank: usize,
        health: u16,
        amount: u16,
    ) -> Result<(), LiveError> {
        let (owner, kind) = self
            .structure_admission_metadata(rank)
            .expect("reset BUILD admission");
        if amount == 0 || self.damage_protected && owner == self.mission.house {
            return Ok(());
        }
        let health = (health.wrapping_sub(amount) as i16).max(0) as u16;
        self.map_admissions[rank] = Some(MapAdmission::HitBeforeIssue { health });
        if health != 0 {
            return Ok(());
        }
        self.score_building_loss(assets, owner, kind);
        self.clear_reset_building_indicator_latches();
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(44));
        // Before construction, the reset cargo field names the first
        // aircraft admission. After this teardown it is empty.
        let first = self
            .field_allocations
            .retained_field_at_index(0)
            .ok_or(LiveError::Pending(PendingEffect::Damage))?;
        if let Some(actor) = self.unit(first) {
            let cargo = actor.transport.cargo.clone();
            self.release_unit(assets, first)?;
            for id in cargo {
                self.release_unit(assets, id)?;
            }
        } else if let Some(actor) = self.issued_unit(first) {
            self.adjust_field_type_tally(actor.owner, actor.kind, -1);
        }
        self.apply_building_death_balance(assets, owner, kind);
        self.announce_building_death(owner);
        // A never-issued record still encodes the first BUILD ordinal
        // for incoming targets, but has no facility link of its own.
        let reset_target = self
            .building_operand_at_rank(0)
            .expect("first BUILD admission");
        self.clear_incoming_building_targets(reset_target);
        Ok(())
    }

    /// Obtain the damage retired structure for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `rank` The rank used by this operation.
    /// - `health` The health value to set or compare.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn damage_retired_structure(
        &mut self,
        assets: &GameAssets,
        rank: usize,
        health: u16,
        amount: u16,
    ) -> Result<(), LiveError> {
        let Some(MapAdmission::Retired {
            owner,
            kind,
            previous,
            destroying,
            ..
        }) = self.map_admissions[rank]
        else {
            return Ok(()); // coverage-exclude: The registered building dispatcher calls this helper only for a retired admission.
        };
        let terrain_dying = kind.is_terrain()
            && self
                .terrain_admission_mut(kind)
                .script
                .as_ref()
                .is_some_and(|state| state.vm.registers[0] == 1);
        if amount == 0
            || destroying
            || terrain_dying
            || self.damage_protected && owner == self.mission.house
        {
            return Ok(());
        }
        let health = (health.wrapping_sub(amount) as i16).max(0) as u16;
        self.map_admissions[rank] = Some(MapAdmission::Retired {
            owner,
            kind,
            previous,
            health,
            destroying: health == 0,
        });
        if kind.is_terrain() {
            self.terrain_admission_mut(kind).health = health;
        }
        if health != 0 {
            return Ok(());
        }
        self.score_building_loss(assets, owner, kind);
        if kind.is_terrain() {
            self.schedule_retained_terrain_destruction(assets, kind)?;
        } else {
            self.sound_cues
                .push(crate::audio::dispatch::Cue::Effect(44));
        }
        self.apply_building_death_balance(assets, owner, kind);
        self.announce_building_death(owner);
        let target = self
            .building_operand_at_rank(rank)
            .expect("retired BUILD admission");
        self.clear_building_links(assets, target);
        Ok(())
    }

    /// Schedule the retained terrain destruction.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn schedule_retained_terrain_destruction(
        &mut self,
        assets: &GameAssets,
        kind: BuildingKind,
    ) -> Result<(), LiveError> {
        let program = assets
            .programs
            .get(&Module::Build)
            .ok_or(LiveError::InvalidPosition)?;
        let state = self
            .terrain_admission_mut(kind)
            .script
            .get_or_insert_with(|| ScriptState {
                vm: Vm::inactive(Module::Build),
                delay: 0,
            });
        state
            .vm
            .restart(program, kind.id())
            .map_err(|_| LiveError::InvalidPosition)?;
        state.vm.registers[0] = 1;
        state.delay = 0;
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(44));
        Ok(())
    }
}
