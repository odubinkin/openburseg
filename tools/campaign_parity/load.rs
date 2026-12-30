//! Authored maximum-quota three-seat authority and projection workload.
/// Fill each starting force before projection and without changing production code.
/// - `world` Synthetic room.
/// - `assets` Authored definitions.
/// - `rng` Shared simulation seed.
pub(super) fn fill_roster(world: &mut World, assets: &GameAssets, rng: &mut scripts::GameRandom) {
    for seat in 0..3 {
        let owner = world.buildings[seat].owner;
        let origin = world.buildings[seat].origin;
        for c in WorldMap::radius_cells(origin, 10) {
            if world.houses[owner.id()].unit_count >= 20 {
                break;
            }
            if !world.map.active(c)
                || world.map.at(c).unit.is_some()
                || world.map.at(c).building.is_some()
            {
                continue;
            }
            world
                .create_positioned_ground(
                    assets,
                    owner,
                    FieldKind::from_id(9).unwrap(),
                    c,
                    Heading::from_byte(0),
                    allocation::FieldPresence::Deployed,
                    rng,
                )
                .unwrap();
        }
        assert_eq!(world.houses[owner.id()].unit_count, 20);
    }
    world.refresh_sight(assets);
}

/// Count scene constructors only in the injected test harness.
pub(crate) static REBUILDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn full_roster_load() {
    use orders::{Admission, Intent, Order as Cmd};
    let mut a = crate::test_fixtures::assets();
    let mut settings = room([1, 0, 2], EMPTY);
    settings.fast = std::env::var("LOAD_SPEED").unwrap() == "fast";
    let interval = if settings.fast { 16 } else { 20 };
    let mut game = Authority::prepare(&mut a, 4, settings, [1; 32], [2; 3]).unwrap();
    game.go();
    let display = std::env::var("LOAD_DISPLAY").unwrap() == "1";
    let mut scenes: Vec<_> = (0..3)
        .filter(|_| display)
        .map(|seat| control::SeatScene::new(game.assets(), game.view(seat).unwrap(), 0).unwrap())
        .collect();
    let mut durations = Vec::new();
    let mut rebuild_us = 0;
    let mut samples = Vec::new();
    let mut receipts = [0; 3];
    let mut rejected = [0; 3];
    let mut passes = [0; 3];
    for tick in 1..=660u64 {
        let start = std::time::Instant::now();
        for seat in 0..3 {
            let v = game.view(seat).unwrap();
            let ids: Vec<_> = v
                .entities
                .iter()
                .filter(|(h, e)| h.kind == UNIT && e.owner == v.house())
                .map(|(&h, _)| h)
                .collect();
            assert_eq!(ids.len(), 20);
            let command = Cmd {
                match_id: 8,
                id: tick,
                subjects: vec![ids[tick as usize % 20]],
                intent: Intent::Move(64 * (20 + (tick % 20) as u16) + 25),
            };
            assert_eq!(game.submit(seat, command).unwrap(), Admission::Queued);
        }
        let out = game.step(tick * interval).unwrap();
        for i in 0..3 {
            assert_eq!(out[i].receipts.len(), 1);
            assert_eq!(out[i].receipts[0].id, tick);
            receipts[i] += 1;
            rejected[i] += usize::from(!out[i].receipts[0].accepted);
            assert_eq!(game.view(i as u8).unwrap().tick, tick);
            passes[i] += 1;
        }
        if tick > 60 {
            samples.push(start.elapsed().as_micros());
        }
        for (seat, scene) in scenes.iter_mut().enumerate() {
            let before = REBUILDS.load(std::sync::atomic::Ordering::Relaxed);
            let start = std::time::Instant::now();
            scene
                .sync(game.assets(), game.view(seat as u8).unwrap(), tick)
                .unwrap();
            let elapsed = start.elapsed().as_nanos();
            durations.push(elapsed);
            if REBUILDS.load(std::sync::atomic::Ordering::Relaxed) != before {
                rebuild_us += elapsed / 1000;
            }
        }
    }
    if display {
        durations.sort();
        let rebuilds = REBUILDS.load(std::sync::atomic::Ordering::Relaxed) - scenes.len();
        println!("display updates={} rebuilds={rebuilds} rebuild_total_us={rebuild_us} mean_us={:.2} p95_us={} max_us={}",
            durations.len(), durations.iter().sum::<u128>() as f64 / durations.len() as f64 / 1000.0,
            durations[1880]/1000, durations[1979]/1000);
    }
    samples.sort();
    let budget = u128::from(interval) * 1000;
    let missed = samples.iter().filter(|&&us| us > budget).count();
    let mean = samples.iter().sum::<u128>() as f64 / samples.len() as f64;
    println!(
        "{} ticks={} interval_ms={interval} passes={passes:?} receipts={receipts:?} rejected={rejected:?} missed={missed} mean_us={mean:.2} p95_us={} max_us={}",
        if display {"observer"} else {"authority"},
        game.tick(),
        samples[569],
        samples[599]
    );
    assert_eq!(passes, [660; 3]);
    assert_eq!(receipts, [660; 3]);
    assert_eq!(rejected, [0; 3]);
    assert!(mean < budget as f64);
}
