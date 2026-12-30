//! Repeat refinery placement and retention after rejection.
#[test]
fn paired_refinery() {
    use crate::{presentation::live::Camera, save::Save};
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let refinery = BuildingKind::from_id(12).unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([57, 81, 209]);
    let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    for index in 1..=2 {
        world.houses[OWNER.id()].credits = 10000;
        assert!(world
            .request_production(&assets, yard, Product::Structure(refinery), &mut random)
            .unwrap());
        world.buildings[yard.0]
            .construction
            .production
            .as_mut()
            .unwrap()
            .remaining = 0;
        let site = (0..4096)
            .map(|i| Cell {
                x: (i % 64) as u8,
                y: (i / 64) as u8,
            })
            .find(|&cell| world.placement(&assets, OWNER, refinery, cell).valid)
            .unwrap();
        let mut control = Control {
            selection: Some(Selection::Building(yard)),
            retained_building: Some(yard),
            ..Control::default()
        };
        let mut place = |cell| {
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(cell),
                viewport,
                true,
            )
        };
        assert_eq!(place(POWER), Ok(InputResult::Rejected));
        assert!(control.ready_placement(&world).is_some());
        let start = world.units().len();
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(site),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        let id = world.map.at(site).building.unwrap();
        let cargo = world
            .units()
            .iter()
            .skip(start)
            .find(|u| u.kind.id() == 16)
            .unwrap();
        assert_eq!(cargo.owner, OWNER);
        assert_eq!(cargo.home, Some(Target::Building(id)));
        let mut bytes = Vec::new();
        world.write(&mut bytes);
        bytes.extend(format!("{random:?} {:?}", world.sound_cues).as_bytes());
        std::fs::write(output.join(format!("yard-{index}")), bytes).unwrap();
    }
}
