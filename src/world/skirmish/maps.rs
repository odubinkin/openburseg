//! Candidate yard origins on rock, with space for power and a row of Quads.
use super::*;

/// Map IDs paired with six candidate yard coordinates each.
pub(crate) const MAPS: &[(u8, [(u8, u8); 6])] = &[
    (
        3,
        [(3, 56), (28, 3), (24, 51), (52, 31), (12, 47), (33, 24)],
    ),
    (
        4,
        [(51, 43), (13, 11), (11, 55), (53, 21), (27, 9), (8, 39)],
    ),
    (5, [(44, 3), (8, 45), (42, 54), (6, 3), (56, 27), (56, 15)]),
    (
        6,
        [(53, 21), (16, 49), (22, 9), (17, 32), (37, 15), (47, 31)],
    ),
    (
        7,
        [(48, 56), (11, 19), (49, 16), (23, 48), (3, 36), (37, 8)],
    ),
    (8, [(56, 3), (3, 46), (51, 48), (9, 3), (27, 53), (18, 40)]),
    (9, [(3, 3), (33, 56), (56, 11), (34, 31), (20, 7), (44, 46)]),
    (12, [(43, 56), (18, 4), (5, 40), (56, 7), (56, 44), (4, 15)]),
    (
        13,
        [(56, 3), (32, 56), (5, 31), (39, 11), (50, 13), (26, 36)],
    ),
    (
        14,
        [(56, 50), (22, 3), (7, 54), (35, 5), (10, 42), (55, 38)],
    ),
    (
        15,
        [(50, 3), (18, 50), (56, 37), (13, 12), (36, 56), (56, 17)],
    ),
    (
        16,
        [(3, 17), (42, 56), (56, 17), (24, 35), (35, 6), (3, 38)],
    ),
    (17, [(8, 56), (36, 3), (46, 41), (7, 28), (15, 8), (26, 55)]),
    (18, [(3, 3), (47, 56), (3, 51), (48, 9), (53, 33), (40, 42)]),
    (
        21,
        [(3, 12), (29, 56), (55, 4), (50, 17), (40, 56), (13, 11)],
    ),
    (
        22,
        [(43, 9), (9, 40), (52, 50), (21, 7), (40, 19), (40, 52)],
    ),
    (
        23,
        [(9, 16), (43, 52), (28, 14), (27, 52), (54, 26), (6, 40)],
    ),
    (
        24,
        [(17, 3), (17, 56), (56, 20), (35, 36), (3, 23), (30, 56)],
    ),
    (
        25,
        [(3, 8), (56, 36), (19, 46), (33, 14), (55, 14), (5, 23)],
    ),
    (
        26,
        [(55, 55), (12, 3), (56, 10), (10, 48), (34, 37), (18, 37)],
    ),
    (
        27,
        [(56, 56), (28, 3), (5, 49), (26, 29), (35, 56), (43, 7)],
    ),
];

/// Check the minimum distance between yard origins.
/// - `a` First origin.
/// - `b` Second origin.
/// Returns whether the origins are at least 30 cells apart.
fn separated(a: Cell, b: Cell) -> bool {
    let dx = i32::from(a.x) - i32::from(b.x);
    let dy = i32::from(a.y) - i32::from(b.y);
    dx * dx + dy * dy >= 30 * 30
}

impl Preset {
    /// Enumerate ordered lineups so each seat can draw any eligible origin.
    /// - `players` Number of seats, either two or three.
    /// Returns valid start indices in seat order, padded with zero for two seats.
    fn lineups(&self, players: usize) -> Vec<[usize; 3]> {
        let mut choices = Vec::new();
        for (i, &(a, _)) in self.starts.iter().enumerate() {
            for (j, &(b, _)) in self.starts.iter().enumerate() {
                if !separated(a, b) {
                    continue;
                }
                if players == 2 {
                    choices.push([i, j, 0]);
                    continue;
                }
                for (k, &(c, _)) in self.starts.iter().enumerate() {
                    if separated(a, c) && separated(b, c) {
                        choices.push([i, j, k]);
                    }
                }
            }
        }
        choices
    }

    /// Keep only the selected starting positions in seat order.
    /// - `players` Number of seats to assign.
    /// - `seed` Little-endian draw used to select a lineup.
    /// Returns an error if no lineup meets the separation requirement.
    pub(super) fn draw(&mut self, players: usize, seed: [u8; 3]) -> Result<()> {
        let choices = self.lineups(players);
        if choices.is_empty() {
            return Err(invalid("no separated starts"));
        }
        let roll = u32::from_le_bytes([seed[0], seed[1], seed[2], 0]) as usize;
        self.starts = choices[roll % choices.len()][..players]
            .iter()
            .map(|&i| self.starts[i])
            .collect();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn stock_multiplayer_lineups() {
        let mut assets = GameAssets::load("assets").unwrap();
        let full: Vec<_> = assets
            .battlefield
            .maps
            .iter()
            .enumerate()
            .filter(|(_, t)| t.side == 64)
            .map(|(i, _)| i as u8 + 1)
            .collect();
        assert_eq!(full, MAPS.iter().map(|m| m.0).collect::<Vec<_>>());
        for map_id in full {
            let pool = Preset::authored(&assets, map_id).unwrap();
            for players in [2, 3] {
                let choices = pool.lineups(players);
                assert!(choices.len() > players);
                for (roll, indices) in choices.iter().enumerate() {
                    let mut room = crate::world::network_tests::room(
                        [0, 1, if players == 2 { EMPTY } else { 2 }],
                        EMPTY,
                    );
                    room.map_id = map_id;
                    let host = Host::new(&mut assets, room, [roll as u8, 0, 0])
                        .unwrap_or_else(|e| panic!("map {map_id} {indices:?}: {e:?}"));
                    let yards: Vec<_> = host.world().buildings().iter().collect();
                    for (i, b) in yards.iter().enumerate() {
                        assert_eq!(b.origin, pool.starts[indices[i]].0);
                        assert!(yards[..i]
                            .iter()
                            .all(|other| separated(other.origin, b.origin)));
                    }
                }
            }
        }
    }
}
