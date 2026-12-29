//! Accumulate static planar range hits using the pose at acquisition time.
use teak_messages::{Grid, Pose, RangeHit};

/// Returns true when a previously unmarked cell becomes occupied.
pub fn insert_hit(grid: &mut Grid, pose: &Pose, hit: &RangeHit) -> bool {
    if pose.stamp_ms != hit.stamp_ms {
        return false;
    }
    let (sin, cos) = pose.yaw.sin_cos();
    let x = pose.x + cos * hit.forward_m - sin * hit.left_m;
    let y = pose.y + sin * hit.forward_m + cos * hit.left_m;
    grid.cell_at(x, y)
        .is_some_and(|cell| grid.mark_occupied(cell))
}
