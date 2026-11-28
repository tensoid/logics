//! Routes wires on the grid: right angles only, around device bodies, without touching other nets.
//!
//! Wires are connected wherever they touch (see [`crate::model::wire::cleanup`]),
//! so a route of one net must never touch another net. Per grid cell the router keeps track
//! of which net passes through it horizontally or vertically, and which net has a node there
//! (a pin, a bend, a wire end or a junction). A route may
//!
//! - not enter a device body, or the cell in front of a pin of another net
//!   (otherwise a wire passing there could close off the pin),
//! - not enter a cell with a node of another net,
//! - not run along another net (pass a cell in the same direction),
//! - cross another net only by going straight through, never bend or end on it.
//!
//! The search is A* over (cell, direction), bends and crossings cost extra so routes stay simple.

use std::{cmp::Reverse, collections::BinaryHeap};

use bevy::{
    math::IRect,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::model::grid::GRID_SIZE;

/// Identifies a net while routing.
pub type NetId = usize;

/// Extra cost of a bend, in grid steps.
const BEND_COST: u32 = 4;
/// Extra cost of crossing another net.
const CROSSING_COST: u32 = 2;
/// Extra cost of a cell next to a device body or a wire of another net,
/// so routes keep their distance where there is room.
const CROWDED_COST: u32 = 1;
/// How far routes may leave the area of the devices, in grid steps.
const MARGIN: i32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Axis {
    Horizontal,
    Vertical,
}

const DIRECTIONS: [(IVec2, Axis); 4] = [
    (IVec2::X, Axis::Horizontal),
    (IVec2::NEG_X, Axis::Horizontal),
    (IVec2::Y, Axis::Vertical),
    (IVec2::NEG_Y, Axis::Vertical),
];

#[derive(Default, Clone, Copy)]
struct CellUse {
    /// Inside a device body.
    blocked: bool,
    /// In front of a pin, only the net of the pin may use it.
    reserved: Option<NetId>,
    /// A pin, bend, wire end or junction of a net.
    node: Option<NetId>,
    horizontal: Option<NetId>,
    vertical: Option<NetId>,
}

impl CellUse {
    fn passing(&self, axis: Axis) -> Option<NetId> {
        match axis {
            Axis::Horizontal => self.horizontal,
            Axis::Vertical => self.vertical,
        }
    }

    /// Whether anything of another net than `net` is in this cell.
    fn used_by_other(&self, net: NetId) -> bool {
        [self.node, self.horizontal, self.vertical]
            .into_iter()
            .flatten()
            .any(|other| other != net)
    }
}

/// The grid with everything routed so far.
pub struct Router {
    cells: HashMap<IVec2, CellUse>,
    bounds: IRect,
}

pub fn to_cell(point: Vec2) -> IVec2 {
    (point / GRID_SIZE).round().as_ivec2()
}

fn to_point(cell: IVec2) -> Vec2 {
    cell.as_vec2() * GRID_SIZE
}

impl Router {
    /// A router for an area that contains all `bodies` (center and size, rotated).
    pub fn new(bodies: &[(Vec2, Vec2)]) -> Self {
        let mut router = Self {
            cells: HashMap::default(),
            bounds: IRect::EMPTY,
        };

        for &(center, size) in bodies {
            let min = ((center - size / 2.0) / GRID_SIZE).ceil().as_ivec2();
            let max = ((center + size / 2.0) / GRID_SIZE).floor().as_ivec2();
            router.bounds = router.bounds.union(IRect::from_corners(min, max));
            for x in min.x..=max.x {
                for y in min.y..=max.y {
                    router.cells.entry(IVec2::new(x, y)).or_default().blocked = true;
                }
            }
        }
        router.bounds = router.bounds.inflate(MARGIN);
        router
    }

    /// Marks a pin of `net`. Pins are on the edge of their device body, routes start and end there.
    /// `outward` points away from the body, the cell in that direction is kept free for the pin.
    pub fn add_pin(&mut self, point: Vec2, outward: IVec2, net: NetId) {
        let cell = to_cell(point);
        let pin = self.cells.entry(cell).or_default();
        pin.blocked = false;
        pin.node = Some(net);
        self.cells.entry(cell + outward).or_default().reserved = Some(net);
    }

    /// Finds a route for `net` from the pin at `from` to any cell in `targets`
    /// (cells already connected to `from`'s net), and marks it as used.
    ///
    /// Returns the corner points of the route, from `from` to the target.
    pub fn route(&mut self, net: NetId, from: Vec2, targets: &HashSet<IVec2>) -> Option<Vec<Vec2>> {
        let start = to_cell(from);
        let cells = self.search(net, start, targets)?;
        self.mark(net, &cells);

        let mut points = vec![to_point(cells[0])];
        for window in cells.windows(3) {
            // a corner where the direction changes
            if window[1] - window[0] != window[2] - window[1] {
                points.push(to_point(window[1]));
            }
        }
        points.push(to_point(*cells.last().unwrap()));
        Some(points)
    }

    /// The cells of the route, from `start` to a target.
    fn search(&self, net: NetId, start: IVec2, targets: &HashSet<IVec2>) -> Option<Vec<IVec2>> {
        // lower bound of the distance to any target: the distance to their bounding box
        let target_bounds = targets.iter().fold(IRect::EMPTY, |bounds, &cell| {
            bounds.union(IRect::from_corners(cell, cell))
        });
        let heuristic = |cell: IVec2| {
            let outside = (target_bounds.min - cell)
                .max(cell - target_bounds.max)
                .max(IVec2::ZERO);
            (outside.x + outside.y) as u32
        };

        // states are (cell, direction of the last step), `None` at the start
        type State = (IVec2, Option<usize>);
        let mut costs: HashMap<State, u32> = HashMap::default();
        let mut previous: HashMap<State, State> = HashMap::default();
        let mut open = BinaryHeap::new();
        let start_state: State = (start, None);
        costs.insert(start_state, 0);
        open.push(Reverse((
            heuristic(start),
            0u32,
            start.x,
            start.y,
            usize::MAX,
        )));

        while let Some(Reverse((_, cost, x, y, direction))) = open.pop() {
            let cell = IVec2::new(x, y);
            let state: State = (cell, (direction != usize::MAX).then_some(direction));
            if costs.get(&state).is_some_and(|&best| best < cost) {
                continue;
            }

            if cell != start && targets.contains(&cell) {
                let mut cells = vec![cell];
                let mut current = state;
                while let Some(&before) = previous.get(&current) {
                    cells.push(before.0);
                    current = before;
                }
                cells.reverse();
                return Some(cells);
            }

            let here = self.cells.get(&cell).copied().unwrap_or_default();
            for (index, &(step, axis)) in DIRECTIONS.iter().enumerate() {
                let bends = state.1.is_some_and(|last| DIRECTIONS[last].1 != axis);
                // no turning back
                if state.1.is_some_and(|last| DIRECTIONS[last].0 == -step) {
                    continue;
                }
                // a bend is a node, it must not be on another net
                if bends && cell != start && here.used_by_other(net) {
                    continue;
                }

                let next = cell + step;
                if !self.bounds.contains(next) {
                    continue;
                }
                let there = self.cells.get(&next).copied().unwrap_or_default();
                if there.blocked
                    || there.reserved.is_some_and(|other| other != net)
                    || there.node.is_some_and(|other| other != net)
                    || there.passing(axis).is_some_and(|other| other != net)
                {
                    continue;
                }
                let is_target = targets.contains(&next);
                // cells of the own net that are not connected yet (other pins) are not entered
                if !is_target && [there.node, there.horizontal, there.vertical].contains(&Some(net))
                {
                    continue;
                }
                // the route ends in a target, which is a node: not on another net
                if is_target && there.used_by_other(net) {
                    continue;
                }

                let crossing = there.used_by_other(net);
                let next_cost = cost
                    + 1
                    + if bends { BEND_COST } else { 0 }
                    + if crossing { CROSSING_COST } else { 0 }
                    + if !is_target && self.crowded(next, net) {
                        CROWDED_COST
                    } else {
                        0
                    };
                let next_state: State = (next, Some(index));
                if costs.get(&next_state).is_none_or(|&best| next_cost < best) {
                    costs.insert(next_state, next_cost);
                    previous.insert(next_state, state);
                    open.push(Reverse((
                        next_cost + heuristic(next),
                        next_cost,
                        next.x,
                        next.y,
                        index,
                    )));
                }
            }
        }
        None
    }

    /// Whether a neighbor of `cell` is a device body or used by another net than `net`.
    fn crowded(&self, cell: IVec2, net: NetId) -> bool {
        DIRECTIONS.iter().any(|&(step, _)| {
            self.cells
                .get(&(cell + step))
                .is_some_and(|neighbor| neighbor.blocked || neighbor.used_by_other(net))
        })
    }

    /// Marks the cells of a route of `net` as used.
    fn mark(&mut self, net: NetId, cells: &[IVec2]) {
        for (i, &cell) in cells.iter().enumerate() {
            let before = (i > 0).then(|| cell - cells[i - 1]);
            let after = cells.get(i + 1).map(|&next| next - cell);
            let use_ = self.cells.entry(cell).or_default();
            for step in [before, after].into_iter().flatten() {
                match step.x != 0 {
                    true => use_.horizontal = Some(net),
                    false => use_.vertical = Some(net),
                }
            }
            let is_end = before.is_none() || after.is_none();
            let is_corner = before.is_some() && after.is_some() && before != after;
            if is_end || is_corner {
                use_.node = Some(net);
            }
        }
    }

    /// All cells used by `net`.
    pub fn cells_of(&self, net: NetId) -> HashSet<IVec2> {
        self.cells
            .iter()
            .filter(|(_, use_)| [use_.node, use_.horizontal, use_.vertical].contains(&Some(net)))
            .map(|(&cell, _)| cell)
            .collect()
    }

    /// The grid around `center` as text, for debugging routes: `#` device body,
    /// a letter per net (upper case for nodes), `-` and `|` for passing wires,
    /// `+` where two nets cross.
    pub fn render(&self, center: Vec2, radius: i32) -> String {
        let center = to_cell(center);
        let letter = |net: NetId| (b'a' + (net % 26) as u8) as char;
        let mut text = String::new();
        for y in (center.y - radius..=center.y + radius).rev() {
            for x in center.x - radius..=center.x + radius {
                let cell = self
                    .cells
                    .get(&IVec2::new(x, y))
                    .copied()
                    .unwrap_or_default();
                let c = match (cell.blocked, cell.node, cell.horizontal, cell.vertical) {
                    (true, None, ..) => '#',
                    (_, Some(net), ..) => letter(net).to_ascii_uppercase(),
                    (_, None, Some(a), Some(b)) if a != b => '+',
                    (_, None, Some(net), _) | (_, None, _, Some(net)) => letter(net),
                    _ => '.',
                };
                text.push(c);
            }
            text.push('\n');
        }
        text
    }
}
