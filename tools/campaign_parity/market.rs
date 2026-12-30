//! Starport admission and feedback matrix.
#[test]
fn paired_market() {
    use crate::world::construction::status::Restriction;
    let (assets, mut base, port, _) = fixture(crate::test_fixtures::assets());
    let mut seed = GameRandom::new([88, 214, 35]);
    base.open_starport(&assets, port, &mut seed).unwrap();
    let kind = FieldKind::from_id(9).unwrap();
    assert!(base.starport.row(9).unwrap().stock > 0);
    for mask in 0..8 {
        let (restricted, present, flight) = (mask & 4 != 0, mask & 2 != 0, mask & 1 != 0);
        let mut w = base.clone();
        let mut rng = seed;
        w.buildings[port.0].construction.restriction =
            restricted.then_some(Restriction::OwnerQuota);
        w.starport.frigate = flight.then_some(UnitId(0));
        if !present {
            w.starport.rows.retain(|row| row.kind != kind);
        }
        w.sound_cues.clear();
        let before = w.clone();
        let accepted = w.starport_purchase(&assets, port, kind, &mut rng).unwrap();
        assert_eq!(accepted, mask == 2);
        if !accepted {
            assert_eq!(rng, seed);
            assert_eq!(w.starport, before.starport);
            assert_eq!(w.houses, before.houses);
        }
        let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
        use crate::save::Save;
        let mut state = Vec::new();
        let cues = std::mem::take(&mut w.sound_cues);
        w.write(&mut state);
        rng.write(&mut state);
        accepted.write(&mut state);
        std::fs::write(output.join(format!("market-{mask}")), state).unwrap();
        std::fs::write(output.join(format!("cue-{mask}")), format!("{cues:?}")).unwrap();
    }
}
