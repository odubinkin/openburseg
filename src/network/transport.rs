//! A bounded ordered message queue for each recipient.
use super::{protocol::*, *};
use std::collections::VecDeque;
pub const MAX_OUTPUT: usize = 1 << 20;
#[derive(Default, Debug, Clone)]
pub struct Metrics {
    pub payload: u64,
    pub transport: u64,
    pub peak: usize,
}
/// Session totals at the guest protocol boundary. No identifiers or payloads.
#[derive(Default, Debug, Clone)]
pub struct Diagnostics {
    pub up: Metrics,
    pub down: Metrics,
    pub rejected: u64,
    /// Manual, missing sequence, integrity failure and forced recovery.
    pub requests: [u64; 4],
    pub installations: u64,
    pub reconnect_ms: u64,
}
impl Metrics {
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
#[derive(Default)]
pub struct Buffer {
    messages: VecDeque<Vec<u8>>,
    bytes: usize,
    pub metrics: Metrics,
}
impl Buffer {
    pub fn push(&mut self, bytes: Vec<u8>) -> Result<()> {
        if bytes.is_empty() || self.messages.len() >= 2048 || self.bytes + bytes.len() > MAX_OUTPUT
        {
            return Err(Error::Limit);
        }
        self.bytes += bytes.len();
        self.metrics.peak = self.metrics.peak.max(self.bytes);
        self.messages.push_back(bytes);
        Ok(())
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        let bytes = self.messages.pop_front()?;
        self.bytes -= bytes.len();
        Some(bytes)
    }
    pub fn size(&self) -> usize {
        self.bytes
    }
}
pub struct Rate {
    last: u64,
    credit: u64,
}
impl Default for Rate {
    fn default() -> Self {
        Self {
            last: 0,
            credit: 128000,
        }
    }
}
impl Rate {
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
#[derive(Default)]
pub struct Link {
    incoming: VecDeque<(u64, Vec<u8>)>,
    bytes: usize,
    pub metrics: Metrics,
    pub closed: bool,
}
impl Link {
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
            if self.bytes + bytes.len() > MAX_OUTPUT || self.incoming.len() >= 2048 {
                return Err(Error::Limit);
            }
            self.bytes += bytes.len();
            self.metrics.peak = self.metrics.peak.max(self.bytes);
            self.incoming.push_back((at, bytes.clone()))
        }
        Ok(())
    }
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
