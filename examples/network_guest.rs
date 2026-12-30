//! Data-free Chromium integration driver. Uses the production WebSocket bridge.
#![deny(
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks
)]
#![cfg(target_arch = "wasm32")]
#[allow(dead_code)]
#[path = "../src/bin/multiplayer/browser.rs"]
mod browser;
use openburseg::network::{
    client::Client, lobby::*, orders::Intent, protocol::*, replay::Replay, *,
};
use std::cell::RefCell;

/// State of the browser multiplayer integration trial.
struct Trial {
    /// Buffer through which JavaScript supplies the relay URL and room code.
    address: [u8; 512],
    /// Number of initialized bytes in the address buffer.
    length: usize,
    /// Client and transport for the current connection.
    session: Option<(Client, browser::GuestSocket)>,
    /// Progress through the scripted trial.
    stage: u8,
    /// Verified download windows retained for the crossplay assertion.
    download: Vec<u8>,
}
thread_local! {
    static TRIAL:RefCell<Trial>=const {RefCell::new(Trial{address:[0;512],length:0,session:None,stage:0,download:Vec::new()})};
}
/// Expose the connection input buffer to the JavaScript driver.
/// Returns a pointer to the writable address buffer.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn address() -> *mut u8 {
    TRIAL.with(|t| t.borrow_mut().address.as_mut_ptr())
}
/// Start the trial with the relay URL and invitation supplied by the driver.
///
/// - `n` the byte length of the newline-separated URL and room code in the address buffer.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn start(n: usize) {
    let p = Packet {
        room: 1 << 40,
        match_id: 1 << 48,
        message: Message::Join { revision: 1 << 56 },
    };
    assert!(Packet::parse(&p.encode().unwrap(), Sender::Guest).unwrap() == p);
    TRIAL.with(|t| {
        let mut t = t.borrow_mut();
        t.length = n;
        let (url, code) = std::str::from_utf8(&t.address[..n])
            .unwrap()
            .split_once('\n')
            .unwrap();
        let guest = Client::new(&openburseg::authored_host_assets(), "Browser".into(), 0).unwrap();
        let socket = browser::GuestSocket::online(url, code, false).unwrap();
        t.session = Some((guest, socket));
    });
}
/// Advance the trial and exchange pending multiplayer messages.
///
/// - `now` elapsed trial time in milliseconds.
///
/// Returns the current progress code, the completion code, or a transport error code.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn advance(now: u32) -> u32 {
    TRIAL.with(|t| {
        let mut t = t.borrow_mut();
        let Trial {
            session,
            download,
            stage,
            address,
            length,
        } = &mut *t;
        let (guest, socket) = session.as_mut().unwrap();
        if *stage == 4 && now > 15000 {
            let (url, code) = std::str::from_utf8(&address[..*length])
                .unwrap()
                .split_once('\n')
                .unwrap();
            guest.resume(now.into()).unwrap();
            *socket = browser::GuestSocket::online(url, code, true).unwrap();
            *stage = 7;
        }
        if let Err(e) = socket.pump(guest, now.into()) {
            return 100 + 10 * u32::from(*stage) + e as u32;
        }
        if guest.seat == EMPTY {
            return 0;
        }
        let seat = guest.seat;
        assert!(matches!(seat, 1 | 2));
        let state = guest.state.as_ref().unwrap();
        match *stage {
            0 if state.occupied == (1 << (seat + 1)) - 1 && state.phase == OPEN => {
                guest.choose(seat).unwrap();
                *stage = 1
            }
            1 if state.houses[seat as usize] == seat && state.phase == OPEN => {
                guest.ready(true).unwrap();
                *stage = 2
            }
            2 if guest.can_order() => {
                let h = *guest
                    .replica
                    .view()
                    .unwrap()
                    .entities
                    .keys()
                    .find(|h| h.kind == UNIT)
                    .unwrap();
                guest.order(vec![h], Intent::Move(130)).unwrap();
                *stage = 3
            }
            3 if guest.pending.is_empty()
                && guest.replica.view().unwrap().economy.finalized < 8 =>
            {
                *stage = 2
            }
            3 if guest.pending.is_empty() => {
                guest.request(0).unwrap();
                *stage = 8
            }
            8 if guest.can_order() => *stage = 4,
            7 if guest.can_order() => {
                guest.order(vec![], Intent::Surrender).unwrap();
                *stage = 5
            }
            5 if guest.phase() == RESULTS => {
                assert!(guest.replay.is_none());
                guest.fetch_replay().unwrap();
                *stage = 9;
            }
            9 => {
                guest
                    .flush_replay(|offset, bytes, _| {
                        assert_eq!(offset, download.len());
                        download.extend_from_slice(bytes);
                        Ok(true)
                    })
                    .unwrap();
                if guest.replay.is_none() {
                    return 5;
                }
                let replay = Replay::parse(download).unwrap();
                assert_eq!(replay.result(), Some(0));
                assert_eq!(replay.player().unwrap().view().cells.len(), 4096);
                return 6;
            }
            _ => (),
        }
        if *stage == 8 {
            3
        } else {
            u32::from((*stage).min(5))
        }
    })
}
