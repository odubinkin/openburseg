//! Bounded one-shot transfers from the browser.

/// Check a declared length before allocating and discard incomplete copies.
/// - `length` Byte count reported by the browser.
/// - `maximum` Decoder limit in bytes.
/// - `copy` Synchronous operation confirming an exact copy.
/// Returns owned bytes only on success.
pub(crate) fn receive(
    length: usize,
    maximum: usize,
    copy: impl FnOnce(&mut [u8]) -> bool,
) -> Option<Vec<u8>> {
    if !(1..=maximum).contains(&length) {
        return None;
    }
    let mut bytes = vec![0; length];
    copy(&mut bytes).then_some(bytes)
}

#[test]
fn check_limits_before_allocating_and_discard_partial_results() {
    for limit in [
        openburseg::save::MAX_BYTES,
        openburseg::assets::bundle::MAX_BUNDLE_BYTES,
        256 << 20,
    ] {
        for length in [0, limit + 1, usize::MAX] {
            assert!(receive(length, limit, |_| panic!()).is_none());
        }
    }
    assert!(receive(2, 2, |_| false).is_none());
    assert_eq!(
        receive(2, 2, |b| {
            b.copy_from_slice(&[7, 9]);
            true
        }),
        Some(vec![7, 9])
    );
}
