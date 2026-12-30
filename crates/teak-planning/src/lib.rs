//! Shortest paths on a four-connected unit-cost grid for a point robot.
use std::collections::{HashMap, VecDeque};
use teak_messages::{Cell, Grid, Path, Pose};

pub fn plan(grid: &Grid, pose: &Pose, goal: Cell, lifetime_ms: u64) -> Option<Path> {
    let start = teak_grid::cell_at(grid, pose.x, pose.y)?;
    if !teak_grid::is_free(grid, start) || !teak_grid::is_free(grid, goal) {
        return None;
    }
    let mut parents = HashMap::from([(start, start)]);
    let mut queue = VecDeque::from([start]);
    while let Some(cell) = queue.pop_front() {
        if cell == goal {
            let mut at = cell;
            let mut cells = Vec::new();
            while at != start {
                cells.push(at);
                at = parents[&at];
            }
            cells.reverse();
            return Some(Path {
                cells,
                stamp_ms: pose.stamp_ms,
                map_version: grid.version,
                valid_until_ms: pose.stamp_ms.checked_add(lifetime_ms)?,
            });
        }
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let (Some(x), Some(y)) = (cell.x.checked_add_signed(dx), cell.y.checked_add_signed(dy))
            else {
                continue;
            };
            let next = Cell { x, y };
            if teak_grid::is_free(grid, next)
                && let std::collections::hash_map::Entry::Vacant(entry) = parents.entry(next)
            {
                entry.insert(cell);
                queue.push_back(next);
            }
        }
    }
    None
}
