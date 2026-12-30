use super::*;

/// Exercise Starport and factory production through team selection using
/// the BUILD and TEAM scripts loaded from the local asset pack.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_ai_economy_factory_to_team() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, HealthRatio, StructureMode, StructureSpawn, TeamSpawn,
    };
    let a =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let selected = House::Atreides;
    let enemy = House::Harkonnen;
    let mut m = MissionDefinition::from_assets(&a, selected, 8).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    m.conditions.ending_flags = 0;
    for (owner, k, x, y) in [
        (selected, 9, 42, 42),
        (enemy, 3, 24, 24),
        (enemy, 9, 20, 24),
        (enemy, 9, 20, 27),
        (enemy, 17, 24, 30),
        (enemy, 11, 30, 24),
    ] {
        m.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(k).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: k,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    m.setup.push(Setup::Team(TeamSpawn {
        owner: enemy,
        script_entry: 3,
        movement_class: a.catalog.fields[15].movement_class as u8,
        min_members: 1,
        max_members: 2,
    }));
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    for y in 18..39 {
        for x in 18..39 {
            let t = w.map.at_mut(Cell { x, y });
            if t.building.is_none() {
                t.ground = 127;
                t.overlay = 0;
            }
            t.revealed = true;
        }
    }
    w.houses[enemy.id()].active = true;
    w.houses[enemy.id()].credits = 1000;
    w.houses[enemy.id()].unit_limit = 8;
    let factory = w
        .buildings()
        .iter()
        .find(|b| b.owner == enemy && b.kind.id() == 3)
        .unwrap()
        .id;
    let market = w
        .buildings()
        .iter()
        .find(|b| b.owner == enemy && b.kind.id() == 11)
        .unwrap()
        .id;
    let mut sim = MissionSimulation::new(w, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    assert!(sim.set_automated(enemy, true));
    let viewport = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    let mut produced = Vec::new();
    let mut retired = None;
    let mut initial_release = None;
    for tick in 1..=12000 {
        let progress = sim.advance(&a, tick, viewport);
        assert!(
            matches!(progress, Progress::Completed(_)),
            "AI tick {tick}: {progress:?}; first={initial_release:?}, retired={retired:?}, produced={produced:?}, team={:?}, script={:?}, credits={}, factory={:?}", sim.world().team_state(TeamId(0)), sim.world().scripts.teams[0].vm.pc(), sim.world().houses[enemy.id()].credits, sim.world().building(factory).unwrap().construction.production // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        let w = sim.world();
        assert!(w
            .building(market)
            .unwrap()
            .construction
            .production
            .is_none());
        if let Some(id) = w
            .building(factory)
            .unwrap()
            .construction
            .production
            .and_then(|p| p.unit)
        {
            if !produced.contains(&id) {
                assert_eq!(w.unit(id).unwrap().kind, FieldKind::from_id(15).unwrap());
                produced.push(id);
            }
        }
        // The actual source TEAM selector cannot recruit ordinary
        // same-owner relation members. Factory output must still
        // be delivered and replacement production must continue.
        assert!(w.team_state(TeamId(0)).unwrap().members().is_empty());
        if let Some(id) = produced
            .iter()
            .copied()
            .find(|&id| w.unit(id).is_some_and(|u| u.position().is_some()))
        {
            assert!(w.houses[enemy.id()].credits < 1000);
            assert!(!w.unit(id).unwrap().scenario_linked);
            if let Some(lost) = retired {
                assert_ne!(lost, id);
                assert_eq!(w.team_of(lost), None);
                assert!(w.unit(lost).is_none());
                eprintln!("AI factory replaced released vehicle at tick {tick}, first delivery {initial_release:?}");
                return;
            }
            // Keep the original TEAM cursor and all production and
            // house deadlines. No extra credits or forced recruitment.
            initial_release = Some(tick);
            let w = sim.world_mut().unwrap();
            w.release_unit(&a, id).unwrap();
            assert_eq!(w.team_of(id), None);
            assert!(!w.team_state(TeamId(0)).unwrap().members().contains(&id));
            retired = Some(id);
        }
    }
    // coverage-exclude-start: This diagnostic runs only when the gameplay test fails.
    panic!(
        "AI production/TEAM lifecycle did not complete; produced={produced:?}, team={:?}",
        sim.world().team_state(TeamId(0))
    );
    // coverage-exclude-end
}
