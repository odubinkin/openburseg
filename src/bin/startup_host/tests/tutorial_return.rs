use super::*;

#[test]
#[ignore = "requires locally extracted title and tutorial artwork and a native audio device"]
fn aborting_an_explicit_tutorial_returns_to_the_title_with_the_current_session() {
    let (mut assets, mut audio) = stock_graphics_with_silent_audio();
    let mut simulation = startup::new_session(&assets, House::Ordos, 2).unwrap();
    let texture = Texture2D::default();
    let cold = title_menu_pictures(&assets, &simulation, true);
    let warm = title_menu_pictures(&assets, &simulation, false);
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    let destination = {
        let mut settings = Settings::default();
        let mut task = pin!(run(
            &mut assets,
            &mut simulation,
            &mut audio,
            &texture,
            &mut settings
        ));
        assert!((0..800).any(|_| {
            let (state, draw) = graphics::step(task.as_mut(), idle);
            assert!(state.is_pending());
            draw.is_some_and(|draw| {
                cold.iter()
                    .any(|menu| draw.publication.as_ref() == Some(menu))
            })
        }));
        for keys in [
            &[KeyCode::Down][..],
            &[],
            &[KeyCode::Down],
            &[],
            &[KeyCode::Enter],
        ] {
            for _ in 0..5 {
                let input = graphics::Frame { keys, ..idle };
                assert!(graphics::step(task.as_mut(), input).0.is_pending());
            }
        }
        for _ in 0..45 {
            let (state, draw) = graphics::step(task.as_mut(), idle);
            assert!(state.is_pending());
            assert!(draw.is_some());
        }
        let abort = graphics::Frame {
            keys: &[KeyCode::P],
            ..idle
        };
        assert!(
            (0..1000).any(|tick| {
                let input = if tick < 36 && tick % 4 == 0 {
                    abort
                } else {
                    idle
                };
                let (state, draw) = graphics::step(task.as_mut(), input);
                assert!(state.is_pending());
                draw.is_some_and(|draw| {
                    warm.iter()
                        .any(|menu| draw.publication.as_ref() == Some(menu))
                })
            }),
            "the tutorial did not return to the warm title" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        let accept = graphics::Frame {
            keys: &[KeyCode::Enter],
            ..idle
        };
        (0..120)
            .find_map(|tick| {
                match graphics::step(task.as_mut(), if tick % 4 == 0 { accept } else { idle }).0 {
                    Poll::Pending => None,
                    Poll::Ready(result) => Some(result.unwrap()),
                }
            })
            .unwrap()
    };
    assert!(matches!(destination, Destination::ChooseHouse { .. }));
    assert_eq!(simulation.world().mission.house, House::Ordos);
    assert_eq!(simulation.world().mission.stage, 2);
    assert_eq!(simulation.tick(), 0);
}
