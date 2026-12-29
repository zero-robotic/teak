//! Stop-and-turn waypoint tracking for the simulated differential drive.
use teak_messages::{Path, Pose, Velocity};

pub struct Tracker {
    path: Path,
    next: usize,
}

impl Tracker {
    pub fn new(path: Path) -> Self {
        Self { path, next: 0 }
    }

    pub fn finished(&self) -> bool {
        self.next == self.path.cells.len()
    }

    /// Produce a bounded command for one simulated tick. Stop on stale inputs.
    pub fn step(&mut self, pose: &Pose, map_version: u64, now_ms: u64, dt_s: f64) -> Velocity {
        if !dt_s.is_finite()
            || dt_s <= 0.0
            || ![pose.x, pose.y, pose.yaw].into_iter().all(f64::is_finite)
            || now_ms
                .checked_sub(pose.stamp_ms)
                .is_none_or(|age| age > 200)
            || !(self.path.stamp_ms..=self.path.valid_until_ms).contains(&now_ms)
            || map_version != self.path.map_version
        {
            return Velocity::default();
        }
        while let Some(cell) = self.path.cells.get(self.next) {
            let dx = cell.x as f64 + 0.5 - pose.x;
            let dy = cell.y as f64 + 0.5 - pose.y;
            let distance = dx.hypot(dy);
            if distance < 0.01 {
                self.next += 1;
                continue;
            }
            let angle = dy.atan2(dx) - pose.yaw;
            let error = angle.sin().atan2(angle.cos());
            if error.abs() > 0.01 {
                return Velocity {
                    linear_mps: 0.0,
                    angular_radps: (error / dt_s).clamp(-1.0, 1.0),
                };
            }
            return Velocity {
                linear_mps: (distance / dt_s).min(0.5),
                angular_radps: 0.0,
            };
        }
        Velocity::default()
    }
}
