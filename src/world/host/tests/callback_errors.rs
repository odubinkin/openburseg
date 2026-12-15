use super::*;

#[test]
fn retired_terrain_keeps_an_unsupported_build_callback_pending() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let wall = BuildingKind::from_id(14).unwrap();
    let program = Program::decode(
        Module::Build,
        &EmcScript {
            order: vec![0; wall.id() + 1],
            bytecode: [0x4e08u16, 0x4801]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        },
    )
    .unwrap();
    assets.programs.insert(Module::Build, program);
    let seed = GameRandom::new([112, 81, 45]);
    let mut random = seed;
    assert_eq!(
        world.run_retained_terrain_script(&assets, wall, house, &mut random),
        Ok(ScriptRun::Finished {
            executed: 0,
            reason: PassEnd::Restarted
        })
    );
    let run = world
        .run_retained_terrain_script(&assets, wall, house, &mut random)
        .unwrap();
    assert!(matches!(
        run,
        ScriptRun::Pending {
            request: CallbackRequest { slot: 8, .. },
            effect: None,
            ..
        }
    ));
    assert_eq!(
        world
            .terrain_admission_mut(wall)
            .script
            .as_ref()
            .unwrap()
            .vm
            .pending_callback(),
        Some(CallbackRequest {
            module: Module::Build,
            slot: 8
        })
    );
    assert_eq!(random, seed);
}

#[test]
fn turret_script_propagates_a_failed_projectile_allocation() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let turret = world.map.building_at(Cell { x: 34, y: 27 }).unwrap();
    let target = Target::Cell(Cell { x: 33, y: 28 });
    world.buildings[turret.0].construction.turret_target = Some(target);
    let program = Program::decode(
        Module::Build,
        &EmcScript {
            order: vec![0],
            bytecode: [0x4407u16, 0x4e0b, 0x4801]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        },
    )
    .unwrap();
    world.scripts.buildings.get_mut(&turret).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Build, program);
    assets.programs.remove(&Module::Unit);
    let before = world.units().len();
    let seed = GameRandom::new([29, 73, 181]);
    let mut random = seed;
    assert_eq!(
        world.run_building_script(&assets, turret, &mut random, None),
        Err(HostError::Live(LiveError::InvalidPosition))
    );
    assert_eq!(world.units().len(), before);
    assert_eq!(random, seed);
}
