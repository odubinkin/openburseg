//! Startup timeout and cold restart with an authored demonstration.

use super::*;
use openburseg::{
    assets::{sha256_hex, AssetSource, FileAssets},
    tutorial::{SCENE_HEADER, SCENE_IDS},
};
use std::{collections::BTreeMap, path::Path};

#[test]
#[ignore = "requires locally extracted startup graphics and a native audio device"]
fn the_idle_title_cold_restarts_after_the_authored_demonstration() {
    struct PracticeDemo<'a> {
        stock: FileAssets<'a>,
        scenes: BTreeMap<String, Vec<u8>>,
    }

    impl AssetSource for PracticeDemo<'_> {
        fn resource(&self, name: &str) -> Result<Vec<u8>> {
            match self.scenes.get(name) {
                Some(scene) => Ok(scene.clone()),
                None => self.stock.resource(name),
            }
        }
    }

    let (mut assets, mut audio) = stock_graphics_with_silent_audio();
    let stock = FileAssets(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")));
    let manifest = String::from_utf8(stock.resource("asset-manifest.tsv").unwrap()).unwrap();
    let scenes = SCENE_IDS
        .into_iter()
        .map(|id| {
            let padding = " ".repeat(usize::from(id) + 23);
            let source = format!("{SCENE_HEADER}\n{padding}sound 47\n{padding}wait 13\nend\n");
            let digest = sha256_hex(source.as_bytes());
            assert!(!manifest.lines().any(|line| line.ends_with(&digest)));
            (format!("tutorial/scene-{id}.txt"), source.into_bytes())
        })
        .collect();
    assets.tutorial = GameAssets::load_from(&PracticeDemo { stock, scenes })
        .unwrap()
        .tutorial;
    let mut simulation = startup::new_session(&assets, House::Ordos, 2).unwrap();
    for _ in 0..4000 {
        simulation.observe_startup_display();
    }
    let texture = Texture2D::from_rgba8(1, 1, &[0; 4]);
    let frame = graphics::Frame {
        elapsed: 0.099,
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
        let (state, first) = graphics::step(task.as_mut(), frame);
        assert!(state.is_pending());
        let first = first.unwrap().pixels;
        assert!(first.chunks_exact(4).any(|pixel| pixel[..3] != [0; 3]));
        let mut boot_again = false;
        for tick in 0..2200 {
            let (state, draw) = graphics::step(task.as_mut(), frame);
            assert!(state.is_pending());
            if tick > 200 && draw.is_some_and(|draw| draw.pixels == first) {
                boot_again = true;
                break;
            }
        }
        assert!(
            boot_again,
            "the unattended demonstration never returned to the boot logo" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        (0..600)
            .find_map(|tick| {
                let input = if tick % 4 == 0 {
                    graphics::Frame {
                        keys: &[KeyCode::Enter],
                        ..frame
                    }
                } else {
                    frame
                };
                match graphics::step(task.as_mut(), input).0 {
                    Poll::Ready(result) => Some(result.unwrap()),
                    Poll::Pending => None,
                }
            })
            .unwrap()
    };
    assert!(matches!(destination, Destination::ChooseHouse { .. }));
    assert_eq!(simulation.world().mission.house, House::Atreides);
    assert_eq!(simulation.world().mission.stage, 1);
    assert_eq!(simulation.tick(), 0);
    assert!(simulation.session_display_tick() < 4000);
}
