//! Per-test counters. No packet contents, identities or clock readings escape the run.
use std::{cell::RefCell, time::Instant};

#[derive(Default, Debug)]
pub(crate) struct Profile {
    pub cuts: [u64; 3],
    pub steps: Vec<u64>,
    pub projection_ns: u128,
    pub encode_ns: u128,
    pub apply_ns: u128,
    pub retries: [usize; 3],
    pub copies: [u128; 2],
}
thread_local! {
    static ACTIVE: RefCell<Option<Profile>> = const { RefCell::new(None) };
}
pub(crate) fn start() {
    ACTIVE.set(Some(Profile::default()));
}
pub(crate) fn finish() -> Profile {
    ACTIVE.take().unwrap()
}
pub(crate) fn record(f: impl FnOnce(&mut Profile)) {
    ACTIVE.with_borrow_mut(|p| {
        if let Some(p) = p {
            f(p)
        }
    })
}
pub(crate) fn timer() -> Option<Instant> {
    ACTIVE.with_borrow(|p| p.as_ref().map(|_| Instant::now()))
}
pub(crate) fn elapsed(start: Option<Instant>, f: impl FnOnce(&mut Profile, u128)) {
    if let Some(start) = start {
        let ns = start.elapsed().as_nanos();
        record(|p| f(p, ns))
    }
}
pub(crate) fn cut(id: u64) -> u64 {
    ACTIVE.with_borrow(|p| p.as_ref().unwrap().cuts[id as usize])
}
