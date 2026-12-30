//! Deterministic simulated robot and a two-process odometry example.
use std::{
    error::Error,
    io::{self, Write},
};
use teak_control::Tracker;
use teak_localization::Odometry;
use teak_messages::{Cell, Grid, Path, Pose, RangeHit, Velocity, WheelDelta};
use teak_middleware::{Node, ProtobufCodec, Publisher, transport};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TRACK_M: f64 = 0.4;
const TICK_MS: u64 = 100;
const DT_S: f64 = TICK_MS as f64 / 1000.0;

fn initial_pose() -> Pose {
    Pose {
        x: 0.5,
        y: 0.5,
        ..Pose::default()
    }
}

fn publish<T>(publisher: &Publisher<T>, message: T) -> Result<()> {
    if let Some(error) = publisher.publish(message).transport_error {
        return Err(error.into());
    }
    Ok(())
}

fn simulate() -> Result<()> {
    #[cfg(feature = "dds")]
    teak_middleware::init_with_transport(teak_dds::DdsTransport::new(Default::default())?)?;
    let drive = Node::new("drive")?;
    let localization = Node::new("localization")?;
    let mapping = Node::new("mapping")?;
    let planning = Node::new("planning")?;
    let control = Node::new("control")?;

    let wheels = drive.create_publisher::<WheelDelta>("/drive/wheels")?;
    let wheel_rx = localization.create_subscriber::<WheelDelta>("/drive/wheels")?;
    let poses = localization.create_publisher::<Pose>("/localization/pose")?;
    let mapping_pose = mapping.create_subscriber::<Pose>("/localization/pose")?;
    let control_pose = control.create_subscriber::<Pose>("/localization/pose")?;
    let maps = mapping.create_publisher::<Grid>("/mapping/grid")?;
    let map_rx = planning.create_subscriber::<Grid>("/mapping/grid")?;
    let paths = planning.create_publisher::<Path>("/planning/path")?;
    let path_rx = control.create_subscriber::<Path>("/planning/path")?;
    let commands = control.create_publisher::<Velocity>("/control/velocity")?;
    let drive_rx = drive.create_subscriber::<Velocity>("/control/velocity")?;

    let mut odom = Odometry::new(initial_pose(), TRACK_M).ok_or("invalid drive geometry")?;
    let mut grid = teak_mapping::new_grid(5, 3).ok_or("invalid map size")?;
    let mut velocity = Velocity::default();
    let mut tracker = None;
    let goal = Cell { x: 4, y: 0 };
    for tick in 1..=600 {
        let stamp_ms = tick * TICK_MS;
        let half_difference = velocity.angular_radps * TRACK_M / 2.0;
        publish(
            &wheels,
            WheelDelta {
                start_ms: stamp_ms - TICK_MS,
                stamp_ms,
                left_m: DT_S * (velocity.linear_mps - half_difference),
                right_m: DT_S * (velocity.linear_mps + half_difference),
            },
        )?;
        let sample = wheel_rx.try_recv().ok_or("missing wheel sample")?;
        let pose = odom.update(&sample).ok_or("invalid wheel sample")?;
        publish(&poses, pose)?;
        let pose = mapping_pose.try_recv().ok_or("missing mapping pose")?;
        // The simulated forward sensor sees one obstacle two metres away at startup.
        if tick == 1 {
            let hit = RangeHit {
                stamp_ms,
                forward_m: 2.0,
                left_m: 0.0,
            };
            teak_mapping::insert_hit(&mut grid, &pose, &hit);
            publish(&maps, grid.clone())?;
        }
        if let Some(snapshot) = map_rx.try_recv() {
            let path =
                teak_planning::plan(&snapshot, &pose, goal, 60_000).ok_or("goal unreachable")?;
            publish(&paths, path)?;
        }
        if let Some(path) = path_rx.try_recv() {
            tracker = Some(Tracker::new((*path).clone()));
        }
        let tracker = tracker.as_mut().ok_or("missing path")?;
        let pose = control_pose.try_recv().ok_or("missing control pose")?;
        publish(&commands, tracker.step(&pose, grid.version, stamp_ms, DT_S))?;
        velocity = *drive_rx.try_recv().ok_or("missing drive command")?;
        if tracker.finished() {
            println!(
                "goal reached at ({:.2}, {:.2}) after {tick} ticks, map version {}",
                pose.x, pose.y, grid.version
            );
            return Ok(());
        }
    }
    Err("simulation exceeded its tick budget".into())
}

fn write_wheels() -> Result<()> {
    let mut output = io::stdout().lock();
    let mut scratch = Vec::new();
    for tick in 1..=10 {
        let sample = WheelDelta {
            start_ms: (tick - 1) * TICK_MS,
            stamp_ms: tick * TICK_MS,
            left_m: 0.1,
            right_m: 0.1,
        };
        transport::write_message(&mut output, &ProtobufCodec, &sample, &mut scratch)?;
    }
    output.flush()?;
    Ok(())
}

fn read_odometry() -> Result<()> {
    let mut input = io::stdin().lock();
    let mut odom = Odometry::new(initial_pose(), TRACK_M).ok_or("invalid drive geometry")?;
    while let Some(sample) = transport::read_message(&mut input, &ProtobufCodec)? {
        let pose = odom.update(&sample).ok_or("invalid wheel sample")?;
        println!(
            "{} {:.3} {:.3} {:.3}",
            pose.stamp_ms, pose.x, pose.y, pose.yaw
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        None | Some("simulate") => {
            let result = simulate();
            teak_middleware::shutdown();
            result
        }
        Some("write-wheels") => write_wheels(),
        Some("read-odometry") => read_odometry(),
        _ => Err("usage: teak-robot [simulate|write-wheels|read-odometry]".into()),
    }
}
