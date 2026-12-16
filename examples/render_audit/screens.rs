//! Compare screen publications entirely in memory.
use super::{compare, screen::Screens, Readback, Scenario, WIDTH};
use openburseg::{
    assets::GameAssets,
    campaign::{
        briefing::BriefingFlow,
        finale::{Finale, Origin},
        BannerState, MissionReport, StatisticsScreen,
    },
    mission::House,
    pause::{HouseChooser, PauseOpening},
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
    for fault in ["shader unavailable", "allocation failed"] {
        super::device::FAIL.set(Some(fault));
        assert!(matches!(Screens::new(),Err(reason) if reason==fault));
    }
    assert!(super::device::Surface::new((0, 224)).is_err());
    let mut gpu = Screens::new().unwrap();
    let mut n = 0;
    let mut check = |cpu: Raster, native: Raster| {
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
        let image = gpu.render(&native).unwrap().get_texture_data();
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
    };
    let mut pair = |paint: &dyn Fn() -> Raster, fade: bool| {
        retained::select(false);
        let cpu = paint();
        retained::select(true);
        let native = paint();
        retained::select(false);
        check(cpu.clone(), native.clone());
        if fade {
            for direction in [FadeDirection::Black, FadeDirection::Reveal] {
                let wrap = |image| {
                    RasterFade::with_delay(image, a.battlefield.atlas.palette, direction, 1)
                };
                let (mut x, mut y) = (wrap(cpu.clone()), wrap(native.clone()));
                loop {
                    check(x.raster(), y.raster());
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
    pair(&|| scenario.retained().raster(a).unwrap(), true);
    pair(&|| scenario.panel(a), true);
    let house = House::Atreides;
    let mut sim = openburseg::startup::new_session(a, house, 1).unwrap();
    let mut menu = PauseOpening::new(a, 0, false);
    while !menu.observe(&mut sim) {}
    pair(&|| p::pause::pause(a, menu.menu(), &sim).unwrap(), true);
    let mut options = menu.menu().clone();
    options
        .step_with_pointer(a, &mut sim, 64, Some((48, 168)))
        .unwrap();
    assert!(options.graphics_menu);
    for _ in 0..openburseg::pause::EFFECTS.len() {
        options.step(a, &mut sim, 0).unwrap();
        options
            .step_with_pointer(a, &mut sim, 64, Some((48, 136)))
            .unwrap();
        pair(&|| p::pause::pause(a, &options, &sim).unwrap(), false);
    }
    pair(
        &|| p::pause::house_choice(a, &HouseChooser::new(0)).unwrap(),
        false,
    );
    let logo = BootLogo::new(&a.screens);
    pair(&|| p::startup::logo(&a.screens, &logo).unwrap(), true);
    let mut title = Title::new(&a.screens, false, Default::default(), 0);
    for i in 0..240 {
        title.step(&a.screens, 0);
        if [0, 30, 120, 239].contains(&i) {
            pair(&|| p::startup::title(&a.screens, &title).unwrap(), false);
        }
    }
    let mut tutorial = openburseg::tutorial::Player::new(&a.tutorial, false, [0; 64]).unwrap();
    for _ in 0..8 {
        tutorial.step(Some(0)).unwrap();
        pair(
            &|| p::startup::tutorial(&a.tutorial, &tutorial).unwrap(),
            false,
        );
    }
    let mut briefing = BriefingFlow::begin_campaign(a, &mut sim, house, 1).unwrap();
    for i in 0..120 {
        briefing.step(a, &mut sim, 0).unwrap();
        if i % 20 == 0 {
            pair(&|| p::briefing::briefing(a, &briefing).unwrap(), false);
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
    pair(&|| p::campaign::statistics(a, &stats).unwrap(), false);
    for won in [true, false] {
        pair(
            &|| {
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
            },
            false,
        );
    }
    let mut finale = Finale::begin(house, Origin::Victory, 0).unwrap();
    for i in 0..160 {
        finale.step(&a.screens, 0).unwrap();
        if i % 20 == 0 {
            pair(&|| p::campaign::finale(a, &finale).unwrap(), false);
        }
    }
    macroquad::prelude::info!("audit screens={}", n);
}
