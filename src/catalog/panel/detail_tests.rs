//! Product-card selection and text for generated catalog entries.

use super::*;

#[test]
fn commands_and_upgrade_cards_select_art_independently_of_the_display_values() {
    let mut assets = crate::test_fixtures::assets();
    let building = 4;
    let pending = 12;
    let upgraded = 16;
    let selected_stats = &mut assets.catalog.fields[pending].stats;
    selected_stats.name = "Sandbox unit".into();
    selected_stats.cost = 173;
    selected_stats.max_health = 267;
    assets.production.field_metadata[pending].power = -29;
    assets.production.field_metadata[pending].power_shape = None;
    assets.catalog.buildings[building].stats.cost = 695;
    let resolve = |choice, upgrade| {
        ProductDetail::resolve(
            &assets.catalog,
            &assets.production,
            Family::Field,
            building as u16,
            pending as u16,
            upgrade,
            choice,
        )
    };

    let ordinary = resolve(pending as i16, None).unwrap();
    assert_eq!(ordinary.family, Family::Field);
    assert_eq!(ordinary.picture, pending as u16);
    assert_eq!(ordinary.values, Some([173, -29, 267]));
    assert_eq!(ordinary.power, PowerIndicator::Hidden);
    assert_eq!(&ordinary.bytes[..12], b"Sandbox unit");
    assert_eq!(&ordinary.bytes[12..36], b"     173     -29     267");
    assert_eq!(ordinary.bytes[36], 0);

    for (choice, argument, damage, family, picture) in [
        (-1, -1, false, Family::Building, building),
        (-2, -2, true, Family::Building, building),
        (-4, -2, true, Family::Building, building),
        (-3, -3, false, Family::Field, pending),
        (-5, -3, false, Family::Field, pending),
    ] {
        let command = resolve(choice, None).unwrap();
        assert_eq!((command.argument, command.damage), (argument, damage));
        assert_eq!((command.family, command.picture), (family, picture as u16));
        assert_eq!(command.values, None);
        assert_eq!(command.power, PowerIndicator::Hidden);
        assert_eq!(command.bytes.starts_with(b"Dmg:"), damage);
    }
    assert!(resolve(-6, None).is_none());
    assert!(resolve(31, None).is_none());
    assert!(resolve(27, None).is_none());

    let upgrade = resolve(27, Some(upgraded)).unwrap();
    assert_eq!(upgrade.family, Family::Field);
    assert_eq!(upgrade.picture, upgraded);
    assert_eq!(upgrade.values, Some([347, 0, 0]));
    assert_eq!(upgrade.power, PowerIndicator::Retain);
    assert_eq!(&upgrade.bytes[..12], b"* Upgrade * ");
}
