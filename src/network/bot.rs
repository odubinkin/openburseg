//! Bounded decisions on the same observation as a human. Never borrows a World.
use super::{
    orders::{Intent, Order},
    *,
};
use crate::world::scripts::GameRandom;

pub(super) struct Bot {
    random: GameRandom,
    placement: usize,
    scout: u16,
}
impl Bot {
    pub fn new(seed: [u8; 3]) -> Self {
        Self {
            random: GameRandom::new(seed),
            placement: 0,
            scout: 0,
        }
    }
    pub fn decide(&mut self, v: &PlayerWorldView, next: u64) -> Vec<Order> {
        if v.defeated() || v.status.winner.is_some() || v.tick == 0 || !v.tick.is_multiple_of(25) {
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
        let mut enemy = None;
        let mut home = 0;
        for (&h, e) in &v.entities {
            if !own(e) {
                if e.health != 0 && (h.kind == BUILDING || (h.kind == UNIT && e.model < 18)) {
                    enemy.get_or_insert(h);
                }
                continue;
            }
            if h.kind == UNIT && e.pose.is_some() && (2..16).contains(&e.model) {
                soldiers.push(h)
            }
            if h.kind == BUILDING && e.model == 8 {
                home = cell(e).unwrap_or_default()
            }
        }
        let spice = v
            .cells
            .iter()
            .filter(|(_, t)| matches!(t.ground,81..=88|176..=207))
            .min_by_key(|(&c, _)| distance(c, home))
            .map(|(&c, _)| c);
        for (&h, e) in &v.entities {
            if !own(e) {
                continue;
            }
            if h.kind == UNIT && e.model == 16 && e.pose.is_some() {
                if e.cargo == Some(100) {
                    issue(vec![h], Intent::Return)
                } else if let Some(c) = spice {
                    if cell(e) != Some(c) && v.tick % 150 == 25 {
                        issue(vec![h], Intent::Harvest(c))
                    }
                } else if v.tick % 250 == 25 {
                    issue(vec![h], Intent::Harvest(cell(e).unwrap()))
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
                8 if !has(BUILDING, 4) => &[4, 18, 6],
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
        soldiers.truncate(128);
        if !soldiers.is_empty() {
            if let Some(target) = enemy {
                issue(soldiers, Intent::Attack(target))
            } else if v.tick % 250 == 25 || self.scout == 0 {
                self.scout =
                    u16::from(self.random.range(3, 60)) + 64 * u16::from(self.random.range(3, 60));
                issue(soldiers, Intent::Move(self.scout))
            }
        }
        result
    }
}
fn distance(a: u16, b: u16) -> u16 {
    (a % 64).abs_diff(b % 64) + (a / 64).abs_diff(b / 64)
}
