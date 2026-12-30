# teak

Teak is a Rust workspace for robot middleware, navigation algorithms, and a simulated robot application. The middleware SDK lives in `crates/teak-middleware`. It provides `TopicName`
for absolute topic names and `Codec<T>` for encoding and decoding messages.
The built-in `ProtobufCodec` supports types implementing `prost::Message + Default`.

```rust
use teak_middleware::TopicName;

fn main() -> Result<(), teak_middleware::TopicNameError> {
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
| `teak-middleware` | Typed topic registry, local publish/subscribe, codecs and stream framing |
| `teak-dds` | Optional Dust DDS backend for named Protobuf messages |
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

## Nodes and local delivery

`Node::new` joins the process-wide default `Context`. The first node initializes
local delivery automatically. Call `teak_middleware::init()?` for eager local initialization.

```rust
let clock = teak_middleware::Node::new("clock")?;
let monitor = teak_middleware::Node::new("monitor")?;
let publisher = clock.create_publisher::<u64>("/tick")?;
let subscriber = monitor.create_subscriber::<u64>("/tick")?;
publisher.publish(42);
assert_eq!(subscriber.try_recv().as_deref(), Some(&42));
```

Node endpoints use named Protobuf types. Local delivery shares the typed value.
`create_subscriber` keeps the latest sample. Use `create_subscriber_with_options`
to set capacity and overflow policy. `teak_middleware::shutdown()` releases the process default.
Existing nodes keep their context until dropped. For an isolated registry with
arbitrary local Rust types, use `Context::new()` and `Context::topic::<T>`.

Each context binds an absolute topic name to a Rust type. Each
subscriber gets an independent bounded queue with an explicit overflow policy.
`DropOldest` keeps fresh data and `DropNewest` preserves queued samples.
Publishers share one `Arc<T>` across local receivers, report delivery and drop
counts, and allow receivers to poll via `try_recv`. The process example uses
`ProtobufCodec` at the stream boundary.

## DDS transport

Configure DDS before creating the first node or calling `teak_middleware::init()`. Build the robot with `cargo run -p teak-robot --features dds -- simulate`
to also publish and receive over DDS. The default robot build has no DDS dependency.

```rust
use teak_middleware::Node;
use teak_dds::{DdsConfig, DdsTransport};
use teak_messages::Pose;

let config = DdsConfig { domain_id: 7, ..Default::default() };
teak_middleware::init_with_transport(DdsTransport::new(config)?)?;
let node = Node::new("localization")?;
let poses = node.create_publisher::<Pose>("/localization/pose")?;
```

Nodes in the same DDS context share one participant. Peers must agree on the domain, absolute
topic name and Protobuf full name (the DDS type name). The DDS sample contains
one CDR sequence of octets holding a Protobuf payload. Defaults are domain 0,
reliable delivery, volatile durability and KeepLast(16). Allow time for discovery
before sending one-shot messages. Local delivery counts describe subscriber
queues. Check `Delivery::transport_error` for synchronous write failures.

To add a node backend, implement `teak_middleware::FrameTransport` in a separate crate. Its
`open_frame` method returns the outgoing writer and receives a callback for incoming
samples. Filter self-originated samples because Teak already delivers locally.

Run the two-process loopback test on a host with UDP multicast enabled:

```sh
cargo test --release -p teak-dds --test round_trip -- --ignored --nocapture
```

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
