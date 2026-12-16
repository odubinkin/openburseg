//! Authored coordinates and movement rules for synthetic gameplay fixtures.

use super::{validation::yard_offset, *};

impl Geometry {
    /// Construct integer geometry tables from authored formulas.
    ///
    /// Returns the fixture geometry tables.
    pub(crate) fn synthetic() -> Self {
        let directions = Direction::ALL.map(Direction::axis_steps);
        let quadrants: [(u16, u8); 4] = std::array::from_fn(|index| {
            let vertical = if index & 2 == 0 {
                Direction::South
            } else {
                Direction::North
            };
            let horizontal = if index & 1 == 0 {
                Direction::East
            } else {
                Direction::West
            };
            // With increasing offset, the bearing rotates from the vertical
            // axis towards the horizontal axis of the same quadrant.
            let clockwise = vertical.turn(2) == horizontal;
            let base = if clockwise { vertical } else { horizontal };
            (u16::from(base.heading().units()), u8::from(clockwise))
        });
        // Use an authored integer curve that gives more resolution near a
        // cardinal axis and leaves exact diagonals at the end of the search.
        let thresholds = std::array::from_fn(|i| 9_600 / (i as u32 + 1) - 37);
        let quadrant_angles = quadrants.map(|(angle, _)| angle);
        let quadrant_mirror = quadrants.map(|(_, mirror)| mirror);
        let cell_angles = std::array::from_fn(|i| {
            let x = if i & 4 == 0 { 1 } else { -1 };
            let y = if i & 8 == 0 { 1 } else { -1 };
            let step = match i & 3 {
                1 => (x, 0),
                2 => (0, y),
                _ => (x, y),
            };
            let index = directions.iter().position(|&axes| axes == step).unwrap();
            u16::from(Direction::ALL[index].heading().units())
        });
        let adjacent = directions.map(|(x, y)| Displacement {
            x: i32::from(x) * CELL_SIZE,
            y: i32::from(y) * CELL_SIZE,
        });
        let route_turns = [0, -1, 1, -2, 2, -2, 3, 3];
        let route_offsets = Direction::ALL.map(|direction| direction.packed_step(MAP_WIDTH));
        validate_movement(
            &thresholds,
            &quadrant_angles,
            &quadrant_mirror,
            &cell_angles,
            &adjacent,
            &route_offsets,
            &route_turns,
        )
        .unwrap();

        let field_regions = std::array::from_fn(|_| FieldRegion {
            center: Displacement::default(),
            offsets: vec![Displacement::default()],
        });
        validate_field_regions(&field_regions).unwrap();

        let spice_neighbors = Direction::CARDINAL.map(|direction| direction.packed_step(MAP_WIDTH));
        validate_spice_neighbors(&spice_neighbors).unwrap();
        let pairs: Vec<_> = (1i16..=2)
            .flat_map(|radius| {
                (-radius..=radius).flat_map(move |y| {
                    (-radius..=radius)
                        .filter(move |&x| x.abs().max(y.abs()) == radius)
                        .map(move |x| (x, y * MAP_WIDTH))
                })
            })
            .collect();
        let spice_search_offsets =
            pack_spice_offsets(pairs.try_into().unwrap(), 2, "invalid spice neighbor table")
                .unwrap();
        // These authored selectors prefer adjacent sides before corner cells.
        let selection_directions = [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
            Direction::NorthEast,
            Direction::SouthEast,
            Direction::SouthWest,
            Direction::NorthWest,
        ];
        let spice_selection_offsets = pack_spice_offsets(
            selection_directions.map(|direction| {
                let (x, y) = direction.axis_steps();
                (x, y * MAP_WIDTH)
            }),
            1,
            "invalid spice selection offsets",
        )
        .unwrap();
        let overlay =
            SelectionTables::validated_overlay(std::array::from_fn(|i| u8::from(i < 14))).unwrap();
        let neighbors = std::array::from_fn(|i| {
            if i == 0 {
                0
            } else {
                selection_directions[i - 1].packed_step(MAP_WIDTH)
            }
        });
        SelectionTables::validate_neighbors(&neighbors).unwrap();
        let yard_callback_offsets = std::array::from_fn(yard_offset);
        validate_yard_offsets(&yard_callback_offsets).unwrap();

        let across_circle = |i| std::f64::consts::TAU * i as f64 / 256.0;
        Self {
            thresholds,
            quadrant_angles,
            quadrant_mirror,
            cell_angles,
            sine: std::array::from_fn(|i| (across_circle(i).sin() * 117.0).round() as i8),
            cosine: std::array::from_fn(|i| (across_circle(i).cos() * 117.0).round() as i8),
            adjacent,
            route_turns,
            route_offsets,
            field_regions,
            spice_neighbors,
            spice_search_offsets,
            spice_selection_offsets,
            selection: SelectionTables { overlay, neighbors },
            yard_callback_offsets,
            exit_offsets: std::array::from_fn(|_| {
                // provenance: Authored perimeter walk and final interior candidate for exit tests.
                [
                    1, 2, 66, 130, 129, 128, 127, 126, 62, -2, -66, -65, -64, -63, -62, -1,
                ]
            }),
        }
    }

    #[cfg(test)]
    pub(crate) fn visit_fixture_bytes(&self, mut visit: impl FnMut(&str, &[u8])) {
        macro_rules! words {
            ($label:expr, $values:expr) => {{
                let values = $values;
                let big: Vec<_> = values
                    .clone()
                    .flat_map(|value| value.to_be_bytes())
                    .collect();
                let little: Vec<_> = values.flat_map(|value| value.to_le_bytes()).collect();
                visit($label, &big);
                visit(&format!("{} (little endian)", $label), &little);
            }};
        }
        words!("geometry thresholds", self.thresholds.into_iter());
        words!(
            "geometry quadrant origins derived from rotations",
            self.quadrant_angles.into_iter()
        );
        visit(
            "geometry mirror flags derived from rotations",
            &self.quadrant_mirror,
        );
        words!("geometry cell headings", self.cell_angles.into_iter());
        visit("geometry sine", &self.sine.map(|value| value as u8));
        visit("geometry cosine", &self.cosine.map(|value| value as u8));
        words!(
            "geometry horizontal compass steps",
            self.adjacent.iter().map(|v| v.x as i16)
        );
        words!(
            "geometry vertical compass steps",
            self.adjacent.iter().map(|v| v.y as i16)
        );
        visit(
            "geometry route turns",
            &self.route_turns.map(|value| value as u8),
        );
        words!(
            "geometry packed compass steps",
            self.route_offsets.into_iter()
        );
        let pair = |v: &Displacement| [v.y as i16, v.x as i16];
        words!(
            "geometry region centers",
            self.field_regions.iter().flat_map(|r| pair(&r.center))
        );
        words!(
            "geometry region offsets",
            self.field_regions
                .iter()
                .flat_map(|r| r.offsets.iter().flat_map(pair))
        );
        words!(
            "geometry cardinal spice steps from grid",
            self.spice_neighbors.into_iter()
        );
        let unpack = |offset: i16| {
            let x = (offset + MAP_WIDTH / 2).rem_euclid(MAP_WIDTH) - MAP_WIDTH / 2;
            [x, offset - x]
        };
        words!(
            "geometry spice search",
            self.spice_search_offsets.into_iter().flat_map(unpack)
        );
        words!(
            "geometry spice selection",
            self.spice_selection_offsets.into_iter().flat_map(unpack)
        );
        visit(
            "geometry selection overlay",
            &self.selection.overlay.map(u8::from),
        );
        words!(
            "geometry selection order",
            self.selection.neighbors.into_iter()
        );
        words!(
            "geometry yard offsets derived from grid",
            self.yard_callback_offsets.into_iter()
        );
        words!(
            "geometry exit offsets",
            self.exit_offsets.into_iter().flatten()
        );
    }
}

#[test]
fn authored_grid_uses_clockwise_cardinals_and_a_lower_right_yard_anchor() {
    let geometry = Geometry::synthetic();
    let from = Position::default();
    for (direction, position) in [
        (Direction::North, Position { x: 0, y: -1 }),
        (Direction::East, Position { x: 1, y: 0 }),
        (Direction::South, Position { x: 0, y: 1 }),
        (Direction::West, Position { x: -1, y: 0 }),
    ] {
        assert_eq!(geometry.bearing(from, position), direction.heading());
    }
    let corner = Cell { x: 9, y: 13 };
    let cells = geometry
        .yard_callback_offsets
        .map(|offset| crate::world::map::packed_neighbor(corner, offset).unwrap());
    assert_eq!(
        cells,
        [
            corner,
            Cell { x: 8, y: 13 },
            Cell { x: 9, y: 12 },
            Cell { x: 8, y: 12 },
        ]
    );
    let cardinal = geometry
        .spice_neighbors
        .map(|offset| crate::world::map::packed_neighbor(corner, offset).unwrap());
    assert_eq!(
        cardinal,
        [
            Cell { x: 9, y: 12 },
            Cell { x: 10, y: 13 },
            Cell { x: 9, y: 14 },
            Cell { x: 8, y: 13 },
        ]
    );
}

#[test]
fn bearing_accepts_independent_valid_quadrant_angles_and_mirror_flags() {
    let mut geometry = Geometry::synthetic();
    geometry.thresholds = std::array::from_fn(|i| 256 + 2 * (32 - i as u32));
    geometry.quadrant_angles = std::array::from_fn(|i| 19 + i as u16 * 17);
    geometry.quadrant_mirror = std::array::from_fn(|i| u8::from(i % 2 == 0));
    validate_movement(
        &geometry.thresholds,
        &geometry.quadrant_angles,
        &geometry.quadrant_mirror,
        &geometry.cell_angles,
        &geometry.adjacent,
        &geometry.route_offsets,
        &geometry.route_turns,
    )
    .unwrap();
    let from = Position::default();
    let diagonal = geometry.bearing(from, Position { x: 1, y: 1 });
    assert_eq!(diagonal, Heading::from_byte(19 + 32));
    let mirrored = geometry.bearing(from, Position { x: -1, y: 1 });
    assert_eq!(mirrored, Heading::from_byte(36 + 32));
}

#[test]
fn bearing_selects_the_first_threshold_at_or_below_the_ratio() {
    let mut geometry = Geometry::synthetic();
    geometry.thresholds = std::array::from_fn(|i| 3500 - 91 * i as u32);
    let origin = Position::default();

    for threshold in geometry.thresholds {
        for ratio in [threshold - 1, threshold, threshold + 1] {
            let index = geometry
                .thresholds
                .iter()
                .position(|&value| value <= ratio)
                .unwrap_or(geometry.thresholds.len()) as u8;
            // The vertical axis is 256 units long, so the east and west
            // deltas feed the same ratio to the search.
            let east = Position {
                x: ratio as i32,
                y: 256,
            };
            let west = Position {
                x: -east.x,
                y: east.y,
            };
            assert_eq!(
                geometry.bearing(origin, east),
                Heading::from_byte(64 + index),
                "{ratio}"
            );
            assert_eq!(
                geometry.bearing(origin, west),
                Heading::from_byte(192 - index),
                "{ratio}"
            );
        }
    }
    assert_eq!(geometry.bearing(origin, origin), Direction::East.heading());
    assert_eq!(
        geometry.bearing(origin, Position { x: 1, y: 1 }),
        Direction::SouthEast.heading()
    );
}
