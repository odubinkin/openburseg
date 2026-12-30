//! Exercise host teardown between two loads of the same campaign snapshot.
/// Run a short three-seat match to a terminal result.
/// - `assets` The very same resources used to reload the campaign.
pub(super) fn parity_match(assets: &mut GameAssets) {
    let mut host = Host::new(assets, room([1, 0, 2], 2), [6; 3]).unwrap();
    for _ in 0..24 {
        assert!(host.step().unwrap());
    }
    host.surrender(1);
    host.surrender(2);
    host.step().unwrap();
    assert_eq!(host.status().winner, Some(0));
    assert!(!host.step().unwrap());
}
