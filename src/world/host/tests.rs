use super::*;
use crate::{
    emc::{Program, Step},
    mission::House,
    resources::EmcScript,
    world::{geometry::Direction, live::FieldClock, traversal::cell_cost},
};

fn program(words: &[u16]) -> Program {
    Program::decode(
        Module::Unit,
        &EmcScript {
            order: vec![0],
            bytecode: words.iter().flat_map(|v| v.to_be_bytes()).collect(),
        },
    )
    .unwrap()
}

#[test]
fn retry_reexecutes_callback_without_losing_arguments() {
    let p = program(&[0x4307, 0x4e16, 0x4c01, 0x8003]);
    let mut vm = Vm::new(&p, 0).unwrap();
    assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
    let call = vm.step(&p).unwrap();
    assert!(matches!(call, Step::Callback(_)));
    assert_eq!(vm.argument(0).unwrap(), 7);
    vm.complete_callback_with_retry(0, true).unwrap();
    assert_eq!(vm.pc(), Some(1));
    assert_eq!(vm.step(&p).unwrap(), call);
    assert_eq!(vm.argument(0).unwrap(), 7);
    vm.complete_callback(1).unwrap();
    assert_eq!(vm.pc(), Some(2));
}

#[test]
fn live_emc_route_pass_and_pending_host_boundary() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut choice = None;
    'actors: for u in world.units() {
        if u.owner != House::Atreides || !matches!(u.kind.id(), 2..=5 | 7..=15) {
            continue;
        }
        let Some(position) = u.position() else {
            continue;
        };
        for dir in Direction::ALL {
            let Some(goal) = assets.geometry.adjacent(position, dir.heading()).cell() else {
                continue;
            };
            let tile = world.map.at(goal);
            if !world.map.active(goal) || tile.unit.is_some() || tile.building.is_some() {
                continue;
            }
            let actor = world
                .traversal_actor(&assets, u.id, Some(Target::Cell(goal)))
                .unwrap();
            let cell = world.traversal_at(&assets, goal).unwrap();
            if cell_cost(
                &assets.world_rules,
                House::Atreides,
                actor,
                cell,
                dir.diagonal(),
            )
            .score()
                < 256
            {
                choice = Some((u.id, goal));
                break 'actors;
            }
        }
    }
    let (id, goal) = choice.unwrap();
    let operand = target_word(Target::Cell(goal)).unwrap();
    // This test program sets a destination, then alternates the route
    // callback (slot 12) with the delay callback (slot 16).
    let p = program(&[
        0x2300, operand, 0x4e05, 0x4c01, 0x2300, operand, 0x4e0c, 0x4c01, 0x4305, 0x4e10, 0x4c01,
        0x8004,
    ]);
    world.scripts.units.get_mut(&id).unwrap().vm = Vm::new(&p, 0).unwrap();
    assets.programs.insert(Module::Unit, p);
    let mut clock = FieldClock::default();
    let mut random = GameRandom::new([0; 3]);
    let viewport = Viewport {
        origin: world.unit(id).unwrap().cell().unwrap(),
    };
    let mut arrived = false;
    let mut moved = 0;
    for now in 0..1000 {
        let report = world
            .field_unit_pass_elapsed(&assets, id, clock.advance(now), viewport, &mut random, 0)
            .unwrap();
        assert!(!matches!(report.script, Some(ScriptRun::Pending { .. })));
        if let Some(crate::world::live::MotionTick::Moved(motion)) = report.motion {
            moved += usize::from(motion.from != motion.to);
            if motion.arrived {
                arrived = true;
                break;
            }
        }
    }
    assert!(arrived && moved > 1);
    assert_eq!(world.unit(id).unwrap().cell(), Some(goal));
    assert_eq!(world.map.at(goal).unit, Some(id));
    // A real missing host instruction must stay pending, even when
    // resumed, and cannot consume the script instruction budget.
    let p = program(&[0x4e02, 0x8000]);
    let state = world.scripts.units.get_mut(&id).unwrap();
    state.vm = Vm::new(&p, 0).unwrap();
    state.delay = 0;
    assets.programs.insert(Module::Unit, p);
    let before = world.unit(id).unwrap().clone();
    let first = world
        .run_unit_script(&assets, id, viewport, &mut random, None)
        .unwrap();
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = first.clone()
    else {
        panic!("missing callback completed")
    };
    assert_eq!(request.slot, 2);
    assert_eq!(effect, None);
    assert_eq!(
        world
            .run_unit_script(&assets, id, viewport, &mut random, Some(pass))
            .unwrap(),
        first
    );
    assert_eq!(world.unit(id).unwrap(), &before);
}
