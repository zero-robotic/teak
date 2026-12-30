//! Accumulate static planar range hits using the pose at acquisition time.
use teak_messages::{Cell, Grid, Pose, RangeHit};

/// Returns true when a previously unmarked cell becomes occupied.
pub fn insert_hit(grid: &mut Grid, pose: &Pose, hit: &RangeHit) -> bool {
    if pose.stamp_ms != hit.stamp_ms {
        return false;
    }
    let (sin, cos) = pose.yaw.sin_cos();
    let x = pose.x + cos * hit.forward_m - sin * hit.left_m;
    let y = pose.y + sin * hit.forward_m + cos * hit.left_m;
    teak_grid::cell_at(grid, x, y).is_some_and(|cell| mark_occupied(grid, cell))
}

pub fn new_grid(width: usize, height: usize) -> Option<Grid> {
    if width == 0 || height == 0 {
        return None;
    }
    let size = width.checked_mul(height)?;
    let mut occupied = Vec::new();
    occupied.try_reserve_exact(size).ok()?;
    occupied.resize(size, false);
    Some(Grid {
        width: width as u64,
        height: height as u64,
        occupied,
        version: 0,
    })
}

pub fn mark_occupied(grid: &mut Grid, cell: Cell) -> bool {
    let Some(index) = teak_grid::index(grid, cell) else {
        return false;
    };
    if grid.occupied[index] || grid.version == u64::MAX {
        return false;
    }
    grid.occupied[index] = true;
    grid.version += 1;
    true
}
