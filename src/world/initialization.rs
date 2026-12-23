//! Scenario admission, initial rosters, and world construction.

use super::*;

impl World {
    /// Construct the mission world from the supplied assets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_assets(assets: &GameAssets, house: House, stage: u8) -> Result<Self> {
        Self::from_assets_seeded(assets, house, stage, &mut scripts::GameRandom::cold_start())
    }

    /// Load a named mission into the existing session's random stream.
    /// Standalone previews may use `from_assets`; live callers retain the
    /// advanced stream rather than starting simulation from the input seed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_assets_seeded(
        assets: &GameAssets,
        house: House,
        stage: u8,
        random: &mut scripts::GameRandom,
    ) -> Result<Self> {
        Self::initialize_seeded(
            MissionDefinition::from_assets(assets, house, stage)?,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
            random,
        )
    }

    /// Execute the entity-producing portion of the stock scenario grammar.
    /// Ground patches, slabs and walls are not persistent buildings.
    /// Scenario constructors use the load-time placement rules, including
    /// direct placement and replacement of an existing map registration.
    ///
    /// - `mission` The scenario definition or mission state to use.
    /// - `catalog` The catalog of field and structure types.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    /// - `programs` The programs used by this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn initialize(
        mission: MissionDefinition,
        catalog: &TypeCatalog,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
        programs: &BTreeMap<Module, Program>,
    ) -> Result<Self> {
        Self::initialize_seeded(
            mission,
            catalog,
            battlefield,
            rules,
            programs,
            &mut scripts::GameRandom::cold_start(),
        )
    }

    /// Constructor draws are part of the scenario transaction. Rejecting an
    /// invalid scenario must not alter the caller's retained random stream.
    ///
    /// - `mission` The scenario definition or mission state to use.
    /// - `catalog` The catalog of field and structure types.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    /// - `programs` The programs used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn initialize_seeded(
        mission: MissionDefinition,
        catalog: &TypeCatalog,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
        programs: &BTreeMap<Module, Program>,
        random: &mut scripts::GameRandom,
    ) -> Result<Self> {
        let map = WorldMap::from_template(&mission, battlefield, rules)?;
        Self::initialize_map(
            mission,
            catalog,
            battlefield,
            rules,
            programs,
            random,
            map,
            None,
        )
    }

    /// Construct a world from a prepared map and mission definitions.
    ///
    /// - `battlefield` map and footprint assets.
    /// - `catalog` field and structure definitions.
    /// - `initial_map` prepared map to populate.
    /// - `mission` scenario configuration and initial placements.
    /// - `programs` scripts indexed by module.
    /// - `random` initial random state, advanced after successful initialization.
    /// - `rules` rules for placement and world behavior.
    /// - `skirmish` optional multiplayer-specific rule state.
    ///
    /// Returns the initialized world or an error loading or placing its starting state.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn initialize_map(
        mission: MissionDefinition,
        catalog: &TypeCatalog,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
        programs: &BTreeMap<Module, Program>,
        random: &mut scripts::GameRandom,
        initial_map: WorldMap,
        skirmish: Option<Box<skirmish::MatchRules>>,
    ) -> Result<Self> {
        let mut rng = *random;
        let footprints = &battlefield.animations.footprints;
        let control_cells = control::ControlCells::new(mission.initial_focus());
        let mut world = Self {
            #[cfg(test)]
            _clone_count: WorldCloneCount,
            skirmish,
            mission,
            units: ActorRecords::default(),
            field_allocations: Default::default(),
            field_relation_order: Vec::new(),
            buildings: ActorRecords::default(),
            map_admissions: allocation::MapAdmissions::default(),
            build_roster: Vec::new(),
            terrain_admissions: Default::default(),
            terrain_type_counts: Default::default(),
            building_count_adjustments: Default::default(),
            building_relation_order: Vec::new(),
            teams: Vec::new(),
            team_states: Vec::new(),
            house_automation: [false; 6],
            visibility: Default::default(),
            reinforcements: Vec::new(),
            house_setup: [None; 6],
            rival_house: House::Harkonnen,
            starport_stock: [None; FIELD_COUNT],
            starport: Default::default(),
            map: initial_map,
            houses: [HouseState::default(); 6],
            scripts: ScriptContexts::default(),
            spice_income: [0; 2],
            sound_cues: Vec::new(),
            combat_statistics: combat::CombatStatistics::default(),
            impact_cues: Vec::new(),
            rebuild_orders: [[None; 5]; 6],
            credit_floor: 0,
            credit_warning: Default::default(),
            radar_active: false,
            radar: Default::default(),
            radar_enabled: true,
            hide_shroud: false,
            damage_protected: false,
            palace: palace::MissionPalace::default(),
            camera_effects: Default::default(),
            battlefield_cursor_y: None,
            battlefield_grid_pan: None,
            house_chooser_ticks: 0,
            selection_marker: None,
            selection_marker_motion: None,
            selection_marker_motion_held: false,
            control_mode: Default::default(),
            control_cells,
            command_unit: None,
            command_death_selection: None,
            indicator_selection: None,
            initial_previous_building: None,
        };
        let mut harvester_requests = [0u16; 6];
        for index in 0..world.mission.setup.len() {
            match world.mission.setup[index] {
                Setup::Unit(spawn) => {
                    let id = UnitId(world.units.len());
                    if world.field_allocations.reserve(spawn.kind, id).is_err() {
                        continue;
                    }
                    let max = catalog
                        .fields
                        .get(spawn.kind.id())
                        .ok_or_else(|| invalid("missing field type"))?
                        .stats
                        .max_health;
                    let order = if spawn.owner == House::Fremen && spawn.order == Order::AreaGuard {
                        Order::Deploy
                    } else {
                        spawn.order
                    };
                    world.units.push(Unit {
                        id,
                        owner: spawn.owner,
                        kind: spawn.kind,
                        location: UnitLocation::Deployed(Position::center(spawn.cell)),
                        health: spawn.health.initial_health(max),
                        motion: MotionState::new(spawn.heading),
                        order,
                        permanent_owner: spawn.owner,
                        control_timer: 0,
                        birth_trait: false,
                        scenario_linked: true,
                        movement_target: None,
                        attack_target: None,
                        // Scenario FIELD construction leaves the home absent.
                        // The first script query/acquisition initializes it at
                        // the actor's then-current position, not its spawn cell.
                        home: None,
                        spice: spice::HarvesterState::default(),
                        transport: transport::TransportState::default(),
                        combat: combat::CombatState::for_kind(spawn.kind.id()),
                        animation_frame: 0,
                        animation_delay: 0,
                        sprite: crate::battlefield::sprites::FieldSprite::initial(
                            battlefield,
                            spawn.kind,
                            spawn.owner,
                            spawn.heading,
                        ),
                        sprite_priority_class: battlefield
                            .sprites
                            .constructor_class(battlefield, spawn.kind),
                        sprite_rough_marker: rules.field_sprite_markers[spawn.kind.id()],
                        air_frame_alternate: false,
                    });
                }
                Setup::Structure(spawn) => {
                    // Family 9 lookup tests the current registration, not
                    // the historical footprint of any allocated building.
                    let lookup = matches!(spawn.mode, StructureMode::FindOrCreate { .. });
                    if lookup && world.map.building_at(spawn.cell).is_some() {
                        continue;
                    }
                    let def = catalog
                        .buildings
                        .get(spawn.kind.id())
                        .ok_or_else(|| invalid("missing building type"))?;
                    let shape = footprints
                        .get(usize::from(def.footprint_id))
                        .ok_or_else(|| invalid("missing footprint"))?;
                    let placement = world.placement_from_tables(
                        (catalog, battlefield, rules),
                        spawn.owner,
                        spawn.kind,
                        spawn.cell,
                        None,
                        None,
                    );
                    if spawn.kind.is_terrain() {
                        // Terrain products occupy a dedicated logical admission
                        // during the constructor; their metadata survives release.
                        let rank = world.begin_terrain_placement(
                            spawn.owner,
                            spawn.kind,
                            def.stats.max_health,
                        );
                        // E6CC's wall branch does not bypass a failed
                        // validator. Slabs retry the individual cells.
                        if spawn.kind.id() != 14 || placement.valid {
                            let exterior = world.exterior_shroud_rows();
                            world.map.terrain_structure(
                                spawn,
                                shape,
                                world.mission.house,
                                battlefield,
                                rules,
                                &exterior,
                            );
                            world.publish_scenario_building_contacts();
                        }
                        world.release_terrain_admission(rank);
                        continue;
                    }
                    let Some(rank) = world.first_free_admission() else {
                        continue;
                    };
                    let footprint = cells(spawn.cell, shape)?;
                    let id = BuildingId(world.buildings.len());
                    let maximum = def.stats.max_health;
                    let mut construction = construction::BuildingState::new(spawn.owner, maximum);
                    let initial = world.constructor_state(catalog, rules, spawn.owner, spawn.kind);
                    construction.upgrade_level = if world.skirmish.is_none()
                        && lookup
                        && spawn.owner == world.mission.house
                        && spawn.kind.id() == 8
                        && world.mission.stage >= 7
                    {
                        1
                    } else {
                        initial.upgrade_level
                    };
                    construction.upgrade_available = initial.upgrade_available;
                    construction.choice = construction::placed_constructor_choice(
                        rules,
                        spawn.kind,
                        spawn.owner,
                        initial.choice,
                    );
                    construction.foundation_damage = !lookup && placement.source_word() < 0;
                    let health = if lookup {
                        maximum
                    } else {
                        placement.foundation_health(maximum, footprint.len())
                    };
                    world.map_admissions[rank] = Some(allocation::MapAdmission::Placed(id));
                    world.build_roster.push(rank);
                    world.buildings.push(Building {
                        id,
                        admission: Some(rank),
                        owner: spawn.owner,
                        kind: spawn.kind,
                        origin: spawn.cell,
                        footprint,
                        health,
                        access: traversal::BuildingAccess::default(),
                        cargo_status: if lookup {
                            refinery::CargoStatus::Empty
                        } else {
                            refinery::CargoStatus::Unavailable
                        },
                        destroying: false,
                        construction,
                    });
                    if lookup && spawn.owner == world.mission.house && spawn.kind.id() == 8 {
                        world.initial_previous_building = Some(id);
                    }
                    let building = &world.buildings[id.0];
                    world
                        .map
                        .start_building_animation(building, shape, battlefield, rules)?;
                    if spawn.owner == world.mission.house {
                        let exterior = world.exterior_shroud_rows();
                        world.map.reveal_building(building, shape, rules, &exterior);
                        world.publish_scenario_building_contacts();
                    }
                    world
                        .map
                        .paint_building_footprint(&world.buildings[id.0], &world.field_allocations);
                    // E6CC publishes only this owner's new infrastructure bit.
                    // The finalizer later replaces these incremental masks with
                    // the relationship-group aggregate; constructor choices stay.
                    world.houses[spawn.owner.id()].technology |= 1 << spawn.kind.id();
                    if lookup && spawn.kind.id() == 12 {
                        harvester_requests[spawn.owner.id()] += 1;
                    }
                }
                Setup::Team(team) if world.teams.len() < 16 => {
                    world.teams.push(team);
                    world.team_states.push(teams::TeamState::new(team));
                }
                Setup::Reinforcement(r) => {
                    let unit = UnitId(world.units.len());
                    if world.field_allocations.reserve(r.kind, unit).is_err() {
                        continue;
                    }
                    let meta = catalog
                        .fields
                        .get(r.kind.id())
                        .ok_or_else(|| invalid("missing reinforcement type"))?;
                    let birth_trait =
                        rules.vehicle_birth_trait(meta.movement_class, r.owner, &mut rng);
                    let mut motion = MotionState::new(Heading::from_byte(0));
                    if meta.movement_class == 4 {
                        motion.speed =
                            motion::Speed::tune(rules.fields[r.kind.id()].speed_coefficient, 255);
                    }
                    world.units.push(Unit {
                        id: unit,
                        owner: r.owner,
                        kind: r.kind,
                        location: UnitLocation::Reserve,
                        health: meta.stats.max_health,
                        motion,
                        order: Order::AreaGuard,
                        permanent_owner: r.owner,
                        control_timer: 0,
                        birth_trait,
                        scenario_linked: false,
                        movement_target: None,
                        attack_target: None,
                        home: None,
                        spice: spice::HarvesterState::default(),
                        transport: transport::TransportState::default(),
                        combat: combat::CombatState::for_kind(r.kind.id()),
                        animation_frame: 0,
                        animation_delay: 0,
                        sprite: crate::battlefield::sprites::FieldSprite::initial(
                            battlefield,
                            r.kind,
                            r.owner,
                            Heading::from_byte(0),
                        ),
                        sprite_priority_class: battlefield
                            .sprites
                            .constructor_class(battlefield, r.kind),
                        sprite_rough_marker: rules.field_sprite_markers[r.kind.id()],
                        air_frame_alternate: false,
                    });

                    let pending = PendingReinforcement {
                        slot: r.slot,
                        unit,
                        location_code: r.location_code,
                        remaining_passes: r.delay_passes,
                        interval_passes: r.delay_passes,
                        repeat: r.repeat,
                    };
                    if let Some(old) = world.reinforcements.iter_mut().find(|p| p.slot == r.slot) {
                        *old = pending;
                    } else {
                        world.reinforcements.push(pending);
                    }
                }
                Setup::House(mut h) => {
                    if h.human {
                        world.credit_floor = h.initial_credits.max(0) as u32;
                    } else {
                        world.rival_house = h.house;
                    }
                    // An ordinary declaration does not clear an earlier
                    // human flag on the same owner record.
                    h.human |= world.house_setup[h.house.id()].is_some_and(|old| old.human);
                    world.house_setup[h.house.id()] = Some(h);
                }
                Setup::StarportStock { kind, quantity } => {
                    world.starport_stock[kind.id()] = quantity
                }
                _ => {}
            }
        }
        // Campaign scenario records allocate only a body. Skirmish starters
        // need the same harvesting descriptor as newly produced units.
        for unit in world.units.iter() {
            let with_secondary = world.skirmish.is_some() || unit.location == UnitLocation::Reserve;
            world
                .map
                .admit_field_sprites(battlefield, &world.units, unit, with_secondary);
        }
        world.field_allocations.finalize_scenario();
        world.field_relation_order = world
            .units
            .iter()
            .filter(|u| rules.fields[u.kind.id()].counts_towards_limit)
            .map(|u| u.id)
            .collect();
        // Terrain-only types never enter the persistent building roster.
        world.building_relation_order = world.buildings.iter().map(|b| b.id).collect();
        let field_order = world.field_active_order().to_vec();
        // The final reveal pass runs with the complete scenario roster.
        let exterior = world.exterior_shroud_rows();
        world.map.initialize(
            &world.mission,
            field_order.into_iter().map(|id| &world.units[id.0]),
            world.buildings.iter(),
            catalog,
            battlefield,
            rules,
            &exterior,
            // coverage-exclude-start: WorldMap::initialize only publishes the admitted roster and has no error path.
        )?;
        // coverage-exclude-end
        world.publish_scenario_building_contacts();
        world.houses = initialize_houses(
            world.mission.house,
            &world.house_setup,
            world.units.iter(),
            world.buildings.iter(),
            catalog,
            rules,
            harvester_requests,
        );
        world.initialize_skirmish_houses();
        world.initialize_palace_origins();
        world.scripts = ScriptContexts::initialize(
            world.units.iter(),
            world.buildings.iter(),
            &world.teams,
            programs,
        )
        .map_err(|e| AssetError::invalid(format!("world scripts: {e}")))?;
        world.initialize_visibility(catalog, rules);
        world.initialize_selection_cell(rules);
        *random = rng;
        Ok(world)
    }
}

#[cfg(test)]
mod tests;
