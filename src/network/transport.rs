//! A bounded ordered message queue for each recipient.
use super::{protocol::*, *};
use std::collections::VecDeque;
/// Per-queue maximum of encoded payload bytes.
pub const MAX_OUTPUT: usize = 1 << 20;
/// Maximum queued packet count on an ordered application link.
const MAX_MESSAGES: usize = 2048;
/// Counters for a transport direction.
#[derive(Default, Debug, Clone)]
pub struct Metrics {
    /// Total game payload bytes measured.
    pub payload: u64,
    /// Total bytes including estimated WebSocket framing.
    pub transport: u64,
    /// Largest queued payload size seen.
    pub peak: usize,
}
/// Session totals at the guest protocol boundary. No identifiers or payloads.
#[derive(Default, Debug, Clone)]
pub struct Diagnostics {
    /// Statistics for guest-to-host packets.
    pub up: Metrics,
    /// Statistics for host-to-guest packets.
    pub down: Metrics,
    /// Count of rejected host messages.
    pub rejected: u64,
    /// Manual, missing sequence, integrity failure and forced recovery.
    pub requests: [u64; 4],
    /// Number of completed snapshot installations.
    pub installations: u64,
    /// Duration of the latest successful reconnection in milliseconds.
    pub reconnect_ms: u64,
}
impl Metrics {
    /// Account for one transmitted payload and its WebSocket framing.
    ///
    /// - `masked` whether the sender includes a WebSocket mask.
    /// - `n` encoded payload size in bytes.
    pub fn sent(&mut self, n: usize, masked: bool) {
        self.payload += n as u64;
        self.transport += n as u64
            + if n < 126 {
                2
            } else if n <= 65535 {
                4
            } else {
                10
            }
            + if masked { 4 } else { 0 };
    }
}
/// Bounded FIFO for a recipient's encoded messages.
#[derive(Default)]
pub struct Buffer {
    /// Messages waiting to be removed in insertion order.
    messages: VecDeque<Vec<u8>>,
    /// Number of bytes currently held in the queue.
    bytes: usize,
    /// Counters for the queue's transport direction.
    pub metrics: Metrics,
}
impl Buffer {
    /// Predict whether an additional burst fits without mutating the queue.
    ///
    /// - `bytes` combined payload size.
    /// - `messages` additional packet count.
    ///
    /// Returns true if both budgets allow the entire burst.
    pub(super) fn fits(&self, bytes: usize, messages: usize) -> bool {
        bytes <= MAX_OUTPUT - self.bytes && messages <= MAX_MESSAGES - self.messages.len()
    }
    /// Queue a nonempty payload within the depth and byte limits.
    ///
    /// - `bytes` encoded packet to enqueue.
    ///
    /// Returns success or a queue-limit error.
    pub fn push(&mut self, bytes: Vec<u8>) -> Result<()> {
        if bytes.is_empty() || !self.fits(bytes.len(), 1) {
            return Err(Error::Limit);
        }
        self.bytes += bytes.len();
        self.metrics.peak = self.metrics.peak.max(self.bytes);
        self.messages.push_back(bytes);
        Ok(())
    }
    /// Remove one encoded message and release its occupied byte budget.
    /// Returns the oldest available message.
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        let bytes = self.messages.pop_front()?;
        self.bytes -= bytes.len();
        Some(bytes)
    }
    /// Measure the queued payload.
    /// Returns number of bytes in the queue.
    pub fn size(&self) -> usize {
        self.bytes
    }
}
/// Timestamp-based allowance for incoming packets.
pub struct Rate {
    /// Time of the last allowance update.
    last: u64,
    /// Remaining balance available to incoming packets.
    credit: u64,
}
impl Default for Rate {
    /// Initialize the limiter with a full burst allowance.
    /// Returns the limiter before any packet has arrived.
    fn default() -> Self {
        Self {
            last: 0,
            credit: 128000,
        }
    }
}
impl Rate {
    /// Replenish the allowance and charge one packet.
    ///
    /// - `now` monotonic time in milliseconds.
    ///
    /// Returns whether the packet fits within the current allowance.
    pub fn allow(&mut self, now: u64) -> bool {
        self.credit = self
            .credit
            .saturating_add(now.saturating_sub(self.last).saturating_mul(64))
            .min(128000);
        self.last = now;
        if self.credit < 1000 {
            return false;
        }
        self.credit -= 1000;
        true
    }
}
/// In-memory transport with controlled delivery timing and packet loss.
#[derive(Default)]
pub struct Link {
    /// Pending wire packets and their scheduled delivery times.
    incoming: VecDeque<(u64, Vec<u8>)>,
    /// Total bytes waiting for delivery.
    bytes: usize,
    /// Payload, framing, and queue metrics for this link.
    pub metrics: Metrics,
    /// Whether the link is closed to sends and receives.
    pub closed: bool,
}
impl Link {
    /// Simulate sending a packet through the link.
    ///
    /// - `at` earliest simulated receive time.
    /// - `drop` whether to discard the transmission.
    /// - `duplicate` whether to schedule two copies of the packet.
    /// - `packet` protocol packet to encode.
    ///
    /// Returns success or a connection, encoding, or queue error.
    pub fn send(&mut self, packet: &Packet, at: u64, duplicate: bool, drop: bool) -> Result<()> {
        if self.closed {
            return Err(Error::Unavailable);
        }
        let bytes = packet.encode()?;
        for _ in 0..=u8::from(duplicate) {
            self.metrics
                .sent(bytes.len(), packet.message.sender() == Sender::Guest);
            if drop {
                continue;
            }
            if self.bytes + bytes.len() > MAX_OUTPUT || self.incoming.len() >= MAX_MESSAGES {
                return Err(Error::Limit);
            }
            self.bytes += bytes.len();
            self.metrics.peak = self.metrics.peak.max(self.bytes);
            self.incoming.push_back((at, bytes.clone()))
        }
        Ok(())
    }
    /// Deliver the next due packet through the normal decoder.
    ///
    /// - `now` current simulated receive time.
    /// - `sender` expected sender role.
    ///
    /// Returns a packet if ready, `None` while waiting, or a link or decoding error.
    pub fn receive(&mut self, now: u64, sender: Sender) -> Result<Option<Packet>> {
        if self.closed {
            return Err(Error::Unavailable);
        }
        if self.incoming.front().is_none_or(|(at, _)| *at > now) {
            return Ok(None);
        }
        let (_, bytes) = self.incoming.pop_front().unwrap();
        self.bytes -= bytes.len();
        Packet::parse(&bytes, sender).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturated_route_never_reserves_another_routes_budget() {
        let mut blocked = Buffer::default();
        let mut healthy = Buffer::default();
        for _ in 0..MAX_OUTPUT / MAX_HOST {
            blocked.push(vec![1; MAX_HOST]).unwrap();
            healthy.push(vec![2; MAX_HOST]).unwrap();
            assert_eq!(healthy.pop().unwrap().len(), MAX_HOST);
        }
        assert_eq!(blocked.push(vec![1]), Err(Error::Limit));
        assert_eq!(blocked.metrics.peak, MAX_OUTPUT);
        assert_eq!(healthy.metrics.peak, MAX_HOST);
        let mut rate = Rate::default();
        for _ in 0..128 {
            assert!(rate.allow(10));
        }
        assert!(!rate.allow(10));
        for _ in 0..64 {
            assert!(rate.allow(1010));
        }
        assert!(!rate.allow(1010));
    }
}
