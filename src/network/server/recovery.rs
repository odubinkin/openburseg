//! Recovery admission and physical output capacity have different limits.
use super::*;

/// Predict legacy admission and full enqueue success separately.
///
/// - `out` packets already queued for this connection.
/// - `tail` contiguous retained batches to deliver.
///
/// Returns the legacy byte decision and whether the queue also fits CaughtUp.
fn capacity<'a>(out: &Buffer, tail: impl ExactSizeIterator<Item = &'a Batch>) -> (bool, bool) {
    let count = tail.len();
    let bytes = tail.map(Batch::packet_len).sum::<usize>();
    (
        out.size() + bytes <= 900_000,
        out.fits(bytes + openburseg_relay::GAME_HEADER + 3 * 8, count + 1),
    )
}

impl Server {
    /// Queue the batches that bring the guest up to date.
    ///
    /// - `base` sequence already installed by the guest.
    /// - `game` authority supplying the stream history.
    /// - `id` destination connection ID.
    /// - `now` time used to seal and prune history.
    /// - `seat` seat being synchronized.
    ///
    /// Returns success or an error if history or queue capacity is insufficient.
    pub(super) fn catch_up(
        &mut self,
        id: u64,
        seat: u8,
        base: u64,
        game: &mut Authority,
        now: u64,
    ) -> Result<()> {
        let stream = game.view(seat)?.identity.stream;
        let history = game.stream(seat)?;
        history.seal(now)?;
        let tick = history.sealed_tick();
        let seq = history.sequence();
        let tail = history.retained(base, now)?;
        // Depth failures must still follow send's existing failed-peer path.
        let (admit, _fits) = capacity(&self.peers[&id].out, tail.clone());
        if !admit {
            return Err(Error::Limit);
        }
        for batch in tail.cloned() {
            self.send(id, Message::Events { batch })
        }
        self.send(id, Message::CaughtUp { stream, seq, tick });
        let p = self.peers.get_mut(&id).unwrap();
        p.transfer = None;
        p.retries = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::integration::{exchange, ready_room};

    #[test]
    fn burst_prediction_matches_output_and_retention() {
        let (mut assets, mut server, _, _) = ready_room();
        let mut game = server.prepare(&mut assets, 0).unwrap();
        let mut view = game.view(1).unwrap().clone();
        view.tick += 1;
        view.economy.credits -= 1;
        let history = game.stream(1).unwrap();
        history.observe(&view, &[], 0).unwrap();
        history.seal(0).unwrap();
        let tail = history.tail(0, 29999).unwrap();
        assert_eq!(tail.len(), 1);
        let payload = Packet {
            room: 1,
            match_id: 1,
            message: Message::Events {
                batch: tail[0].clone(),
            },
        }
        .encode()
        .unwrap()
        .len();
        for (total, messages) in [
            // First bracket the complete burst, then the legacy pre-marker threshold.
            (899999 - 43, 20),
            (900000 - 43, 20),
            (900001 - 43, 20),
            (899999, 20),
            (900000, 20),
            (900001, 20),
            (900000, 2047),
            (900000, 2048),
            (900000, 2049),
        ] {
            let peer = server.peers.get_mut(&1).unwrap();
            peer.out = Buffer::default();
            peer.failed = false;
            let mut remaining = total - payload;
            for left in (1..=messages - 2).rev() {
                let n = remaining / left;
                peer.out.push(vec![0; n]).unwrap();
                remaining -= n;
            }
            let (admit, fits) = capacity(&peer.out, tail.iter());
            assert_eq!(admit, total <= 900000);
            assert_eq!(fits, messages <= 2048);
            assert_eq!(server.catch_up(1, 1, 0, &mut game, 29999).is_ok(), admit);
            let peer = &server.peers[&1];
            assert_eq!(peer.failed, admit && !fits);
            assert_eq!(
                peer.out.size(),
                if !admit {
                    total - payload
                } else if fits {
                    total + 43
                } else {
                    total
                }
            );
        }
        assert_eq!(
            game.stream(1).unwrap().tail(0, 30000).unwrap_err(),
            Error::Gap
        );
    }

    #[test]
    fn over_budget_install_retries_but_resume_starts_a_new_transfer() {
        for resume in [false, true] {
            let (mut assets, mut server, mut a, mut b) = ready_room();
            let mut game = server.prepare(&mut assets, 0).unwrap();
            for now in (0..=4000).step_by(20) {
                server.poll(now, Some(&mut game)).unwrap();
                exchange(&mut server, Some(&mut game), &mut a, 1, now);
                exchange(&mut server, Some(&mut game), &mut b, 2, now);
            }
            let route = if resume {
                server.disconnect(1, 4000);
                server.connect(3, 4001).unwrap();
                a.resume(4001).unwrap();
                3
            } else {
                a.request(0).unwrap();
                exchange(&mut server, Some(&mut game), &mut a, 1, 4000);
                for now in [4020, 4040] {
                    server.poll(now, Some(&mut game)).unwrap();
                    while let Some(bytes) = server.pop(1) {
                        a.receive(&bytes, now).unwrap();
                    }
                }
                1
            };
            let bytes = a.pop().unwrap();
            let msg = Packet::parse(&bytes, Sender::Guest).unwrap().message;
            assert!(matches!(
                (resume, msg),
                (true, Message::Resume { retained: true, .. }) | (false, Message::Installed { .. })
            ));
            let peer = server.peers.get_mut(&route).unwrap();
            for _ in 0..15 {
                peer.out.push(vec![0; 60001]).unwrap();
            }
            server
                .receive(route, &bytes, 4050, Some(&mut game))
                .unwrap();
            let peer = &server.peers[&route];
            assert_eq!(peer.retries, u8::from(!resume));
            assert!(peer.transfer.is_some() && !peer.failed && !a.can_order());
        }
    }
}
