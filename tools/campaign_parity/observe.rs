//! Campaign replay, panel and save comparisons.
#[test]
fn paired_campaign() {
    use crate::save::Snapshot;
    let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let reference = std::path::PathBuf::from(std::env::var_os("REFERENCE").unwrap());
    let assets = crate::test_fixtures::mission_return_assets();
    for direct in [false, true] {
        let mut scenario = Scenario::new(&assets, direct);
        for tick in 1..=120 {
            let observation = scenario.audit_observe(&assets, tick);
            let prefix = format!("synthetic-{direct}-{tick:03}");
            let raster = scenario.frames.raster(&assets).unwrap();
            std::fs::write(output.join(format!("{prefix}-pixels")), raster.rgba).unwrap();
            std::fs::write(output.join(format!("{prefix}-state")), observation.state).unwrap();
            std::fs::write(
                output.join(format!("{prefix}-events")),
                format!(
                    "{:?} {:?} {:?} {:?} {:?} {:?}",
                    observation.input,
                    observation.passes,
                    observation.report,
                    observation.sound,
                    observation.logical_camera,
                    scenario.simulation.random()
                ),
            )
            .unwrap();
        }
    }
    for victory in [false, true] {
        for effects in [false, true] {
            let scenario = Scenario::new(&assets, true);
            let mut save = Snapshot {
                simulation: scenario.simulation,
                camera: scenario.camera,
                navigation: scenario.navigation,
                control: scenario.control,
                tick: 0,
                selection: 0,
            };
            if victory {
                save.simulation.result = MissionOutcome::Victory;
            }
            if effects {
                let map = &mut save.simulation.world.map;
                let effect = assets
                    .battlefield
                    .animations
                    .sprite_clips
                    .iter()
                    .position(|clip| clip.frames.first().is_some_and(|frame| frame.duration > 0))
                    .unwrap();
                for x in [21, 22] {
                    map.start_sprite_animation(
                        &assets.battlefield,
                        crate::world::combat::ImpactCue {
                            position: crate::world::geometry::Position::center(Cell { x, y: 20 }),
                            effect: effect as u16,
                            owner: House::Atreides,
                            duration: None,
                        },
                    );
                }
                assert_eq!(
                    map.sprite_animations()
                        .iter()
                        .map(|a| a.id)
                        .collect::<Vec<_>>(),
                    [0, 1]
                );
            }
            let name = format!("save-{victory}-{effects}");
            let bytes = save.encode(42).unwrap();
            std::fs::write(output.join(&name), &bytes).unwrap();
            let original = std::fs::read(reference.join(&name)).unwrap();
            let mut restored = Snapshot::decode(&assets, &original).unwrap();
            assert_eq!(restored.encode(42).unwrap(), original);
            if effects {
                // Construct an old network record independently of the canonical writer.
                use std::io::Write;
                let mut raw = Vec::new();
                save.write(&mut raw);
                let mut records = Vec::new();
                let mut legacy = Vec::new();
                for animation in save.simulation.world.map.sprite_animations() {
                    animation.write(&mut records);
                    (if animation.id == 0 {
                        None
                    } else {
                        Some(House::Ordos)
                    })
                    .write(&mut legacy);
                    animation.write(&mut legacy);
                }
                let start = raw
                    .windows(records.len())
                    .position(|part| part == records)
                    .unwrap();
                raw.splice(start..start + records.len(), legacy);
                let mut encoder = flate2::write::ZlibEncoder::new(
                    original[..14].to_vec(),
                    flate2::Compression::fast(),
                );
                encoder.write_all(&raw).unwrap();
                let mut data = encoder.finish().unwrap();
                crc32fast::hash(&data).write(&mut data);
                let decoded = Snapshot::decode(&assets, &data);
                if output == reference && std::env::var_os("MODERN_REFERENCE").is_none() {
                    assert!(decoded.is_none());
                } else {
                    assert_eq!(decoded.unwrap().encode(42).unwrap(), original);
                }
            }
            for index in [12, 13] {
                let mut invalid = original.clone();
                invalid[index] = if index == 12 { House::Ordos as u8 } else { 3 };
                let end = invalid.len() - 4;
                let crc = crc32fast::hash(&invalid[..end]);
                invalid[end..].copy_from_slice(&crc.to_le_bytes());
                assert!(Snapshot::decode(&assets, &invalid).is_none());
            }
            assert!(Snapshot::decode(&assets, &original[..original.len() - 1]).is_none());
            let mut extra = original.clone();
            extra.push(0);
            assert!(Snapshot::decode(&assets, &extra).is_none());
            for tick in 1..=8 {
                let progress =
                    restored
                        .simulation
                        .advance(&assets, tick, restored.camera.viewport());
                let mut state = Vec::new();
                restored.simulation.write(&mut state);
                state.extend(format!("{progress:?}").as_bytes());
                std::fs::write(output.join(format!("{name}-{tick}")), state).unwrap();
            }
        }
    }
}

#[test]
fn paired_panel() {
    use crate::world::control::product::ProductModal;
    let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let assets = crate::test_fixtures::mission_return_assets();
    let mut scene = Scenario::new(&assets, false);
    let site = Cell { x: 27, y: 24 };
    let viewport = scene.camera.viewport();
    let sim = &mut scene.simulation;
    let yard = sim.world.map.at(site).building.unwrap();
    assert_eq!(
        sim.apply_input(&assets, &mut scene.control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    assert_eq!(
        sim.apply_input_with_panel_wait(
            &assets,
            &mut scene.control,
            Input::A(site),
            viewport,
            true
        ),
        Ok(InputResult::Panel)
    );
    let grid = sim.world.ordinary_product_grid(&assets, yard);
    for slot in [0, grid.iter().position(|&item| item == 0).unwrap()] {
        let mut sim = scene.simulation.clone();
        let mut control = scene.control;
        let mut modal = ProductModal::new(
            sim.session_display_tick(),
            0,
            assets.live.product_positions()[0],
        );
        let mut sound = sim.take_sound_commands();
        assert_eq!(
            sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
            Ok(InputResult::Changed)
        );
        sound.extend(sim.take_sound_commands());
        assert_eq!(sim.prepare_panel_reveal(&assets, &mut control), slot != 0);
        sim.restore_panel_input(&assets, &mut control).unwrap();
        assert!(matches!(
            sim.resume_panel_pass(&assets),
            Progress::Completed(_)
        ));
        assert_eq!(
            sim.world
                .building(yard)
                .unwrap()
                .construction
                .production
                .is_some(),
            slot != 0
        );
        sound.extend(sim.take_sound_commands());
        let mut bytes = Vec::new();
        sim.write(&mut bytes);
        control.write(&mut bytes);
        bytes.extend(format!("{sound:?}").as_bytes());
        std::fs::write(output.join(format!("panel-{slot}")), bytes).unwrap();
    }
}
