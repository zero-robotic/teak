//! Shared primitives for Teak robot applications.
//!
//! ```
//! use teak_middleware::TopicName;
//!
//! let topic: TopicName = "/robot/lidar/scan".parse()?;
//! assert_eq!(topic.as_str(), "/robot/lidar/scan");
//! # Ok::<(), teak_middleware::TopicNameError>(())
//! ```

mod backend;
mod codec;
mod context;
mod node;
mod protobuf_codec;
mod pubsub;
mod topic;
pub mod transport;

pub use backend::{FrameTransport, FrameWriter, Local, Transport, TransportWriter};
pub use codec::Codec;
pub use context::{Context as Runtime, ContextBuilder as RuntimeBuilder};
pub use context::{Context, ContextBuilder, TopicTypeMismatch};
pub use node::{Node, NodeError, init, init_with_transport, shutdown};
pub use protobuf_codec::ProtobufCodec;
pub use pubsub::{Delivery, Overflow, Publisher, Subscriber, Topic};
pub use topic::{TopicName, TopicNameError};
