//! Update building animation state at D656, D77A and DB1A.
//! The tile map tracks frames from local assets using the simulation clock
//! and the existing random number stream.
use super::super::{
    live::LiveError,
    map::packed_neighbor,
    scripts::{GameRandom, Viewport},
    BuildingId, World,
};
use crate::{
    assets::GameAssets,
    mission::{Cell, House},
};

impl World {
    /// Resolve visible ownership stamps against the current building roster.
    /// - `assets` Building footprints and fog thresholds.
    ///
    /// Returns the current owner of each admitted marker at its map cell.
    pub(crate) fn visible_owner_markers<'a>(
        &'a self,
        assets: &'a GameAssets,
    ) -> impl Iterator<Item = (Cell, House)> + 'a {
        self.active_buildings().filter_map(|building| {
            let shape = usize::from(assets.catalog.buildings[building.kind.id()].footprint_id);
            let cell = packed_neighbor(building.origin, if shape >= 6 { 128 } else { 64 })?;
            self.map.owner_marker_stamp(cell)?;
            let check = packed_neighbor(
                building.origin,
                assets.world_rules.building_marker_offsets[shape],
            )?;
            let visible = building.owner == self.mission.house
                || self.hide_shroud
                || self.map.at(check).overlay < assets.world_rules.fog[15];
            visible.then_some((cell, building.owner))
        })
    }

    /// Apply the BUILD state changes that precede economy and script work.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn tick_building_state(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        elapsed: u8,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        self.tick_building_visual(assets, id, elapsed, viewport, random)?;
        self.reconcile_building_technology(assets, id)?;
        self.tick_building_indicator(assets, id);
        Ok(())
    }

    /// Tick the building visual.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn tick_building_visual(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        elapsed: u8,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let kind = b.kind.id();
        // Lethal damage schedules demolition without removing the placed
        // record. BUILD still updates its visuals before running that script.
        if matches!(kind, 0 | 1 | 14) {
            return Ok(()); // coverage-exclude: Terrain constructors reserve terrain admissions without placing an animated building.
        }
        if matches!(kind, 15 | 16) {
            // D6A4 idle rotation shares the same timer as BUILD turret turn.
            if b.construction.turret_engaged {
                return Ok(());
            }
            let left = b.construction.turret_idle.wrapping_sub(elapsed);
            self.buildings[id.0].construction.turret_idle = left;
            if left as i8 <= 0 {
                let base = assets.world_rules.turret_bases[usize::from(kind == 16)];
                let current = self.map.at(b.origin).ground;
                let sector = current
                    .wrapping_sub(base)
                    .wrapping_add(u16::from(random.range(0, 2)))
                    .wrapping_sub(1)
                    & 7;
                self.map.at_mut(b.origin).ground = base + sector;
                let s = &mut self.buildings[id.0].construction;
                // Idle rotation only paints the tile. The stored sector
                // used by BUILD[10] changes on explicit aiming, not here.
                s.turret_idle = random.range(100, 125);
            }
            return Ok(());
        }
        let local = self.local_viewport(viewport);
        let mut visual = b.construction.visual;
        if matches!(kind, 11 | 12) {
            if !visual.initialized {
                visual.facility_timer = random.range(72, 84);
            }
            if b.cargo_status == super::super::refinery::CargoStatus::Reserved
                || visual.facility_frame != 0
            {
                visual.facility_timer = visual.facility_timer.wrapping_sub(elapsed);
                if visual.facility_timer as i8 <= 0 {
                    visual.facility_timer = 20;
                    visual.facility_frame = (visual.facility_frame + 1) & 3;
                    let offsets: &[(i16, usize)] = if kind == 12 {
                        &[(2, 0), (66, 1)]
                    } else {
                        &[(65, 2), (66, 3), (130, 5), (129, 4)]
                    };
                    for &(offset, row) in offsets {
                        let c =
                            packed_neighbor(b.origin, offset).ok_or(LiveError::InvalidPosition)?;
                        if self.map.at(c).building == Some(id) {
                            self.map.at_mut(c).ground = assets.world_rules.facility_animation_tiles
                                [row][usize::from(visual.facility_frame)];
                            let overlay = self.map.at(c).overlay;
                            if local.is_some_and(|view| view.contains(c))
                                && overlay > 0
                                && overlay < assets.world_rules.fog[15]
                            {
                                self.reveal_radius(assets, c, 1)?;
                            }
                        }
                    }
                }
            }
        }
        if !visual.initialized {
            visual.initialized = true;
            visual.marker_timer = random.range(67, 81);
        }
        visual.marker_timer = visual.marker_timer.wrapping_sub(elapsed);
        if visual.marker_timer as i8 <= 0 {
            visual.marker_timer = 7;
            let shape = usize::from(assets.catalog.buildings[kind].footprint_id);
            let check =
                packed_neighbor(b.origin, assets.world_rules.building_marker_offsets[shape])
                    .ok_or(LiveError::InvalidPosition)?;
            let overlay = self.map.at(check).overlay;
            let mark = b.owner == self.mission.house || overlay < assets.world_rules.fog[15];
            if local.is_some()
                && b.owner != self.mission.house
                && overlay > 0
                && overlay < assets.world_rules.fog[15]
            {
                self.reveal_radius(assets, check, 1)?;
            }
            if mark && !visual.marker_painted {
                let offset = if shape >= 6 { 128 } else { 64 };
                if let Some(c) = packed_neighbor(b.origin, offset) {
                    // The source writes the owner overlay at this exact
                    // cell. Its metatile contains the original two-by-two flag.
                    self.map.paint_owner_marker(c, b.owner);
                    visual.marker_painted = true;
                }
            }
        }
        self.buildings[id.0].construction.visual = visual;
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn a_published_owner_marker_uses_the_current_building_owner() {
    let assets = crate::test_fixtures::mission_return_assets();
    let old_owner = House::Atreides;
    let mut world = World::from_assets(&assets, old_owner, 5).unwrap();
    let origin = Cell { x: 27, y: 24 };
    let marker = Cell { x: 27, y: 25 };
    let building = world.map.building_at(origin).unwrap();
    let viewport = Viewport {
        origin: Cell { x: 22, y: 23 },
    };
    assert!(!world
        .visible_owner_markers(&assets)
        .any(|(cell, _)| cell == marker));
    world
        .tick_building_visual(
            &assets,
            building,
            95,
            viewport,
            &mut GameRandom::new([11, 93, 15]),
        )
        .unwrap();
    assert!(world
        .visible_owner_markers(&assets)
        .any(|entry| entry == (marker, old_owner)));
    let new_owner = House::Ordos;
    world.buildings[building.0].owner = new_owner;
    world.hide_shroud = true;
    assert!(world
        .visible_owner_markers(&assets)
        .any(|entry| entry == (marker, new_owner)));
    assert!(!world
        .visible_owner_markers(&assets)
        .any(|entry| entry == (marker, old_owner)));
}
