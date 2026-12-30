//! Bounded decisions on the same observation as a human. Never borrows a World.
use super::{
    orders::{Intent, Order},
    *,
};
use crate::world::scripts::GameRandom;

/// Deterministic opponent that acts on one seat's projected view.
pub(super) struct Bot {
    /// Random state used to make decisions reproducible.
    random: GameRandom,
    /// Progress through placement attempts.
    placement: usize,
    /// Cursor used to vary scouting targets.
    scout: u16,
}
impl Bot {
    /// Initialize the bot's decision state.
    ///
    /// - `seed` bytes used to seed the bot's random state.
    ///
    /// Returns the bot before its first decision.
    pub fn new(seed: [u8; 3]) -> Self {
        Self {
            random: GameRandom::new(seed),
            placement: 0,
            scout: 0,
        }
    }
    /// Choose orders from the visible state at a decision tick.
    ///
    /// - `next` next order ID available to the bot.
    /// - `v` current fog-filtered view of the bot's seat.
    ///
    /// Returns commands in order ID sequence, possibly empty.
    pub fn decide(&mut self, v: &PlayerWorldView, next: u64) -> Vec<Order> {
        if v.status.ending.is_some()
            || v.defeated()
            || v.status.winner.is_some()
            || v.tick == 0
            || !v.tick.is_multiple_of(25)
        {
            return Vec::new();
        }
        let mut result = Vec::new();
        let own = |e: &Entity| e.owner == v.house() && e.health != 0;
        let cell = |e: &Entity| {
            e.pose.as_ref().map(|p| {
                let (x, y) = p.sample(v.tick);
                (y.div_euclid(256).clamp(1, 62) * 64 + x.div_euclid(256).clamp(1, 62)) as u16
            })
        };
        let has = |kind: u8, model: u16| {
            v.entities
                .iter()
                .any(|(h, e)| h.kind == kind && own(e) && e.model == model)
        };
        let mut issue = |subjects: Vec<Handle>, intent: Intent| {
            if result.len() < 4 {
                result.push(Order {
                    match_id: v.identity.match_id,
                    id: next + result.len() as u64,
                    subjects,
                    intent,
                })
            }
        };
        let mut soldiers = Vec::new();

        let mut home = 0;
        for (&h, e) in &v.entities {
            if !own(e) {
                continue;
            }
            if h.kind == UNIT && e.pose.is_some() && (2..16).contains(&e.model) {
                soldiers.push(h)
            }
            if h.kind == BUILDING && e.model == 8 {
                home = cell(e).unwrap_or_default()
            }
        }
        let enemy = v
            .entities
            .iter()
            .filter_map(|(&h, e)| {
                if own(e)
                    || e.transported
                    || (v.house() == crate::mission::House::Atreides as u8
                        && e.owner == crate::mission::House::Fremen as u8)
                    || e.health == 0
                    || !(h.kind == BUILDING || (h.kind == UNIT && e.model < 18))
                {
                    return None;
                }
                Some((distance(home, cell(e)?), h))
            })
            .min()
            .map(|(_, h)| h);
        // Reserve one slot for defence even when every factory is idle.
        soldiers.truncate(128);
        if !soldiers.is_empty() {
            if let Some(target) = enemy {
                issue(soldiers.clone(), Intent::Attack(target));
            }
        }
        let spice = v
            .cells
            .iter()
            .filter(|(_, t)| t.spice)
            .min_by_key(|(&c, _)| distance(c, home))
            .map(|(&c, _)| c);
        for (&h, e) in &v.entities {
            if !own(e) {
                continue;
            }
            if h.kind == UNIT && e.model == 16 && !e.transported && e.pose.is_some() {
                if e.cargo == Some(100) {
                    issue(vec![h], Intent::Return)
                } else if let Some(c) = spice {
                    if v.tick % 150 == 25 {
                        issue(vec![h], Intent::Harvest(c))
                    }
                } else if v.tick % 250 == 25 {
                    // Explore the nearest unseen patch beyond the base.
                    let here = cell(e).unwrap();
                    if let Some(c) = (65u16..4031)
                        .filter(|c| (1..63).contains(&(c % 64)) && !v.cells.contains_key(c))
                        .min_by_key(|&c| distance(c, here) + distance(c, home))
                    {
                        issue(vec![h], Intent::Move(c))
                    }
                }
            }
            let Some(f) = &e.facility else { continue };
            if let Some(p) = &f.production {
                if p.structure && p.remaining == 0 {
                    let origin = cell(e).unwrap_or_default();
                    for _ in 0..16 {
                        let i = self.placement % 169;
                        self.placement += 1;
                        let (x, y) = (
                            (origin % 64) as i32 + (i % 13) as i32 - 6,
                            (origin / 64) as i32 + (i / 13) as i32 - 6,
                        );
                        if !(1..61).contains(&x) || !(1..61).contains(&y) {
                            continue;
                        }
                        let c = (x + y * 64) as u16;
                        if v.visible(c) && !v.entities.values().any(|e| cell(e) == Some(c)) {
                            issue(vec![h], Intent::Place(c));
                            break;
                        }
                    }
                }
                continue;
            }
            if v.economy.credits <= 0 {
                continue;
            }
            let choices: &[u8] = match e.model {
                8 if v.economy.power < v.economy.usage || !has(BUILDING, 9) => &[9],
                8 if !has(BUILDING, 12) => &[12],
                8 if !has(BUILDING, 3) && !has(BUILDING, 4) => &[3, 7, 10],
                8 if !has(BUILDING, 4) && !has(BUILDING, 18) => &[4, 18],
                8 if !has(BUILDING, 4) => &[4],
                4 if !has(UNIT, 16) => &[16],
                3 | 4 | 7 | 10 => &[9, 13, 14, 15, 2, 3, 5],
                _ => &[],
            };
            if let Some(&product) = choices.iter().find(|&&k| f.products & (1 << k) != 0) {
                issue(vec![h], Intent::Produce(product))
            } else if !choices.is_empty() && f.upgradable {
                issue(vec![h], Intent::Upgrade)
            }
        }
        if !soldiers.is_empty() && enemy.is_none() {
            if v.tick % 250 == 25 || self.scout == 0 {
                self.scout =
                    u16::from(self.random.range(3, 60)) + 64 * u16::from(self.random.range(3, 60));
                issue(soldiers, Intent::Move(self.scout))
            }
        }
        result
    }
}
/// Measure grid distance between two map cells.
///
/// - `a` first cell encoded as a row-major tile index.
/// - `b` second cell encoded as a row-major tile index.
///
/// Returns their Manhattan distance in tiles.
fn distance(a: u16, b: u16) -> u16 {
    (a % 64).abs_diff(b % 64) + (a / 64).abs_diff(b / 64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::lobby::*;
    #[test]
    fn only_detected_contacts_affect_orders() {
        let mut assets = crate::test_fixtures::assets();
        let state = RoomState {
            revision: 1,
            match_id: 9,
            phase: LOADING,
            occupied: 7,
            houses: [0, 1, 2],
            bot: 2,
            ready: 3,
            credits: 2000,
            fast: false,
            map_id: 18,
        };
        let game = Authority::prepare(&mut assets, 9, state, [1; 32], [1, 2, 3]).unwrap();
        let mut view = game.view(2).unwrap().clone();
        let harvester = *view.entities.keys().find(|h| h.kind == UNIT).unwrap();
        view.entities.get_mut(&harvester).unwrap().model = 16;
        let mut soldier = view.entities[&harvester].clone();
        soldier.model = 9;
        soldier.cargo = None;
        view.entities.insert(
            Handle {
                kind: UNIT,
                serial: 100,
            },
            soldier.clone(),
        );
        let mut bot = Bot::new([1, 2, 3]);
        view.tick = 24;
        assert!(bot.decide(&view, 1).is_empty());
        view.tick = 25;
        let explore = Bot::new([1, 2, 3]).decide(&view, 1);
        assert!(explore
            .iter()
            .any(|o| o.subjects == [harvester] && matches!(o.intent, Intent::Move(_))));
        view.cells.values_mut().next().unwrap().spice = true;
        let first = bot.decide(&view, 1);
        assert!(first.len() <= 4);
        assert!(first.iter().any(|c| matches!(c.intent, Intent::Harvest(_))));
        assert!(first.iter().any(|c| matches!(c.intent, Intent::Move(_))));
        assert!(first.iter().any(|c| matches!(c.intent, Intent::Produce(9))));
        let target = Handle {
            kind: UNIT,
            serial: 101,
        };
        soldier.owner = 0;
        view.entities.insert(target, soldier);
        view.tick = 50;
        let next = bot.decide(&view, 4);
        assert!(next.iter().any(|c| c.intent == Intent::Attack(target)));
        view.entities.remove(&target);
        view.tick = 75;
        assert!(!bot
            .decide(&view, 8)
            .iter()
            .any(|c| matches!(c.intent, Intent::Attack(_))));
        view.status.eliminated = 4;
        view.tick = 100;
        assert!(bot.decide(&view, 9).is_empty());
    }
}
