use super::*;
use openburseg::pause::{Key, PasswordEditor};

#[test]
#[ignore = "requires locally extracted startup graphics and campaign passwords and a native audio device"]
fn the_startup_password_opens_a_briefing_for_the_requested_house_and_stage() {
    let (mut assets, mut audio) = stock_graphics_with_silent_audio();
    let house = House::Ordos;
    let stage = 2;
    let password = assets.campaign.password(house, stage).unwrap();
    let mut simulation = startup::new_session(&assets, House::Atreides, 1).unwrap();
    let texture = Texture2D::default();
    let menu = title_menu_pictures(&assets, &simulation, true);
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    let mut settings = Settings::default();
    let mut steps = Vec::new();
    let mut keyboard = PasswordEditor::default();
    for letter in password {
        for _ in 0..29 {
            if keyboard.character(&assets) == letter {
                break;
            }
            assert!(keyboard.move_cursor(Key::Right));
            steps.push(&[KeyCode::Right][..]);
        }
        assert_eq!(keyboard.character(&assets), letter);
        assert!(keyboard.edit(letter));
        steps.push(&[KeyCode::Enter][..]);
    }
    assert!(keyboard.submit_selected());
    let destination = {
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
                menu.iter()
                    .any(|menu| draw.publication.as_ref() == Some(menu))
            })
        }));

        let mut observe = |keys, frames| {
            for _ in 0..frames {
                assert!(
                    graphics::step(task.as_mut(), graphics::Frame { keys, ..idle })
                        .0
                        .is_pending()
                );
            }
        };
        for keys in [&[KeyCode::Down][..], &[][..], &[KeyCode::Enter][..]] {
            observe(keys, 5);
        }
        observe(&[], 100);
        // Password immediately follows the initially focused Load row.
        observe(&[KeyCode::Down], 1);
        observe(&[], 10);
        observe(&[KeyCode::Enter], 1);
        observe(&[], 100);

        for key in steps {
            observe(key, 1);
            observe(&[], 1);
        }
        observe(&[KeyCode::Enter], 1);

        (0..180)
            .find_map(|_| match graphics::step(task.as_mut(), idle).0 {
                Poll::Ready(result) => Some(result.unwrap()),
                Poll::Pending => None,
            })
            .expect("startup never accepted the campaign destination")
    };
    assert!(
        matches!(destination, Destination::Mission(owner, number) if owner == house && number == stage)
    );
    let (chooser, flow) =
        startup::route_destination(&assets, &mut simulation, destination).unwrap();
    assert!(chooser.is_none());
    let flow = flow.unwrap();
    assert_eq!((flow.house, flow.stage), (house, stage));
    assert_eq!(simulation.tick(), 0);
    assert_eq!(simulation.world().mission.house, House::Atreides);
}
