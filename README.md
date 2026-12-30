# teak

Teak is a Rust workspace for robot middleware, navigation algorithms, and a simulated robot application. The middleware SDK lives in `crates/teak`. It provides `TopicName`
for absolute topic names and `Codec<T>` for encoding and decoding messages.
The built-in `ProtobufCodec` supports types implementing `prost::Message + Default`.

```rust
use teak::TopicName;

fn main() -> Result<(), teak::TopicNameError> {
    let topic: TopicName = "/robot/lidar/scan".parse()?;
    println!("{topic}");
    Ok(())
}
```

Names begin with a slash and contain one or more nonempty segments. Each
segment starts with an ASCII letter or underscore and continues with ASCII
letters, digits, or underscores. Parsing preserves the original spelling.
For example, `/robot_1/pose` is valid, while `/robot//pose` and `/1robot` are rejected.

## Workspace

Building `teak-messages` requires `protoc` on PATH or a `PROTOC` environment
variable pointing to the compiler. Keep one message per file in [proto/](crates/teak-messages/proto).
Cargo generates a matching Rust file for each schema in `OUT_DIR`.

| Package | Responsibility |
| --- | --- |
| `teak` | Typed topic registry, local publish/subscribe, codecs and stream framing |
| `teak-messages` | Shared contracts, including planar poses, wheel travel, grid snapshots and waypoint paths |
| `teak-localization` | Integrate contiguous differential-drive wheel intervals into odometry |
| `teak-grid` | Convert coordinates and query grid occupancy |
| `teak-mapping` | Create grids and mark occupied cells from time-matched range hits |
| `teak-planning` | Find a shortest four-connected grid path around marked cells |
| `teak-control` | Track cell centres with bounded linear and angular velocity |
| `teak-robot` | Connect the libraries to simulated devices and run the process examples |

The algorithm crates depend on the shared contracts and run without a middleware
runtime. The robot app owns topic wiring and scheduling. The simulation uses a
100 ms logical clock, a point robot, static obstacles and one-metre cells in
the odometry frame. Unknown cells are traversable. The tracker commands zero
velocity on an expired path, a changed map version or stale odometry.

## Run

```sh
cargo run -p teak-robot -- simulate
cargo run --example pubsub
cargo test --workspace
```

The simulation drives from (0.5, 0.5) to (4.5, 0.5) around an observed obstacle.
To send ten wheel samples between two processes over an OS pipe, run:

```sh
cargo build -p teak-robot
target/debug/teak-robot write-wheels | target/debug/teak-robot read-odometry
```

The receiver prints sample time in milliseconds, x and y in metres, and yaw in
radians. Each stream uses one agreed message type and codec. A four-byte
big-endian length precedes each payload, capped at 16 MiB. Clean EOF ends the
stream. Truncated frames and malformed payloads report errors.

## Local delivery

`Runtime::topic::<T>` binds an absolute topic name to a Rust type. Each
subscriber gets an independent bounded queue with an explicit overflow policy.
`DropOldest` keeps fresh data and `DropNewest` preserves queued samples.
Publishers share one `Arc<T>` across local receivers, report delivery and drop
counts, and allow receivers to poll via `try_recv`. The process example uses
`ProtobufCodec` at the stream boundary.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
