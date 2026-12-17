//! A transient mouse selection. The primary unit still drives the existing HUD.
use super::*;

/// Player-controlled units selected together for context orders.
#[derive(Default)]
pub struct MouseGroup(Vec<UnitId>);

impl MouseGroup {
    /// Current group in stable selection order.
    ///
    /// Returns the selected unit identifiers in stable selection order.
    pub fn members(&self) -> &[UnitId] {
        &self.0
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
        if self.0.is_empty() {
            return;
        }
        let primary = self.0[0];
        if control.selection != Some(Selection::Unit(primary))
            && (control.selection.is_some() || Self::eligible(world, primary))
        {
            self.0.clear();
            return;
        }
        self.0.retain(|&id| Self::eligible(world, id));
        control.selection = self.0.first().copied().map(Selection::Unit);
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
        self.0.clear();
        self.0
            .extend(world.field_active_order().iter().copied().filter(|&id| {
                Self::eligible(world, id)
                    && world.unit(id).and_then(|u| u.position()).is_some_and(|p| {
                        (a.0.min(b.0)..=a.0.max(b.0)).contains(&(p.x / 8))
                            && (a.1.min(b.1)..=a.1.max(b.1)).contains(&(p.y / 8))
                    })
            }));
        control.retained_building = None;
        control.selection = self.0.first().copied().map(Selection::Unit);
    }

    /// Select a unit or forward a building click to the ordinary dispatcher.
    ///
    /// - `assets` Game data used for selection rules.
    /// - `world` Current world used to resolve the clicked tile.
    /// - `control` Selection state updated by the click.
    /// - `cell` Battlefield cell under the primary click.
    ///
    /// Returns the input to forward, if any.
    pub fn click(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &mut Control,
        cell: Cell,
    ) -> Option<Input> {
        self.0.clear();
        let tile = world.map.at(cell);
        let unit = tile.unit.filter(|&id| {
            selectable(assets, world, cell) && Control::unit_selection_is_live(world, id)
        });
        if unit.is_none() && tile.building.is_some() {
            if matches!(control.selection, Some(Selection::Unit(_))) {
                control.selection = None;
            }
            return Some(Input::A(cell));
        }
        control.retained_building = None;
        control.selection = unit.map(Selection::Unit);
        self.0.extend(unit.filter(|&id| Self::eligible(world, id)));
        None
    }

    /// Dispatch each unit's contextual action and keep the group available for retargeting.
    ///
    /// - `assets` Game data used to resolve each unit's contextual action.
    /// - `world` World that receives the queued actions.
    /// - `control` Selection state used to dispatch actions for each selected unit.
    /// - `cell` Battlefield target of the secondary click.
    ///
    /// Returns success or the first error reported by the unit action dispatcher.
    pub fn order(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        cell: Cell,
    ) -> Result<(), LiveError> {
        if !world.map.active(cell) {
            return Ok(());
        }
        self.reconcile(world, control);
        if self.0.is_empty() {
            if let Some(Selection::Unit(id)) = control.selection {
                if Self::eligible(world, id) {
                    self.0.push(id);
                }
            }
        }
        let focus = control.selection;
        for &id in &self.0 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::Heading, world::allocation::FieldPresence};

    #[test]
    fn modern_selection_retargets_the_group_and_switches_focus_without_orders() {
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
        world.reveal_radius(&assets, site(39), 6).unwrap();
        let mut control = Control::default();
        let mut group = MouseGroup::default();
        group.rectangle(&world, &mut control, (40 * 32, 36 * 32), (34 * 32, 35 * 32));
        assert_eq!(group.members(), &[a, b]);
        let focus = control.selection;
        for x in [37, 38] {
            world.map.at_mut(site(x)).ground = 5;
            group
                .order(&assets, &mut world, &mut control, site(x))
                .unwrap();
            assert_eq!(control.selection, focus);
            for id in [a, b] {
                assert_eq!(
                    world.unit(id).unwrap().movement_target,
                    Some(Target::Cell(site(x)))
                );
            }
        }
        group
            .order(&assets, &mut world, &mut control, site(39))
            .unwrap();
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
        group.click(&assets, &world, &mut control, site(39));
        assert_eq!(control.selection, Some(Selection::Unit(enemy)));
        assert!(group.members().is_empty());
        group.click(&assets, &world, &mut control, site(36));
        assert_eq!(group.members(), &[b]);
        group.click(&assets, &world, &mut control, site(38));
        assert!(group.members().is_empty());
        assert_eq!(control.selection, None);
        assert_eq!(
            world.unit(b).unwrap().attack_target,
            Some(Target::Unit(enemy))
        );
    }
}
