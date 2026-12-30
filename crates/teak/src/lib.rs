//! Shared primitives for Teak robot applications.
//!
//! ```
//! use teak::TopicName;
//!
//! let topic: TopicName = "/robot/lidar/scan".parse()?;
//! assert_eq!(topic.as_str(), "/robot/lidar/scan");
//! # Ok::<(), teak::TopicNameError>(())
//! ```

mod backend;
mod codec;
mod protobuf_codec;
mod pubsub;
mod runtime;
mod topic;
pub mod transport;

pub use backend::{Local, Transport, TransportWriter};
pub use codec::Codec;
pub use protobuf_codec::ProtobufCodec;
pub use pubsub::{Delivery, Overflow, Publisher, Subscriber, Topic};
pub use runtime::{Runtime, RuntimeBuilder, TopicTypeMismatch};
pub use topic::{TopicName, TopicNameError};
