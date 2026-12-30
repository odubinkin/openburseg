//! Bounded ALSA write policy, shared with scripted device tests.
use super::*;

/// Submit interleaved stereo frames until complete or cancelled.
/// - `samples` One fixed mixer block.
/// - `running` Worker cancellation flag.
/// - `write` Returns frames consumed or a negative ALSA error.
/// - `wait` Waits for space with a bounded timeout.
/// - `prepare` Reinitializes an underrun or suspended stream.
/// Returns the operation and negative driver status on failure.
pub(super) fn submit(
    samples: &[i16; SAMPLES],
    running: &AtomicBool,
    mut write: impl FnMut(&[i16]) -> i64,
    mut wait: impl FnMut() -> i32,
    mut prepare: impl FnMut() -> i32,
) -> Result<(), (&'static str, i32)> {
    let mut remaining = &samples[..];
    while !remaining.is_empty() && running.load(Ordering::Acquire) {
        let status = match write(remaining) {
            n if n > 0 => {
                remaining = &remaining[n as usize * 2..];
                continue;
            }
            0 | -11 => wait(),
            error => error as i32,
        };
        match status {
            -4 | -11 | 0.. => {}
            -32 | -86 => {
                let result = prepare();
                if result < 0 {
                    return Err(("recover", result));
                }
            }
            error => return Err(("write", error)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_keep_stereo_offsets_and_recover() {
        let samples = std::array::from_fn(|i| if i % 2 == 0 { i as i16 } else { -(i as i16) });
        let mut writes = [2, 0, -11, -4, -32, -86, 478].into_iter();
        let mut waits = [-4, -11].into_iter();
        let mut recoveries = 0;
        let mut offsets = Vec::new();
        submit(
            &samples,
            &AtomicBool::new(true),
            |s| {
                offsets.push((s[0], s[1], s.len()));
                writes.next().unwrap()
            },
            || waits.next().unwrap(),
            || {
                recoveries += 1;
                0
            },
        )
        .unwrap();
        assert_eq!(offsets[0], (0, -1, 960));
        assert_eq!(offsets[1..], [(4, -5, 956); 6]);
        assert_eq!(recoveries, 2);
        assert_eq!(waits.next(), None);
    }

    #[test]
    fn cancellation_and_failure_end_retries() {
        let running = AtomicBool::new(true);
        let block = [0; SAMPLES];
        assert_eq!(
            submit(&block, &running, |_| -32, || panic!(), || -5),
            Err(("recover", -5))
        );
        assert_eq!(
            submit(&block, &running, |_| 0, || -5, || panic!()),
            Err(("write", -5))
        );
        submit(
            &block,
            &running,
            |_| -11,
            || {
                assert!(running.swap(false, Ordering::Release));
                0
            },
            || panic!(),
        )
        .unwrap();
    }
}
