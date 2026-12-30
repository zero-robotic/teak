use std::{
    f64::consts::FRAC_PI_2,
    process::{Command, Stdio},
};
use teak_control::Tracker;
use teak_localization::Odometry;
use teak_messages::{Cell, Pose, RangeHit, Velocity, WheelDelta};

#[test]
fn wheel_intervals_must_be_contiguous() {
    let mut estimator = Odometry::new(Pose::default(), 1.0).unwrap();
    let sample = WheelDelta {
        start_ms: 0,
        stamp_ms: 100,
        left_m: 0.0,
        right_m: FRAC_PI_2,
    };
    assert!(
        estimator
            .update(&WheelDelta {
                start_ms: 50,
                ..sample
            })
            .is_none()
    );
    let pose = estimator.update(&sample).unwrap();
    assert!((pose.x - 0.5).abs() < 1e-12 && (pose.y - 0.5).abs() < 1e-12);
    assert!((pose.yaw - FRAC_PI_2).abs() < 1e-12);
    assert!(estimator.update(&sample).is_none());
}

#[test]
fn planning_uses_time_matched_hits_and_tracking_requires_current_inputs() {
    let pose = Pose {
        stamp_ms: 10,
        x: 0.5,
        y: 0.5,
        yaw: FRAC_PI_2,
    };
    let mut grid = teak_mapping::new_grid(3, 2).unwrap();
    let hit = RangeHit {
        stamp_ms: 9,
        forward_m: 0.0,
        left_m: -1.0,
    };
    assert!(!teak_mapping::insert_hit(&mut grid, &pose, &hit));
    assert!(teak_mapping::insert_hit(
        &mut grid,
        &pose,
        &RangeHit {
            stamp_ms: 10,
            ..hit
        }
    ));
    let goal = Cell { x: 2, y: 0 };
    let path = teak_planning::plan(&grid, &pose, goal, 500).unwrap();
    assert_eq!(path.cells.len(), 4);
    assert!(
        path.cells
            .iter()
            .all(|&cell| teak_grid::is_free(&grid, cell))
    );
    let mut tracker = Tracker::new(path);
    assert!(tracker.step(&pose, grid.version, 10, 0.1).linear_mps > 0.0);
    assert_eq!(
        tracker.step(&pose, grid.version, 300, 0.1),
        Velocity::default()
    );
    assert_eq!(
        tracker.step(
            &Pose {
                stamp_ms: 511,
                ..pose
            },
            grid.version,
            511,
            0.1
        ),
        Velocity::default()
    );
    teak_mapping::mark_occupied(&mut grid, Cell { x: 0, y: 1 });
    assert_eq!(
        tracker.step(&pose, grid.version, 10, 0.1),
        Velocity::default()
    );
    assert!(teak_planning::plan(&grid, &pose, goal, 500).is_none());
}

#[test]
fn simulated_robot_reaches_goal() {
    let output = Command::new(env!("CARGO_BIN_EXE_teak-robot"))
        .arg("simulate")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("goal reached at (4.50, 0.50)")
    );
}

#[test]
fn odometry_crosses_a_process_boundary() {
    let binary = env!("CARGO_BIN_EXE_teak-robot");
    let mut writer = Command::new(binary)
        .arg("write-wheels")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let output = Command::new(binary)
        .arg("read-odometry")
        .stdin(writer.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(writer.wait().unwrap().success() && output.status.success());
    let poses = String::from_utf8(output.stdout).unwrap();
    assert_eq!(poses.lines().count(), 10);
    assert_eq!(poses.lines().last(), Some("1000 1.500 0.500 0.000"));
}
