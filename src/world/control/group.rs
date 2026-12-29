//! A transient mouse selection. The primary unit still drives the existing HUD.
use super::*;

/// Primary action preview for a battlefield cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hover {
    /// Select an actor.
    Select,
    /// Attack a hostile target.
    Attack,
    /// Enter a compatible structure.
    Enter,
    /// Travel to the pointed cell.
    Move,
}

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
    /// - `resolve` Lookup for remapped actor identifiers.
    /// Returns the selection after resolving its actor identifiers.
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

    /// Check whether a protected friendly building would reject this unit.
    /// - `assets` Facility and unit rules.
    /// - `world` Current occupancy and reservations.
    /// - `id` Unit receiving the order.
    /// - `cell` Target tile.
    ///
    /// Returns true if the order must be suppressed.
    fn blocked(assets: &GameAssets, world: &World, id: UnitId, cell: Cell) -> bool {
        let Some(b) = world.map.at(cell).building else {
            return false;
        };
        if world
            .building(b)
            .is_none_or(|b| b.owner != world.mission.house)
        {
            return false;
        }
        !world
            .can_enter_facility(assets, id, cell, b)
            .unwrap_or(false)
    }

    /// Preview the primary unit's order without applying command side effects.
    /// - `assets` Loaded game assets.
    /// - `attack_own_base` Whether friendly structures may be targeted.
    /// - `cell` Target map cell.
    /// - `id` Local actor identifier.
    /// - `modern` Whether modern controls are enabled.
    /// - `world` Current battlefield state.
    /// Returns the action indicated at the pointer.
    pub(crate) fn hover(
        assets: &GameAssets,
        world: &World,
        id: UnitId,
        cell: Cell,
        modern: bool,
        attack_own_base: bool,
    ) -> Hover {
        if !world.map.active(cell) || !Self::eligible(world, id) {
            return Hover::Select;
        }
        let tile = world.map.at(cell);
        // A preview must not expose an unseen building under the fog.
        if !selectable(assets, world, cell) {
            return Hover::Move;
        }
        let field = tile.unit;
        if field == Some(id) || (modern && field.is_some_and(|q| Self::eligible(world, q))) {
            return Hover::Select;
        }
        let kind = world.unit(id).unwrap().kind.id();
        if let Some(b) = tile.building {
            if world
                .can_enter_facility(assets, id, cell, b)
                .unwrap_or(false)
            {
                return Hover::Enter;
            }
            if world.building(b).is_some_and(|v| {
                v.owner == world.mission.house && (!attack_own_base || v.kind.id() == 13)
            }) {
                return Hover::Select;
            }
            if !matches!(kind, 16 | 17) {
                return Hover::Attack;
            }
        }
        if !matches!(kind, 16 | 17)
            && (field.is_some_and(|q| {
                world
                    .unit(q)
                    .is_some_and(|v| v.owner != world.mission.house)
            }) || matches!(world.map.spice_class(assets, cell), 11 | 14))
        {
            return Hover::Attack;
        }
        Hover::Move
    }

    /// Leave single-unit command mode when a protected building rejects entry.
    /// - `assets` Facility and unit rules.
    /// - `world` Mission used to resolve ownership at the time of the click.
    /// - `control` Current focus, including any retained building.
    /// - `cell` Primary action target.
    pub fn prepare_single_building_click(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &mut Control,
        cell: Cell,
    ) {
        if let Some(Selection::Unit(id)) = control.selection {
            if world.map.active(cell) && Self::blocked(assets, world, id, cell) {
                self.select_building(control);
            }
        }
    }

    /// Select a friendly building only when no selected unit can enter it.
    /// - `assets` Loaded game assets.
    /// - `cell` Target map cell.
    /// - `control` Local selection and input state.
    /// - `world` Current battlefield state.
    /// Returns true when the caller should forward the click as a building input.
    pub fn prepare_own_building_click(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &mut Control,
        cell: Cell,
    ) -> bool {
        let Some(Selection::Unit(selected)) = control.selection else {
            return false;
        };
        if !world.map.active(cell)
            || !Self::blocked(assets, world, selected, cell)
            || self
                .active
                .iter()
                .any(|&id| !Self::blocked(assets, world, id, cell))
        {
            return false;
        }
        self.select_building(control);
        true
    }

    /// Clear unit focus before forwarding a building click.
    /// - `control` Selection to release.
    fn select_building(&mut self, control: &mut Control) {
        self.active.clear();
        control.selection = None;
        control.retained_building = None;
    }

    /// Select a different friendly unit, issue a contextual order, or inspect the clicked object.
    ///
    /// - `assets` Game data used for selection rules.
    /// - `world` Current world used to resolve the clicked tile and carry out orders.
    /// - `control` Selection state updated by the click.
    /// - `attack_own_base` Whether friendly attack orders are allowed.
    /// - `cell` Battlefield cell under the primary click.
    ///
    /// Returns a building input to forward, if any, or an error from the order dispatcher.
    pub fn click(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        attack_own_base: bool,
        cell: Cell,
    ) -> Result<Option<Input>, LiveError> {
        match self.primary(assets, world, control, cell) {
            Primary::Order => {
                if !self.order(assets, world, control, attack_own_base, cell)? {
                    self.select_building(control);
                    return Ok(Some(Input::A(cell)));
                }
            }
            Primary::Building => return Ok(Some(Input::A(cell))),
            Primary::Selected => {}
        }
        Ok(None)
    }

    /// Resolve selection before choosing the local or network order sink.
    /// - `assets` Loaded game assets.
    /// - `cell` Target map cell.
    /// - `control` Local selection and input state.
    /// - `world` Current battlefield state.
    /// Returns the resolved primary action.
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
    /// - `attack_own_base` Whether friendly attack orders are allowed.
    /// - `cell` Battlefield target of the primary click.
    ///
    /// Returns whether any unit received an order, or the first dispatch error.
    fn order(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        control: &mut Control,
        attack_own_base: bool,
        cell: Cell,
    ) -> Result<bool, LiveError> {
        if self.active.is_empty() {
            if let Some(Selection::Unit(id)) = control.selection {
                if Self::eligible(world, id) {
                    self.active.push(id);
                }
            }
        }
        let focus = control.selection;
        let mut issued = false;
        for &id in &self.active {
            if !attack_own_base && Self::blocked(assets, world, id, cell) {
                continue;
            }
            issued = true;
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
        Ok(issued)
    }
}

/// Result of resolving a primary pointer action.
pub(super) enum Primary {
    /// Selection changed locally.
    Selected,
    /// A structure handled the action.
    Building,
    /// Issue a contextual command.
    Order,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::Heading, world::allocation::FieldPresence};

    #[test]
    fn adaptive_pointer_publishes_entry_or_attack_for_the_same_enemy_yard() {
        use crate::{
            presentation::live::{
                cursor::{CursorImage, PointerArt},
                navigation::Navigation,
                projection::{DescriptorId, UiRole},
                Camera, MissionFrames,
            },
            test_fixtures,
        };
        let mut assets = test_fixtures::assets();
        assets.catalog.buildings[8].stats.flags |= 0x80;
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        world
            .reveal_radius(&assets, Cell { x: 45, y: 43 }, 4)
            .unwrap();
        let camera = Camera {
            x: 40 * 32,
            y: 40 * 32,
        };
        let nav = Navigation::new((160, 96));
        for (kind, expected) in [
            (2, CursorImage::Art(PointerArt::Enter)),
            (9, CursorImage::Slot(5)),
        ] {
            let actor = world
                .create_positioned_ground(
                    &assets,
                    House::Atreides,
                    FieldKind::from_id(kind).unwrap(),
                    Cell {
                        x: 35 + kind as u8,
                        y: 41,
                    },
                    Heading::from_byte(64),
                    FieldPresence::Deployed,
                    &mut GameRandom::new([67, 127, 191]),
                )
                .unwrap()
                .unwrap();
            let control = Control {
                selection: Some(Selection::Unit(actor)),
                ..Default::default()
            };
            let mut frames = MissionFrames::default();
            frames.adaptive_cursor = Some(false);
            frames.seed_battlefield(&assets, &world, camera, &control, &nav, 50, 0);
            let scene = frames.scene(0).unwrap();
            let sprites = scene.sprites();
            assert_eq!(sprites.cursor_banks().unwrap().0[0], expected);
            if kind == 2 {
                let halves = sprites
                    .pieces()
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.id == DescriptorId::Ui(UiRole::Cursor))
                    .collect::<Vec<_>>();
                assert_eq!(halves.len(), 2);
                for (index, part) in halves {
                    let y = if part.piece.tile.flip_y() { 96 } else { 80 };
                    assert_eq!(part.position, (144, y));
                    assert_eq!((part.piece.columns(), part.piece.rows()), (4, 2));
                    for offset in 0..8 {
                        let tile = scene.sprite_tile(&assets, index, offset).unwrap();
                        assert!(tile.pixels.iter().all(|byte| {
                            matches!(byte >> 4, 0 | 9 | 11) && matches!(byte & 15, 0 | 9 | 11)
                        }));
                    }
                }
            }
        }
    }

    #[test]
    fn protected_base_allows_refining_repair_and_infantry_capture() {
        let mut assets = crate::test_fixtures::assets();
        assets.catalog.buildings[8].stats.flags |= 0x80;
        let refinery = Cell { x: 37, y: 30 };
        let enemy = Cell { x: 45, y: 43 };
        for modern in [true, false] {
            for (kind, facility, cell) in [(16, 12, refinery), (9, 13, refinery), (2, 8, enemy)] {
                let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
                let building = world.map.at(cell).building.unwrap();
                world.buildings[building.0].kind = BuildingKind::from_id(facility).unwrap();
                world.buildings[building.0].health = 1;
                world.reveal_radius(&assets, cell, 4).unwrap();
                let mut rng = GameRandom::new([65, 125, 187]);
                let id = world
                    .create_positioned_ground(
                        &assets,
                        House::Atreides,
                        FieldKind::from_id(kind).unwrap(),
                        Cell { x: 36, y: 30 },
                        Heading::from_byte(64),
                        FieldPresence::Deployed,
                        &mut rng,
                    )
                    .unwrap()
                    .unwrap();
                world.unit_mut(id).unwrap().health = 1;
                let mut group = MouseGroup::default();
                let mut control = Control::default();
                control.selection = Some(Selection::Unit(id));
                assert_eq!(
                    MouseGroup::hover(&assets, &world, id, cell, modern, false),
                    Hover::Enter
                );
                if modern {
                    let tank = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
                    if kind == 16 {
                        assert_eq!(
                            group.click(&assets, &mut world, &mut control, false, cell),
                            Ok(None)
                        );
                        assert_eq!(
                            world.unit(id).unwrap().movement_target,
                            Some(Target::Building(building))
                        );
                        world.unit_mut(id).unwrap().movement_target = None;
                        group.active = vec![tank, id];
                        control.selection = Some(Selection::Unit(tank));
                        world.unit_mut(tank).unwrap().movement_target = Some(Target::Cell(enemy));
                    }
                    assert_eq!(
                        group.click(&assets, &mut world, &mut control, false, cell),
                        Ok(None)
                    );
                    if kind == 16 {
                        assert_eq!(group.members(), &[tank, id]);
                        assert_eq!(world.unit(tank).unwrap().attack_target, None);
                        assert_eq!(
                            world.unit(tank).unwrap().movement_target,
                            Some(Target::Cell(enemy))
                        );
                    }
                } else {
                    group.prepare_single_building_click(&assets, &world, &mut control, cell);
                    control
                        .apply_with_panel_entry(
                            &assets,
                            &mut world,
                            &mut rng,
                            Input::A(cell),
                            Viewport { origin: cell },
                            true,
                        )
                        .unwrap();
                }
                assert_eq!(
                    world.unit(id).unwrap().movement_target,
                    Some(Target::Building(building)),
                    "modern={modern} kind={kind}"
                );
                assert_eq!(world.unit(id).unwrap().attack_target, None);
            }
        }
    }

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
        for (x, expected) in [
            (34, Hover::Select),
            (33, Hover::Select),
            (39, Hover::Attack),
        ] {
            assert_eq!(
                MouseGroup::hover(&assets, &world, a, site(x), true, true),
                expected
            );
        }
        for x in [37, 38] {
            world.map.at_mut(site(x)).ground = 5;
            assert_eq!(
                MouseGroup::hover(&assets, &world, a, site(x), true, true),
                Hover::Move
            );
            assert_eq!(
                group.click(&assets, &mut world, &mut control, true, site(x)),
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
            group.click(&assets, &mut world, &mut control, true, site(39)),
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
            .click(&assets, &mut world, &mut control, true, site(39))
            .unwrap();
        assert_eq!(control.selection, Some(Selection::Unit(enemy)));
        assert!(group.members().is_empty());
        group
            .click(&assets, &mut world, &mut control, true, site(36))
            .unwrap();
        assert_eq!(group.members(), &[b]);
        group
            .click(&assets, &mut world, &mut control, true, site(33))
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
