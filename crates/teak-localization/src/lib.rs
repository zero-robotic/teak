//! Differential-drive odometry using exact constant-curvature integration.
use teak_messages::{Pose, WheelDelta};

pub struct Odometry {
    pose: Pose,
    track_m: f64,
}

impl Odometry {
    pub fn new(pose: Pose, track_m: f64) -> Option<Self> {
        (track_m.is_finite()
            && track_m > 0.0
            && [pose.x, pose.y, pose.yaw].into_iter().all(f64::is_finite))
        .then_some(Self { pose, track_m })
    }

    /// Invalid or out-of-order samples leave the estimate untouched.
    pub fn update(&mut self, sample: &WheelDelta) -> Option<Pose> {
        if sample.start_ms != self.pose.stamp_ms || sample.stamp_ms <= sample.start_ms {
            return None;
        }
        let turn = (sample.right_m - sample.left_m) / self.track_m;
        let half = turn / 2.0;
        let distance = (sample.left_m / 2.0 + sample.right_m / 2.0)
            * if half == 0.0 { 1.0 } else { half.sin() / half };
        let heading = self.pose.yaw + half;
        let pose = Pose {
            stamp_ms: sample.stamp_ms,
            x: self.pose.x + distance * heading.cos(),
            y: self.pose.y + distance * heading.sin(),
            yaw: (self.pose.yaw + turn)
                .sin()
                .atan2((self.pose.yaw + turn).cos()),
        };
        if ![pose.x, pose.y, pose.yaw].into_iter().all(f64::is_finite) {
            return None;
        }
        self.pose = pose;
        Some(pose)
    }
}
