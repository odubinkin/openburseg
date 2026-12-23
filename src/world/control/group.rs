//! A transient mouse selection. The primary unit still drives the existing HUD.
use super::*;

/// Player-controlled units selected together for context orders.
#[derive(Default)]
pub struct MouseGroup {
    /// Currently selected units that can receive group orders.
    active: Vec<UnitId>,
    /// Last nonempty friendly field selection.
    previous: Vec<UnitId>,
}

impl MouseGroup {
    /// Preserve selection and recall when a replica compacts its visible roster.
    pub(super) fn remap(&self, resolve: impl Fn(UnitId) -> Option<UnitId>) -> Self {
        Self {
            active: self.active.iter().copied().filter_map(&resolve).collect(),
            previous: self.previous.iter().copied().filter_map(resolve).collect(),
        }
    }

    /// Current group in stable selection order.
    ///
    /// Returns the selected unit identifiers in stable selection order.
    pub fn members(&self) -> &[UnitId] {
        &self.active
    }

    /// Remember the field selection before another input or actor pass can clear it.
    /// - `control` Current primary focus used to distinguish a group from a single unit.
    /// - `world` Current ownership and field status.
    pub fn remember(&mut self, world: &World, control: &Control) {
        let Some(Selection::Unit(id)) = control.selection else {
            return;
        };
        if !Self::eligible(world, id) {
            return;
        }
        let selected = if self.active.first() == Some(&id) {
            self.active.as_slice()
        } else {
            std::slice::from_ref(&id)
        };
        if self.previous != selected {
            self.previous.clear();
            self.previous.extend(
                selected
                    .iter()
                    .copied()
                    .filter(|&id| Self::eligible(world, id)),
            );
        }
    }

    /// Restore the last field selection and its group orders for surviving units.
    /// - `assets` Game data used when leaving command targeting.
    /// - `world` Current mission containing the surviving members.
    /// - `control` Active selection and HUD focus.
    /// Returns success or an error when leaving the current control mode.
    pub fn recall(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
    ) -> Result<(), LiveError> {
        if self.previous.is_empty() {
            return Ok(());
        }
        self.active.clear();
        self.active.extend(
            self.previous
                .iter()
                .copied()
                .filter(|&id| Self::eligible(world, id)),
        );
        let focus = self.active.first().copied();
        let selection = focus.map(Selection::Unit);
        if selection != control.selection && world.control_mode() == ControlMode::CommandTarget {
            control.change_mode(assets, world, ControlMode::Normal)?;
        }
        control.selection = selection;
        control.retained_building = None;
        control.reselected_destroying_building = None;
        control.sync_indicator_selection(world);
        Ok(())
    }

    /// Check whether a unit can receive orders through the mouse group.
    ///
    /// - `world` Current mission world used to validate the unit.
    /// - `id` Unit identifier to check.
    ///
    /// Returns whether the unit is live, friendly and eligible for field orders.
    fn eligible(world: &World, id: UnitId) -> bool {
        Control::unit_selection_is_live(world, id)
            && world
                .unit(id)
                .is_some_and(|u| u.owner == world.mission.house && u.kind.id() != 6 && u.health > 0)
    }

    /// Drop lost units and transfer focus if the first one was destroyed.
    ///
    /// - `world` Current world used to remove units no longer eligible.
    /// - `control` Selection state whose primary focus may change.
    pub fn reconcile(&mut self, world: &World, control: &mut Control) {
        if self.active.is_empty() {
            return;
        }
        let primary = self.active[0];
        if control.selection != Some(Selection::Unit(primary))
            && (control.selection.is_some() || Self::eligible(world, primary))
        {
            self.active.clear();
            return;
        }
        self.active.retain(|&id| Self::eligible(world, id));
        control.selection = self.active.first().copied().map(Selection::Unit);
    }

    /// Step through friendly actors in allocation order without issuing an order.
    /// - `world` Mission containing the selectable actors.
    /// - `control` Focus whose type determines the cycle.
    /// - `forward` Advance for RB or go back for LB.
    /// Returns the new single focus, or none if there is no eligible actor.
    pub fn cycle(
        &mut self,
        world: &mut World,
        control: &mut Control,
        forward: bool,
    ) -> Option<Selection> {
        let choices: Vec<_> = match control.selection {
            Some(Selection::Unit(_)) => world
                .units()
                .iter()
                .filter(|u| Self::eligible(world, u.id))
                .map(|u| Selection::Unit(u.id))
                .collect(),
            _ => world
                .buildings()
                .iter()
                .filter(|b| {
                    b.owner == world.mission.house && b.placed() && b.health > 0 && !b.destroying
                })
                .map(|b| Selection::Building(b.id))
                .collect(),
        };
        let n = choices.len();
        if n == 0 {
            return None;
        }
        let current = choices.iter().position(|&s| Some(s) == control.selection);
        let next = match (current, forward) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => 0,
            (None, false) => n - 1,
        };
        let selected = choices[next];
        self.active.clear();
        control.reselected_destroying_building = None;
        control.retained_building = match selected {
            Selection::Building(id) => {
                control.previous_building = Some(id);
                Some(id)
            }
            Selection::Unit(id) => {
                self.active.push(id);
                None
            }
        };
        control.selection = Some(selected);
        control.sync_indicator_selection(world);
        Some(selected)
    }

    /// Select deployed units by center, in battlefield pixels, in either drag direction.
    ///
    /// - `world` Current world providing eligible units and their positions.
    /// - `control` Selection state updated to the first unit in the rectangle.
    /// - `a` First corner in battlefield pixels.
    /// - `b` Opposite corner in battlefield pixels.
    pub fn rectangle(
        &mut self,
        world: &World,
        control: &mut Control,
        a: (i32, i32),
        b: (i32, i32),
    ) {
        self.active.clear();
        self.active
            .extend(world.field_active_order().iter().copied().filter(|&id| {
                Self::eligible(world, id)
                    && world.unit(id).and_then(|u| u.position()).is_some_and(|p| {
                        (a.0.min(b.0)..=a.0.max(b.0)).contains(&(p.x / 8))
                            && (a.1.min(b.1)..=a.1.max(b.1)).contains(&(p.y / 8))
                    })
            }));
        control.retained_building = None;
        control.selection = self.active.first().copied().map(Selection::Unit);
    }

    /// Leave unit command mode so normal building selection handles the click.
    /// - `world` Mission used to resolve ownership at the time of the click.
    /// - `control` Current focus, including any retained building.
    /// - `cell` Primary action target.
    /// Returns true when the caller should forward the click as a building input.
    pub fn prepare_own_building_click(
        &mut self,
        world: &World,
        control: &mut Control,
        cell: Cell,
    ) -> bool {
        if !matches!(control.selection, Some(Selection::Unit(_)))
            || !world.map.active(cell)
            || !world
                .map
                .at(cell)
                .building
                .and_then(|id| world.building(id))
                .is_some_and(|b| b.owner == world.mission.house)
        {
            return false;
        }
        self.active.clear();
        control.selection = None;
        control.retained_building = None;
        true
    }

    /// Select a different friendly unit, issue a contextual order, or inspect the clicked object.
    ///
    /// - `assets` Game data used for selection rules.
    /// - `world` Current world used to resolve the clicked tile and carry out orders.
    /// - `control` Selection state updated by the click.
    /// - `cell` Battlefield cell under the primary click.
    ///
    /// Returns a building input to forward, if any, or an error from the order dispatcher.
    pub fn click(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        cell: Cell,
    ) -> Result<Option<Input>, LiveError> {
        match self.primary(assets, world, control, cell) {
            Primary::Order => self.order(assets, world, control, cell)?,
            Primary::Building => return Ok(Some(Input::A(cell))),
            Primary::Selected => {}
        }
        Ok(None)
    }

    /// Resolve selection before choosing the local or network order sink.
    pub(super) fn primary(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        cell: Cell,
    ) -> Primary {
        if !world.map.active(cell) {
            return Primary::Selected;
        }
        self.reconcile(world, control);
        let tile = world.map.at(cell);
        let unit = tile.unit.filter(|&id| {
            selectable(assets, world, cell) && Control::unit_selection_is_live(world, id)
        });
        if let Some(Selection::Unit(selected)) = control.selection {
            let switching = unit.is_some_and(|id| id != selected && Self::eligible(world, id));
            if Self::eligible(world, selected) && !switching {
                return Primary::Order;
            }
        }

        self.active.clear();
        if unit.is_none() && tile.building.is_some() {
            if matches!(control.selection, Some(Selection::Unit(_))) {
                control.selection = None;
            }
            return Primary::Building;
        }
        control.retained_building = None;
        control.selection = unit.map(Selection::Unit);
        self.active
            .extend(unit.filter(|&id| Self::eligible(world, id)));
        control.sync_indicator_selection(world);
        Primary::Selected
    }

    /// Cancel an armed field action or clear the current selection and mouse group.
    ///
    /// - `world` Current world providing the selected actor and indicator state.
    /// - `control` Selection state to clear when there is no armed action.
    ///
    /// Returns the ordinary cancel input for an armed field action, if any.
    pub fn cancel(&mut self, world: &mut World, control: &mut Control) -> Option<Input> {
        if let Some(Selection::Unit(id)) = control.selection {
            if world
                .unit(id)
                .is_some_and(|unit| unit.combat.effect.armed())
            {
                return Some(Input::B);
            }
        }
        self.active.clear();
        control.selection = None;
        control.retained_building = None;
        control.reselected_destroying_building = None;
        control.sync_indicator_selection(world);
        None
    }

    /// Dispatch each unit's contextual action and keep the group available for retargeting.
    ///
    /// - `assets` Game data used to resolve each unit's contextual action.
    /// - `world` World that receives the queued actions.
    /// - `control` Selection state used to dispatch actions for each selected unit.
    /// - `cell` Battlefield target of the primary click.
    ///
    /// Returns success or the first error reported by the unit action dispatcher.
    fn order(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        cell: Cell,
    ) -> Result<(), LiveError> {
        if self.active.is_empty() {
            if let Some(Selection::Unit(id)) = control.selection {
                if Self::eligible(world, id) {
                    self.active.push(id);
                }
            }
        }
        let focus = control.selection;
        for &id in &self.active {
            world.control_cells.clicked = cell;
            world.control_cells.selected = cell;
            control.selection = Some(Selection::Unit(id));
            let result = control
                .command(assets, world, id, cell)
                .and_then(|()| control.change_mode(assets, world, ControlMode::AfterCommand));
            control.selection = focus;
            result?;
        }
        control.sync_indicator_selection(world);
        Ok(())
    }
}

pub(super) enum Primary {
    Selected,
    Building,
    Order,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::Heading, world::allocation::FieldPresence};

    #[test]
    fn modern_primary_click_retargets_the_group_and_switches_to_other_friendly_units() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let mut random = GameRandom::new([77, 113, 161]);
        let site = |x| Cell { x, y: 35 };
        let mut spawn = |owner, x| {
            world
                .create_positioned_ground(
                    &assets,
                    owner,
                    FieldKind::from_id(9).unwrap(),
                    site(x),
                    Heading::from_byte(72),
                    FieldPresence::Deployed,
                    &mut random,
                )
                .unwrap()
                .unwrap()
        };
        let a = spawn(House::Atreides, 34);
        let b = spawn(House::Atreides, 36);
        let enemy = spawn(House::Harkonnen, 39);
        let other = spawn(House::Atreides, 33);
        world.reveal_radius(&assets, site(39), 6).unwrap();
        let mut control = Control::default();
        let mut group = MouseGroup::default();
        group.rectangle(&world, &mut control, (40 * 32, 36 * 32), (34 * 32, 35 * 32));
        assert_eq!(group.members(), &[a, b]);
        group.remember(&world, &control);
        control.selection = Some(Selection::Unit(enemy));
        group.remember(&world, &control);
        group.recall(&assets, &mut world, &mut control).unwrap();
        assert_eq!(group.members(), &[a, b]);
        assert_eq!(control.selection, Some(Selection::Unit(a)));
        let focus = control.selection;
        for x in [37, 38] {
            world.map.at_mut(site(x)).ground = 5;
            assert_eq!(
                group.click(&assets, &mut world, &mut control, site(x)),
                Ok(None)
            );
            assert_eq!(control.selection, focus);
            for id in [a, b] {
                assert_eq!(
                    world.unit(id).unwrap().movement_target,
                    Some(Target::Cell(site(x)))
                );
            }
        }
        assert_eq!(
            group.click(&assets, &mut world, &mut control, site(39)),
            Ok(None)
        );
        for id in [a, b] {
            assert_eq!(
                world.unit(id).unwrap().attack_target,
                Some(Target::Unit(enemy))
            );
        }
        assert_eq!(control.selection, focus);
        world.unit_mut(a).unwrap().health = 0;
        group.reconcile(&world, &mut control);
        assert_eq!(group.members(), &[b]);
        assert_eq!(control.selection, Some(Selection::Unit(b)));
        assert_eq!(group.cancel(&mut world, &mut control), None);
        assert_eq!(control.selection, None);
        assert!(group.members().is_empty());
        group.recall(&assets, &mut world, &mut control).unwrap();
        assert_eq!(control.selection, Some(Selection::Unit(b)));
        assert_eq!(group.members(), &[b]);
        group.cancel(&mut world, &mut control);
        let health = world.unit(b).unwrap().health;
        world.unit_mut(b).unwrap().health = 0;
        group.recall(&assets, &mut world, &mut control).unwrap();
        assert_eq!(control.selection, None);
        assert!(group.members().is_empty());
        world.unit_mut(b).unwrap().health = health;
        group
            .click(&assets, &mut world, &mut control, site(39))
            .unwrap();
        assert_eq!(control.selection, Some(Selection::Unit(enemy)));
        assert!(group.members().is_empty());
        group
            .click(&assets, &mut world, &mut control, site(36))
            .unwrap();
        assert_eq!(group.members(), &[b]);
        group
            .click(&assets, &mut world, &mut control, site(33))
            .unwrap();
        assert_eq!(group.members(), &[other]);
        assert_eq!(control.selection, Some(Selection::Unit(other)));
        assert_eq!(
            world.unit(b).unwrap().attack_target,
            Some(Target::Unit(enemy))
        );
        group.remember(&world, &control);
        group.cancel(&mut world, &mut control);
        group.recall(&assets, &mut world, &mut control).unwrap();
        assert_eq!(control.selection, Some(Selection::Unit(other)));
        assert_eq!(group.members(), &[other]);
        world.unit_mut(other).unwrap().owner = House::Harkonnen;
        group.recall(&assets, &mut world, &mut control).unwrap();
        assert_eq!(control.selection, None);
        assert!(group.members().is_empty());
    }
}
