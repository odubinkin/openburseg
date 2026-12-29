//! Exercise the same offline order vectors as the browser.
#[path = "../tools/campaign_parity/wire.rs"]
mod wire;

#[test]
fn canonical_order_round_trip() {
    wire::check_orders();
}
