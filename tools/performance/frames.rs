                if matches!(env!("PERF_MODE"), "trace" | "edge") {
                    let window = vec2(screen_width(), screen_height());
                    let surface = super::device::Surface::new((window.x as u32, window.y as u32)).unwrap();
                    let read = |battle: &mut Battle, texture: &Texture2D| {
                        surface.pass(None, || {
                            battle.compose(texture, Some(vec2(80., 120.)), window, 1.);
                        });
                        surface.target.texture.get_texture_data().bytes
                    };
                    let pixels = read(&mut battle, &color);
                    let repeat = read(&mut battle, &color);
                    assert!(pixels == repeat, "repeated composition {work:?} {n}");
                    battle.force_redraw();
                    battle.render_faded(assets, &scene, steps).unwrap();
                    let source = &battle.color.target.texture;
                    let refreshed = filter.apply_world(source, true);
                    let other = read(&mut battle, &refreshed);
                    if let Some(i) = pixels.iter().zip(&other).position(|(a,b)| a!=b) {
                        panic!("{work:?} {n} byte {i} full redraw");
                    }
                    info!("perf {work:?} {} pixels={}", n+1, blake3::hash(&pixels));
                    info!("perf {work:?} {} pixels={}", n+1, blake3::hash(&repeat));
                }
