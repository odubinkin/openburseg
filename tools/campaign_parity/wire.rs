//! Exercise gameplay packets in native and browser builds without a connection.
#![deny(
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks
)]
use openburseg::network::{
    orders::{Intent, Order},
    protocol::{Message, Packet, Sender},
    Handle, BUILDING, UNIT,
};

/// Check canonical encoding, selection order, and strict admission.
#[allow(unsafe_code, reason = "Unique loader export")]
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn check_orders() {
    let building = Handle {
        kind: BUILDING,
        serial: 7,
    };
    let a = Handle {
        kind: UNIT,
        serial: 3,
    };
    let b = Handle {
        kind: UNIT,
        serial: 5,
    };
    for (subjects, intent) in [
        (vec![building], Intent::Repeat(12)),
        (vec![b, a], Intent::OwnBuilding(100, building)),
        (vec![b, a], Intent::Move(60)),
    ] {
        let packet = Packet {
            room: 3,
            match_id: 9,
            message: Message::Submit {
                order: Order {
                    match_id: 9,
                    id: 1,
                    subjects,
                    intent,
                },
            },
        };
        let mut bytes = packet.encode().unwrap();
        assert!(Packet::parse(&bytes, Sender::Guest).unwrap() == packet);
        let end = bytes.len();
        if bytes[end - 2..] == [1, 0] {
            // Two five-byte handles precede the two selection indices.
            assert_eq!(bytes[end - 11], 3);
            assert_eq!(bytes[end - 6], 5);
            for index in [0, 2, 255] {
                bytes[end - 2] = index;
                assert!(Packet::parse(&bytes, Sender::Guest).is_err());
            }
            bytes[end - 2] = 1;
            for serial in [3, 1] {
                bytes[end - 6] = serial;
                assert!(Packet::parse(&bytes, Sender::Guest).is_err());
            }
        }
        let mut old = packet.encode().unwrap();
        old[0] = 1;
        assert!(Packet::parse(&old, Sender::Guest).is_err());
    }
}
