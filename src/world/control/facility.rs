//! Translate panel cards at the boundary. Only live production methods commit a job.
use super::*;

/// A semantic request independent of a menu slot or retained repeat choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world) enum FacilityAction {
    /// Dismiss without an order.
    Close,
    /// Set the repair latch.
    Repair(bool),
    /// Cancel the current job.
    Cancel,
    /// Research the next product.
    Upgrade,
    /// Start or replace a job.
    Produce(u8),
}

impl FacilityAction {
    /// Check disabled slots and the last aircraft allocation signal before confirmation.
    /// - `kind` Producer type.
    /// - `choice` Panel card.
    /// - `aircraft_open` Live or projected aircraft availability.
    /// Returns whether the card may be selected from the offered grid.
    pub(super) fn enabled(kind: usize, choice: i16, aircraft_open: bool) -> bool {
        !matches!(choice, -4 | -5) && !(kind == 5 && matches!(choice, 0 | 1) && !aircraft_open)
    }

    /// Return the upgrade slot immediately following the producer's products.
    /// - `kind` Structure type.
    /// Returns the exclusive upper bound on product identifiers.
    pub(in crate::world) fn limit(kind: usize) -> i16 {
        if kind == 8 {
            19
        } else {
            27
        }
    }

    /// Resolve an available ordinary or market card without changing the facility.
    /// - `kind` Structure type.
    /// - `choice` Signed card returned by the panel.
    /// - `products` Current or disclosed production mask.
    /// - `upgrade` Whether the upgrade is offered.
    /// Returns the request, or none for a disabled or absent card.
    pub(super) fn resolve(kind: usize, choice: i16, products: u32, upgrade: bool) -> Option<Self> {
        match choice {
            -1 | 28 => Some(Self::Close),
            -2 | 29 => Some(Self::Repair(true)),
            30 => Some(Self::Repair(false)),
            -3 => Some(Self::Cancel),
            n if n == Self::limit(kind) && upgrade => Some(Self::Upgrade),
            n if (0..Self::limit(kind)).contains(&n) && products & (1 << n) != 0 => {
                Some(Self::Produce(n as u8))
            }
            _ => None,
        }
    }

    /// Convert an authoritative request to its live ordinary grid card.
    /// - `kind` Producer type.
    /// Returns none when a product would alias another action.
    pub(in crate::world) fn card(self, kind: usize) -> Option<i16> {
        match self {
            Self::Produce(k) if i16::from(k) < Self::limit(kind) => Some(i16::from(k)),
            Self::Upgrade => Some(Self::limit(kind)),
            Self::Cancel => Some(-3),
            _ => None,
        }
    }
}

impl Building {
    /// Check for a finished structure before starting placement.
    /// - `owner` Acting house.
    /// Returns the structure waiting in the owner's yard.
    pub(in crate::world) fn ready_structure(&self, owner: House) -> Option<BuildingKind> {
        let job = self.construction.production?;
        match job.product {
            Product::Structure(kind)
                if self.owner == owner && self.kind.id() == 8 && job.remaining == 0 =>
            {
                Some(kind)
            }
            _ => None,
        }
    }
}

impl World {
    /// Execute an ordinary panel card against live production state.
    /// - `assets` Catalog and production rules.
    /// - `rng` Simulation random stream.
    /// - `id` Authorized producer.
    /// - `choice` Signed panel card.
    /// - `closing_cue` Play the panel acknowledgment here when owned by this caller.
    /// Returns the outcome for a closing card or None when the panel must remain open.
    pub(in crate::world) fn apply_facility_card(
        &mut self,
        assets: &GameAssets,
        rng: &mut GameRandom,
        id: BuildingId,
        choice: i16,
        closing_cue: bool,
    ) -> Result<Option<InputResult>, LiveError> {
        // Disabled commands, omitted slots and the full
        // aircraft pool never return from the original menu.
        if !self.product_accepts(assets, id, choice) {
            self.reject_input();
            return Ok(None);
        }
        // 028F38 consumes only an available menu result.
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let producer = matches!(
            panel_kind(b.kind.id()),
            Some(PanelKind::Factory | PanelKind::Yard)
        );
        let upgrade = (producer && choice == FacilityAction::limit(b.kind.id()))
            .then(|| self.panel_upgrade_product(assets, id))
            .flatten();
        let mask = if producer && (0..FacilityAction::limit(b.kind.id())).contains(&choice) {
            self.production_mask(assets, id).unwrap_or(0)
        } else {
            0
        };
        let request = FacilityAction::resolve(b.kind.id(), choice, mask, upgrade.is_some());
        let retain_yard_order = b.kind.id() == 8
            && b.construction.production.is_some()
            && b.construction.choice == choice as u16;
        let retain_yard_upgrade = b.kind.id() == 8 && b.construction.upgrade.is_some();
        if closing_cue {
            self.confirm_input();
        }
        let changed = match request {
            Some(FacilityAction::Repair(true)) if b.needs_repair(assets) => {
                self.set_building_repair(assets, id, true)?;
                true
            }
            Some(FacilityAction::Cancel)
                if b.construction.production.is_some()
                    || b.construction.upgrade.is_some()
                    || b.construction.repairing =>
            {
                if producer {
                    self.cancel_production(assets, id)?;
                }
                self.set_building_repair(assets, id, false)?;
                true
            }
            Some(FacilityAction::Upgrade) => {
                if retain_yard_upgrade {
                    return Ok(Some(InputResult::Changed));
                }
                let child = upgrade.ok_or(LiveError::InvalidPosition)?;
                self.cancel_production(assets, id)?;
                self.set_building_repair(assets, id, false)?;
                let started = self.start_upgrade_for_product(assets, id, child)?;
                if started {
                    self.sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(12));
                }
                started
            }
            Some(FacilityAction::Produce(v)) => {
                let p = product(self, id, u16::from(v)).ok_or(LiveError::InvalidPosition)?;
                self.set_building_repair(assets, id, false)?;
                if retain_yard_order {
                    return Ok(Some(InputResult::Changed));
                }
                let started = self.request_production(assets, id, p, rng)?;
                self.production_feedback(started);
                started
            }
            // coverage-exclude-start: The grid admits only the handled repair, cancel, upgrade and product choices after the separate close and disabled-card checks.
            _ => return Ok(None),
            // coverage-exclude-end
        };
        Ok(Some(if changed {
            InputResult::Changed
        } else {
            InputResult::Rejected
        }))
    }
}
