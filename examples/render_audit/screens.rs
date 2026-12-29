//! Compare screen publications entirely in memory.
use super::{
    compare,
    composition::mask_pixels,
    device::Surface,
    display::Display,
    effects, filter,
    screen::{ScreenOutput, Screens},
    Readback, Scenario, HEIGHT, WIDTH,
};
use macroquad::prelude::{info, vec2, Rect};
use openburseg::{
    assets::GameAssets,
    campaign::{
        briefing::BriefingFlow,
        finale::{Finale, Origin},
        BannerState, MissionReport, StatisticsScreen,
    },
    mission::House,
    pause::{
        Confirmation, HouseChooser, Outcome, PauseMenu, PauseOpening, Screen, DISPLAY_EFFECTS,
        PIXEL_FILTERS,
    },
    presentation::{
        self as p,
        palette::{FadeDirection, RasterFade},
        retained, Raster,
    },
    startup::{BootLogo, Title},
};

/// Compare the device screen publications to software originals.
///
/// - `a` Resources loaded by the selected scenario.
pub(super) fn run(a: &GameAssets) {
    graphics_preview(a);
    for fault in ["shader unavailable", "allocation failed"] {
        super::device::FAIL.set(Some(fault));
        assert!(matches!(Screens::new(),Err(reason) if reason==fault));
    }
    assert!(super::device::Surface::new((0, 224)).is_err());
    let mut gpu = Screens::new().unwrap();
    let destination = Surface::new((WIDTH as u32, HEIGHT as u32)).unwrap();
    let window = vec2(WIDTH as f32, HEIGHT as f32);
    let fit = Rect::new(0., 0., window.x, window.y);
    let mut output = ScreenOutput::default();
    let mut display = Display::default();
    let mut n = 0;
    let mut effected = 0;
    let mut check = |cpu: Raster, native: Raster, check_effects: bool| {
        n += 1;
        assert!(native.rgba.is_empty());
        assert!(
            native.recover().rgba == cpu.rgba,
            "software recovery observation {n}"
        );
        if n == 2 {
            super::device::FAIL.set(Some("context lost"));
            assert!(matches!(gpu.render(&native), Err("context lost")));
            drop(std::mem::replace(&mut gpu, Screens::new().unwrap()));
        }
        let source = gpu.render(&native).unwrap();
        let image = source.get_texture_data();
        compare(
            n,
            &cpu.rgba,
            Readback {
                bytes: &image.bytes,
                stride: WIDTH * 4,
                bottom_up: false,
                bgra: false,
            },
        )
        .expect("screen publication, x, y");
        if check_effects {
            filter::SETTINGS.set(filter::Settings {
                extended: true,
                pixel_filter: 4,
                display_effect: 2,
                ..Default::default()
            });
            let colors = cpu.rgba.as_chunks::<4>().0;
            let mut expected: Vec<u8> = (0..WIDTH * HEIGHT)
                .flat_map(|i| effects::reference(colors, WIDTH, HEIGHT, i % WIDTH, i / WIDTH, 4))
                .collect();
            mask_pixels(&mut expected, WIDTH, 2, 0);
            for changed in [true, false] {
                destination.pass(None, || {
                    output.draw(&source, changed, fit, window, 1., &mut display);
                });
                let shown = destination.target.texture.get_texture_data();
                compare(
                    n,
                    &expected,
                    Readback {
                        bytes: &shown.bytes,
                        stride: WIDTH * 4,
                        bottom_up: false,
                        bgra: false,
                    },
                )
                .expect("screen with Smooth and CRT, publication, x, y");
                assert!(filter::SETTINGS.get().warning.is_none());
                effected += 1;
            }
        }
    };
    let mut pair = |paint: &dyn Fn() -> Raster| {
        retained::select(false);
        let cpu = paint();
        retained::select(true);
        let native = paint();
        retained::select(false);
        check(cpu.clone(), native.clone(), true);
        {
            for direction in [FadeDirection::Black, FadeDirection::Reveal] {
                let wrap = |image| {
                    RasterFade::with_delay(image, a.battlefield.atlas.palette, direction, 1)
                };
                let (mut x, mut y) = (wrap(cpu.clone()), wrap(native.clone()));
                loop {
                    let native_fade = y.raster().unwrap();
                    let check_effects = direction == FadeDirection::Black && native_fade.fade == 1;
                    check(x.raster().unwrap(), native_fade, check_effects);
                    if x.finished() {
                        break;
                    }
                    assert_eq!(x.observe(), y.observe());
                }
            }
        }
    };
    let mut scenario = Scenario::new(a, true);
    scenario.observe(a, 1);
    pair(&|| scenario.retained().raster(a).unwrap());
    pair(&|| scenario.panel(a));
    let house = House::Atreides;
    let mut sim = openburseg::startup::new_session(a, house, 1).unwrap();
    let mut menu = PauseOpening::new(a, 0, false);
    while !menu.observe(&mut sim) {}
    pair(&|| p::pause::pause(a, menu.menu(), &sim).unwrap());
    let mut sound = menu.menu().clone();
    sound
        .step_with_pointer(a, &mut sim, 64, Some((48, crate::SOUND_ROW)))
        .unwrap();
    assert!(sound.sound_menu);
    pair(&|| p::pause::pause(a, &sound, &sim).unwrap());
    let mut dialog = menu.menu().clone();
    dialog.screen = Screen::Confirmation(Confirmation::Restart);
    pair(&|| p::pause::pause(a, &dialog, &sim).unwrap());
    dialog.screen = Screen::Password;
    pair(&|| p::pause::pause(a, &dialog, &sim).unwrap());
    let startup = PauseOpening::new(a, 0, true);
    pair(&|| p::pause::pause(a, startup.menu(), &sim).unwrap());
    let mut options = menu.menu().clone();
    options
        .step_with_pointer(a, &mut sim, 64, Some((48, crate::GRAPHICS_ROW)))
        .unwrap();
    assert!(options.graphics_menu);
    for (y, pixel, display) in [(104, 1, 0), (104, 2, 0), (120, 2, 1), (120, 2, 2)] {
        options.step(a, &mut sim, 0).unwrap();
        options
            .step_with_pointer(a, &mut sim, 64, Some((48, y)))
            .unwrap();
        assert_eq!(
            (
                options.graphics.pixel_filter,
                options.graphics.display_effect
            ),
            (pixel, display)
        );
        pair(&|| p::pause::pause(a, &options, &sim).unwrap());
    }
    options.step(a, &mut sim, 0).unwrap();
    options
        .step_with_pointer(a, &mut sim, 64, Some((48, 56)))
        .unwrap();
    assert!(!options.graphics.extended);
    for expected in 1..=openburseg::pause::EFFECTS.len() {
        options.step(a, &mut sim, 0).unwrap();
        options
            .step_with_pointer(a, &mut sim, 64, Some((48, 104)))
            .unwrap();
        assert_eq!(
            options.graphics.effect,
            expected % openburseg::pause::EFFECTS.len()
        );
        pair(&|| p::pause::pause(a, &options, &sim).unwrap());
    }
    options.step(a, &mut sim, 0).unwrap();
    options
        .step_with_pointer(a, &mut sim, 64, Some((48, 56)))
        .unwrap();
    assert!(options.graphics.extended);
    assert_eq!(
        (
            options.graphics.pixel_filter,
            options.graphics.display_effect
        ),
        (2, 2)
    );
    pair(&|| p::pause::pause(a, &options, &sim).unwrap());
    pair(&|| p::pause::house_choice(a, &HouseChooser::new(0)).unwrap());
    let logo = BootLogo::new(&a.screens);
    pair(&|| p::startup::logo(&a.screens, &logo).unwrap());
    let mut title = Title::new(&a.screens, false, Default::default(), 0);
    for i in 0..240 {
        title.step(&a.screens, 0);
        if [0, 30, 120, 239].contains(&i) {
            pair(&|| p::startup::title(&a.screens, &title).unwrap());
        }
    }
    let mut tutorial = openburseg::tutorial::Player::new(&a.tutorial, false, [0; 64]).unwrap();
    for _ in 0..8 {
        tutorial.step(Some(0)).unwrap();
        pair(&|| p::startup::tutorial(&a.tutorial, &tutorial).unwrap());
    }
    let mut briefing = BriefingFlow::begin_campaign(a, &mut sim, house, 1).unwrap();
    for i in 0..120 {
        briefing.step(a, &mut sim, 0).unwrap();
        if i % 20 == 0 {
            pair(&|| p::briefing::briefing(a, &briefing).unwrap());
        }
    }
    let stats = StatisticsScreen::begin(
        &a.campaign,
        MissionReport {
            won: true,
            house,
            stage: 1,
            score: 123,
            elapsed_ticks: 12345,
            hours: 0,
            minutes: 3,
            counts: [4; 6],
            increments: [1; 3],
            rank: [b'A'; 17],
            next_password: None,
        },
    );
    pair(&|| p::campaign::statistics(a, &stats).unwrap());
    for won in [true, false] {
        pair(&|| {
            p::campaign::banner(
                a,
                won,
                BannerState {
                    y: 80,
                    frame: 1,
                    ..Default::default()
                },
            )
            .unwrap()
        });
    }
    let mut finale = Finale::begin(house, Origin::Victory, 0).unwrap();
    for i in 0..160 {
        finale.step(&a.screens, 0).unwrap();
        if i % 20 == 0 {
            pair(&|| p::campaign::finale(a, &finale).unwrap());
        }
    }
    filter::SETTINGS.set(Default::default());
    info!("audit screens={} screen_effect_comparisons={}", n, effected);
}

/// Verify same-frame changes on one retained Graphics picture, independent of label updates.
///
/// - `assets` Game resources used to draw the Graphics pause page.
fn graphics_preview(assets: &GameAssets) {
    let mut mission = openburseg::startup::new_session(assets, House::Atreides, 1).unwrap();
    let mut opening = PauseOpening::new(assets, 0, false);
    while !opening.observe(&mut mission) {}
    let mut menu = opening.menu().clone();
    let select = |menu: &mut PauseMenu, mission: &mut _, y| {
        menu.step(assets, mission, 0).unwrap();
        assert_eq!(
            menu.step_with_pointer(assets, mission, 64, Some((48, y)))
                .unwrap(),
            Outcome::Active
        );
    };
    select(&mut menu, &mut mission, crate::GRAPHICS_ROW);
    retained::select(true);
    let raster = p::pause::pause(assets, &menu, &mission).unwrap();
    retained::select(false);
    let mut screens = Screens::new().unwrap();
    let source = screens.render(&raster).unwrap();
    let window = vec2(980., 672.);
    let destination = Surface::new((980, 672)).unwrap();
    let fit = Rect::new(10., 0., 960., 672.);
    let mut output = ScreenOutput::default();
    let mut display = Display::default();
    let mut changed = true;
    let mut draw = |menu: &PauseMenu| {
        filter::SETTINGS.set(filter::Settings::from(menu.graphics));
        destination.pass(None, || {
            output.draw(
                &source,
                std::mem::take(&mut changed),
                fit,
                window,
                1.,
                &mut display,
            );
        });
        assert!(filter::SETTINGS.get().warning.is_none());
        destination.target.texture.get_texture_data().bytes
    };
    let plain = draw(&menu);
    for expected in PIXEL_FILTERS.into_iter().skip(1) {
        select(&mut menu, &mut mission, 104);
        assert!(
            draw(&menu) != plain,
            "Graphics Pixel Filter {expected} had no visible effect"
        );
    }
    select(&mut menu, &mut mission, 104);
    assert!(
        draw(&menu) == plain,
        "Pixel Filter Off did not restore the preview"
    );
    select(&mut menu, &mut mission, 104);
    let filtered = draw(&menu);
    let mut previous = filtered.clone();
    for expected in DISPLAY_EFFECTS.into_iter().skip(1) {
        select(&mut menu, &mut mission, 120);
        let picture = draw(&menu);
        assert!(
            picture != previous,
            "Graphics Display Effect {expected} had no visible effect"
        );
        previous = picture;
    }
    let combined = previous;
    select(&mut menu, &mut mission, 120);
    assert!(
        draw(&menu) == filtered,
        "Display Effect Off did not restore the filtered preview"
    );
    select(&mut menu, &mut mission, 120);
    select(&mut menu, &mut mission, 120);
    select(&mut menu, &mut mission, 56);
    assert!(draw(&menu) == plain, "Extended effects leaked into Classic");
    select(&mut menu, &mut mission, 104);
    assert!(
        draw(&menu) == filtered,
        "Classic Effect did not apply in Classic Graphics"
    );
    select(&mut menu, &mut mission, 56);
    assert!(
        draw(&menu) == combined,
        "switching back to Extended lost its effects"
    );
    select(&mut menu, &mut mission, 40);
    assert!(!menu.graphics_menu);
    assert!(
        draw(&menu) == combined,
        "leaving Graphics changed the Extended effects"
    );
    select(&mut menu, &mut mission, crate::GRAPHICS_ROW);
    assert!(
        draw(&menu) == combined,
        "reopening Graphics lost the preview"
    );
    for _ in 1..PIXEL_FILTERS.len() {
        select(&mut menu, &mut mission, 104);
    }
    select(&mut menu, &mut mission, 120);
    assert!(
        draw(&menu) == plain,
        "turning off both Extended effects picked up Classic Effect"
    );
    filter::SETTINGS.set(Default::default());
    info!("audit live Graphics preview pixel_filters=4 display_effects=2");
}
