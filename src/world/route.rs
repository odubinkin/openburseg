//! Stock route search: direct line, bilateral obstacle following, signed
//! detour scores and source smoothing. The planner depends on a logical
//! traversal query, not on object storage, graphics or a device callback.
use super::geometry::{Direction, Geometry};
use crate::mission::Cell;
use std::{
    collections::{BTreeSet, VecDeque},
    fmt,
};

/// A search probe is a position in the logical row-major cell sequence.
/// The original planner advances linearly even at row edges. Keeping
/// out-of-map probes distinct lets the traversal query reject them safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Probe(i32);

impl From<Cell> for Probe {
    /// Convert the supplied value into this type.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the constructed probe.
    fn from(cell: Cell) -> Self {
        Self(cell.index() as i32)
    }
}

impl Probe {
    /// Obtain the index for the probe.
    ///
    /// Returns the index.
    pub fn index(self) -> i32 {
        self.0
    }

    /// Obtain the cell for the probe.
    ///
    /// Returns the cell if it is available.
    pub fn cell(self) -> Option<Cell> {
        (0..4096).contains(&self.0).then(|| self.projected_cell())
    }

    /// Obtain the projected cell for the probe.
    ///
    /// Returns the projected cell.
    fn projected_cell(self) -> Cell {
        let i = self.0.rem_euclid(4096);
        Cell {
            x: (i % 64) as u8,
            y: (i / 64) as u8,
        }
    }
}

/// The possible route error values used by route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// Failure caused by invalid request.
    InvalidRequest,
    /// Failure caused by non convergent.
    NonConvergent,
    /// Failure caused by traversal unavailable.
    TraversalUnavailable,
}

impl fmt::Display for RouteError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidRequest => "invalid route request",
            Self::NonConvergent => "route search did not converge",
            Self::TraversalUnavailable => "route traversal state unavailable",
        })
    }
}
impl std::error::Error for RouteError {}

/// The route used by the route module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// The steps stored for this route.
    pub steps: Vec<Direction>,
    /// Signed source route score, including the full chosen detour's cost
    /// when its direction list is truncated by the caller's capacity.
    pub cost: i16,
    /// Whether the original caller would receive the end marker. An empty
    /// terminated route can mean either arrival or an unreachable goal.
    pub terminated: bool,
}

/// The per-unit route cache contains at most sixteen directions. The
/// end marker is represented by an empty typed queue, not a byte sentinel.
#[derive(Debug, Clone, PartialEq, Eq, Default, save_derive::Save)]
pub struct RouteCache {
    /// The directions stored for this route cache.
    directions: VecDeque<Direction>,
}

impl RouteCache {
    /// Capacity used by route cache.
    pub const CAPACITY: usize = 16;
    /// Apply the install operation to the route cache.
    ///
    /// - `route` The route used by this operation.
    pub fn install(&mut self, route: &Route) {
        self.directions.clear();
        self.directions
            .extend(route.steps.iter().take(Self::CAPACITY).copied());
    }
    /// Obtain the next for the route cache.
    ///
    /// Returns the next if it is available.
    pub fn next(&self) -> Option<Direction> {
        self.directions.front().copied()
    }
    /// Obtain the consume for the route cache.
    ///
    /// Returns the consume if it is available.
    pub fn consume(&mut self) -> Option<Direction> {
        self.directions.pop_front()
    }
    /// Clear the route cache.
    pub fn clear(&mut self) {
        self.directions.clear();
    }
    /// Obtain the directions for the route cache.
    ///
    /// Returns an iterator over directions.
    pub fn directions(&self) -> impl Iterator<Item = Direction> + '_ {
        self.directions.iter().copied()
    }
    /// A moving unit target can shorten a previously cached route.
    ///
    /// - `distance` The distance used by this operation.
    pub fn truncate_for_target_distance(&mut self, distance: u16) {
        self.directions.truncate(usize::from(distance));
    }
}

/// Stock max steps used by route.
pub const STOCK_MAX_STEPS: usize = 39;
/// Stock cost limit used to bound this operation.
pub const STOCK_COST_LIMIT: i16 = 255;
/// Detour max steps used by route.
const DETOUR_MAX_STEPS: usize = 128;
/// Type alias for the result used by route.
type Result<T> = std::result::Result<T, RouteError>;

impl Geometry {
    /// Obtain the neighbor for the geometry.
    ///
    /// - `from` The from used by this operation.
    /// - `direction` The direction used by this operation.
    ///
    /// Returns the neighbor.
    pub fn neighbor(&self, from: Probe, direction: Direction) -> Probe {
        Probe(from.0 + i32::from(self.route_offsets[direction.index()]))
    }

    /// Route the direction.
    ///
    /// - `from` The from used by this operation.
    /// - `to` The to used by this operation.
    ///
    /// Returns the direction.
    fn route_direction(&self, from: Probe, to: Probe) -> Direction {
        self.cell_direction(from.projected_cell(), to.projected_cell())
    }

    /// Apply the original turn table, remove reverse steps and compact
    /// the result. The supplied query sees the exact probe order.
    ///
    /// - `start` The first position of the range.
    /// - `steps` The steps used by this operation.
    /// - `limit` The maximum value or count to allow.
    /// - `cost` The amount to debit or test for affordability.
    ///
    /// Returns the resulting `Route`, or an error if the operation cannot complete.
    pub fn smooth_route(
        &self,
        start: Probe,
        steps: &[Direction],
        limit: i16,
        cost: &mut impl FnMut(Probe, Direction) -> Result<i16>,
    ) -> Result<Route> {
        if steps.len() > DETOUR_MAX_STEPS {
            return Err(RouteError::InvalidRequest);
        }
        let mut path: Vec<_> = steps.iter().copied().map(Some).collect();
        let mut current = start;
        let mut i = 1;
        // Every iteration either advances i or removes one direction.
        while i < path.len() {
            let Some(next) = path[i] else {
                // coverage-exclude-start: The only deletion of the current slot immediately advances i. Other deletions target an earlier slot.
                i += 1;
                continue;
                // coverage-exclude-end
            };
            let Some(j) = (0..i).rev().find(|&j| path[j].is_some()) else {
                i += 1;
                continue;
            };
            let previous = path[j].unwrap();
            let difference = next.turn(-(previous as i8));
            let turn = self.route_turns[difference.index()];
            if turn == 3 {
                path[j] = None;
                path[i] = None;
                i += 1;
                continue;
            }
            if turn == 0 {
                current = self.neighbor(current, previous);
                i += 1;
                continue;
            }
            let dir = previous.turn(if previous.diagonal() {
                if turn < 0 {
                    -1
                } else {
                    1
                }
            } else {
                turn
            });
            if previous.diagonal() && turn.unsigned_abs() == 1 {
                if cost(self.neighbor(current, dir), dir)? <= limit {
                    path[i] = Some(dir);
                    path[j] = Some(dir);
                }
                current = self.neighbor(current, path[j].unwrap());
                i += 1;
                continue;
            }
            path[i] = Some(dir);
            path[j] = None;
            if let Some(k) = (0..j).rev().find(|&k| path[k].is_some()) {
                current = self.neighbor(current, path[k].unwrap().turn(4));
            } else {
                current = start;
            }
            // Re-enter with the newly merged direction at i.
        }
        let steps: Vec<_> = path.into_iter().flatten().collect();
        let mut score = 0i16;
        let mut current = start;
        for &dir in &steps {
            current = self.neighbor(current, dir);
            score = score.wrapping_add(cost(current, dir)?);
        }
        Ok(Route {
            steps,
            cost: score,
            terminated: true,
        })
    }

    /// Follow one side of an obstruction. The source's diagonal shortcut
    /// reaches the requested bypass cell before invoking the cost callback.
    ///
    /// - `start` The first position of the range.
    /// - `goal` The goal used by this operation.
    /// - `initial` The initial used by this operation.
    /// - `clockwise` Whether clockwise applies to this operation.
    /// - `limit` The maximum value or count to allow.
    /// - `cost` The amount to debit or test for affordability.
    ///
    /// Returns the obstacle if available, or an error if the operation fails.
    pub fn follow_obstacle(
        &self,
        start: Probe,
        goal: Probe,
        initial: Direction,
        clockwise: bool,
        limit: i16,
        cost: &mut impl FnMut(Probe, Direction) -> Result<i16>,
    ) -> Result<Option<Route>> {
        let rotation = if clockwise { 1 } else { -1 };
        let mut current = start;
        let mut direction = initial;
        let mut path = Vec::new();
        for _ in 0..DETOUR_MAX_STEPS {
            let mut chosen = direction;
            let next = loop {
                chosen = chosen.turn(rotation);
                if chosen.diagonal() {
                    let other = chosen.turn(rotation);
                    if self.neighbor(current, other) == goal {
                        chosen = other;
                        break goal;
                    }
                }
                if chosen == direction {
                    return Ok(None);
                }
                let next = self.neighbor(current, chosen);
                if cost(next, chosen)? <= limit {
                    break next;
                }
            };
            path.push(chosen);
            if next == goal {
                return self.smooth_route(start, &path, limit, cost).map(Some);
            }
            if next == start {
                return Ok(None);
            }
            direction = chosen.turn(-3 * rotation);
            current = next;
        }
        Ok(None)
    }

    /// Search both sides of an obstacle for a bypass. Capacity counts
    /// directions and excludes the optional end marker.
    ///
    /// - `start` The first position of the range.
    /// - `goal` The goal used by this operation.
    /// - `max_steps` The max steps used by this operation.
    /// - `limit` The maximum value or count to allow.
    /// - `cost` The amount to debit or test for affordability.
    ///
    /// Returns the resulting `Route`, or an error if the operation cannot complete.
    pub fn plan_route(
        &self,
        start: Cell,
        goal: Cell,
        max_steps: usize,
        limit: i16,
        cost: &mut impl FnMut(Probe, Direction) -> Result<i16>,
    ) -> Result<Route> {
        if start.x >= 64
            || start.y >= 64
            || goal.x >= 64
            || goal.y >= 64
            || max_steps > i16::MAX as usize
        {
            return Err(RouteError::InvalidRequest);
        }
        let goal = Probe::from(goal);
        let mut current = Probe::from(start);
        let mut steps = Vec::new();
        let mut score = 0i16;
        let mut fuel = 32768usize;
        'outer: while steps.len() < max_steps && current != goal {
            if fuel == 0 {
                // coverage-exclude-start: Every outer iteration that can continue appends at least one step, and max_steps is bounded by i16::MAX.
                return Err(RouteError::NonConvergent);
                // coverage-exclude-end
            }
            fuel -= 1;
            let initial = self.route_direction(current, goal);
            let mut candidate = self.neighbor(current, initial);
            let value = cost(candidate, initial)?;
            if value <= limit {
                steps.push(initial);
                score = score.wrapping_add(value);
                current = candidate;
                continue;
            }
            let mut visited = BTreeSet::new();
            loop {
                if candidate == goal {
                    break 'outer;
                }
                if !visited.insert((candidate, false)) || visited.len() > 8192 {
                    return Err(RouteError::NonConvergent);
                }
                let direction = self.route_direction(candidate, goal);
                candidate = self.neighbor(candidate, direction);
                if cost(candidate, direction)? > limit {
                    if !direction.diagonal() {
                        continue;
                    }
                    let a = direction.turn(3);
                    let b = direction.turn(5);
                    if cost(self.neighbor(candidate, a), a)? > limit
                        || cost(self.neighbor(candidate, b), b)? > limit
                    {
                        continue;
                    }
                    candidate = self.neighbor(candidate, a);
                }
                let a = self.follow_obstacle(current, candidate, initial, false, limit, cost)?;
                let b = self.follow_obstacle(current, candidate, initial, true, limit, cost)?;
                let chosen = match (a, b) {
                    (Some(a), Some(b)) => Some(if a.cost < b.cost { a } else { b }),
                    (a @ Some(_), None) => a,
                    (None, b @ Some(_)) => b,
                    _ => None,
                };
                if let Some(route) = chosen {
                    let count = (max_steps - steps.len()).min(route.steps.len());
                    if count == 0 {
                        break 'outer;
                    }
                    steps.extend_from_slice(&route.steps[..count]);
                    score = score.wrapping_add(route.cost);
                    current = candidate;
                    break;
                }
                loop {
                    if candidate == goal {
                        break 'outer;
                    }
                    if !visited.insert((candidate, true)) || visited.len() > 8192 {
                        return Err(RouteError::NonConvergent);
                    }
                    let direction = self.route_direction(candidate, goal);
                    candidate = self.neighbor(candidate, direction);
                    if cost(candidate, direction)? > limit {
                        break;
                    }
                }
            }
        }
        let terminated = steps.len() < max_steps;
        Ok(Route {
            steps,
            cost: score,
            terminated,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_bounds_and_consumes_logical_directions() {
        let route = Route {
            steps: vec![Direction::East; STOCK_MAX_STEPS],
            cost: 0,
            terminated: false,
        };
        let mut cache = RouteCache::default();
        cache.install(&route);
        assert_eq!(cache.directions().count(), RouteCache::CAPACITY);
        cache.truncate_for_target_distance(5);
        assert_eq!(cache.next(), Some(Direction::East));
        assert_eq!(cache.consume(), Some(Direction::East));
        assert_eq!(cache.directions().count(), 4);
        cache.clear();
        assert_eq!(cache.consume(), None);
        let storage = cache.directions.capacity();
        cache.install(&Route {
            steps: vec![Direction::North, Direction::West],
            ..route
        });
        assert_eq!(cache.directions.capacity(), storage);
        assert_eq!(
            cache.directions().collect::<Vec<_>>(),
            [Direction::North, Direction::West]
        );
    }

    #[test]
    fn route_search_reports_bad_inputs_unavailable_cells_and_a_nonadvancing_probe() {
        let mut geometry = Geometry::synthetic();
        let start = Cell { x: 17, y: 22 };
        let goal = Cell { x: 24, y: 22 };
        let invalid = geometry
            .plan_route(start, Cell { x: 64, y: 22 }, 9, 255, &mut |_, _| {
                panic!("invalid route must be rejected before reading costs") // coverage-exclude: Invalid coordinates must return before the test cost callback.
            })
            .unwrap_err();
        assert_eq!(invalid, RouteError::InvalidRequest);
        assert_eq!(invalid.to_string(), "invalid route request");
        let unavailable = geometry
            .plan_route(start, goal, 9, 255, &mut |probe, direction| {
                assert_eq!(probe.cell(), Some(Cell { x: 18, y: 22 }));
                assert_eq!(direction, Direction::East);
                Err(RouteError::TraversalUnavailable)
            })
            .unwrap_err();
        assert_eq!(unavailable.to_string(), "route traversal state unavailable");
        let start_of_map = Probe::from(Cell { x: 0, y: 0 });
        let outside = geometry.neighbor(start_of_map, Direction::West);
        assert_eq!(outside.index(), -1);
        assert!(outside.cell().is_none());

        geometry.route_offsets[Direction::East.index()] = 0;
        let stalled = geometry
            .plan_route(start, goal, 9, 255, &mut |_, _| Ok(256))
            .unwrap_err();
        assert_eq!(stalled, RouteError::NonConvergent);
        assert_eq!(stalled.to_string(), "route search did not converge");
    }

    #[test]
    fn a_second_obstacle_interrupts_the_forward_scan_after_a_failed_bypass() {
        let geometry = Geometry::synthetic();
        let start = Cell { x: 17, y: 22 };
        let goal = Cell { x: 24, y: 22 };
        let mut straight = Vec::new();
        let route = geometry
            .plan_route(start, goal, 9, 255, &mut |probe, direction| {
                let cell = probe.cell().unwrap();
                if direction == Direction::East && cell.y == start.y {
                    straight.push(cell.x);
                }
                let clear = cell.y == start.y && matches!(cell.x, 19 | 21..=24);
                Ok(if clear { 3 } else { 256 })
            })
            .unwrap();
        assert!(straight.windows(2).any(|pair| pair == [20, 21]));
        assert!(route.steps.is_empty());
        assert_eq!(route.cost, 0);
        assert!(route.terminated);
    }

    #[test]
    fn a_cycle_in_the_open_probe_after_a_failed_bypass_is_reported() {
        let mut geometry = Geometry::synthetic();
        geometry.route_offsets[Direction::East.index()] = -1;
        geometry.route_offsets[Direction::West.index()] = 1;
        let mut candidates = Vec::new();
        let result = geometry.plan_route(
            Cell { x: 17, y: 22 },
            Cell { x: 24, y: 22 },
            9,
            255,
            &mut |probe, direction| {
                let cell = probe.cell().unwrap();
                let clear = (cell.y == 22 && cell.x <= 15) || cell == (Cell { x: 63, y: 21 });
                if clear {
                    candidates.push((cell, direction));
                }
                Ok(if clear { 3 } else { 256 })
            },
        );
        assert_eq!(result, Err(RouteError::NonConvergent));
        assert!(candidates.ends_with(&[
            (Cell { x: 0, y: 22 }, Direction::East),
            (Cell { x: 63, y: 21 }, Direction::East),
            (Cell { x: 0, y: 22 }, Direction::West),
        ]));
    }

    #[test]
    fn a_bypass_that_smooths_to_no_steps_terminates_the_route() {
        let mut geometry = Geometry::synthetic();
        geometry.route_offsets[Direction::East.index()] = 2;
        geometry.route_offsets[Direction::West.index()] = -2;
        geometry.route_turns[4] = 3;
        let start = Cell { x: 17, y: 22 };
        let mut checked_north = false;
        let route = geometry
            .plan_route(
                start,
                Cell { x: 18, y: 22 },
                9,
                255,
                &mut |probe, direction| {
                    let north = (Cell { x: 17, y: 21 }, Direction::North);
                    let open = (probe.cell().unwrap(), direction);
                    checked_north |= open == north;
                    Ok(if open == north || open == (start, Direction::West) {
                        3
                    } else {
                        256
                    })
                },
            )
            .unwrap();
        assert!(checked_north);
        assert!(route.steps.is_empty());
        assert_eq!(route.cost, 0);
        assert!(route.terminated);
    }

    #[test]
    fn route_smoothing_cancels_backtracking_before_the_next_direction() {
        let mut geometry = Geometry::synthetic();
        geometry.route_turns[4] = 3;
        let start = Probe::from(Cell { x: 22, y: 27 });
        assert_eq!(
            geometry.smooth_route(
                start,
                &[Direction::East; DETOUR_MAX_STEPS + 1],
                255,
                // coverage-exclude-start: An oversized path returns before invoking the cost callback.
                &mut |_, _| panic!("the length limit must be checked before traversal"),
                // coverage-exclude-end
            ),
            Err(RouteError::InvalidRequest)
        );
        let smoothed = geometry
            .smooth_route(
                start,
                &[Direction::East, Direction::West, Direction::North],
                255,
                &mut |probe, direction| {
                    assert_eq!(probe.cell(), Some(Cell { x: 22, y: 26 }));
                    assert_eq!(direction, Direction::North);
                    Ok(19)
                },
            )
            .unwrap();
        assert_eq!(
            smoothed,
            Route {
                steps: vec![Direction::North],
                cost: 19,
                terminated: true
            }
        );
    }
}
