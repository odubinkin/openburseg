//! Chromium driver built only in the disposable comparison trees.
#![deny(
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks
)]
use openburseg::{
    assets::{bundle, GameAssets},
    world::scheduler::scenario::Scenario,
};
use std::cell::RefCell;

/// One isolated build and its current observation.
#[derive(Default)]
struct Trial {
    /// Shared input and output bytes.
    buffer: Vec<u8>,
    /// Resources for this trial.
    assets: Option<GameAssets>,
    /// Current mission.
    scenario: Option<Scenario>,
}
thread_local! { static TRIAL: RefCell<Trial> = RefCell::default(); }

/// Access the current exchange buffer.
/// - `size` Requested length or zero to read.
/// Returns the address in WebAssembly memory.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn buffer(size: usize) -> *mut u8 {
    TRIAL.with(|trial| {
        let mut t = trial.borrow_mut();
        if size > 0 {
            t.buffer.resize(size, 0);
        }
        t.buffer.as_mut_ptr()
    })
}

/// Initialize mission resources.
/// - `stock` Decode a local bundle when true.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn load(stock: bool) {
    TRIAL.with(|trial| {
        let mut t = trial.borrow_mut();
        t.assets = Some(if stock {
            GameAssets::load_from(&bundle::decode(&t.buffer).unwrap()).unwrap()
        } else {
            openburseg::authored_host_assets()
        });
    });
}

/// Observe one gameplay tick.
/// - `mission` Fixture zero or stock mission number.
/// - `tick` Sequential clock value.
/// Returns the byte count for this observation.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn step(mission: usize, tick: u32) -> usize {
    TRIAL.with(|trial| {
        let mut t = trial.borrow_mut();
        let Trial {
            assets,
            scenario,
            buffer,
        } = &mut *t;
        let assets = assets.as_ref().unwrap();
        if tick == 1 {
            *scenario = Some(Scenario::paired_entry(assets, mission));
        }
        *buffer = scenario
            .as_mut()
            .unwrap()
            .paired_step(assets, tick as u64, mission != 0);
        buffer.len()
    })
}
