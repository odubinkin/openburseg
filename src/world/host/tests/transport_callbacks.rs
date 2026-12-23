use super::*;

#[test]
fn field_vm_store_publishes_its_transport_operand_without_dispatching_a_callback() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let unit = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let destination = Target::Building(refinery);
    let reservation = world.script_target_word(destination).unwrap();
    let program = program(&[0x2300, reservation, 0x4904, 0x4801]);
    world.scripts.units.get_mut(&unit).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Unit, program);
    let mut random = GameRandom::new([73, 87, 191]);
    let viewport = Viewport {
        origin: Cell { x: 20, y: 22 },
    };

    assert!(matches!(
        world.run_unit_script(&assets, unit, viewport, &mut random, None),
        Ok(ScriptRun::Finished { .. })
    ));
    assert_eq!(world.unit(unit).unwrap().transport.link, Some(destination));
    assert_eq!(world.building(refinery).unwrap().access.reserved_for, None);
}

#[test]
fn a_blocked_building_callback_resumes_before_the_structure_retires() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let origin = Cell { x: 27, y: 24 };
    let id = world.map.at(origin).building.unwrap();
    let kind = world.building(id).unwrap().kind;
    let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
    let correct_waves = assets.world_rules.demolition_waves[shape].clone();
    assets.world_rules.demolition_waves[shape][0] = vec![i16::MAX];
    let script = EmcScript {
        order: vec![0],
        bytecode: [0x4e16_u16, 0x4e17, 0x8002]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    let program = Program::decode(Module::Build, &script).unwrap();
    world.scripts.buildings.get_mut(&id).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Build, program);
    let seed = GameRandom::new([27, 69, 239]);
    let mut random = seed;
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = world
        .run_building_script(&assets, id, &mut random, None)
        .unwrap()
    else {
        panic!("out-of-range explosion executed"); // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 22);
    assert_eq!(
        effect,
        Some(crate::world::live::PendingEffect::Construction)
    );
    assert_eq!(world.map.at(origin).building, Some(id));
    assert_eq!(random, seed);

    assets.world_rules.demolition_waves[shape] = correct_waves;
    assert_eq!(
        world.run_building_script(&assets, id, &mut random, Some(pass)),
        Ok(ScriptRun::Finished {
            executed: 2,
            reason: PassEnd::Halted,
        })
    );
    assert_eq!(world.map.at(origin).building, None);
    assert!(world.building(id).is_none());
    assert!(!world.scripts.buildings.contains_key(&id));
    assert_ne!(random, seed);
}

#[test]
fn unit_script_reports_transport_pending_and_preserves_the_original_callback() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let origin = Cell { x: 23, y: 26 };
    let id = world.map.at(origin).unit.unwrap();
    let program = program(&[0x4e14, 0x4801]);
    world.scripts.units.get_mut(&id).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Unit, program);
    let viewport = Viewport { origin };
    let seed = GameRandom::new([31, 163, 47]);
    let mut random = seed;
    let result = world
        .run_unit_script(&assets, id, viewport, &mut random, None)
        .unwrap();
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = result.clone()
    else {
        panic!("a ground vehicle cannot unload carrier cargo"); // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 20);
    assert_eq!(effect, Some(crate::world::live::PendingEffect::Transport));
    assert_eq!(
        world.run_unit_script(&assets, id, viewport, &mut random, Some(pass)),
        Ok(result)
    );
    assert_eq!(world.map.at(origin).unit, Some(id));
    assert_eq!(random, seed);
}
