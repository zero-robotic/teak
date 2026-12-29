//! Shared primitives for Teak robot applications.
//!
//! ```
//! use teak::TopicName;
//!
//! let topic: TopicName = "/robot/lidar/scan".parse()?;
//! assert_eq!(topic.as_str(), "/robot/lidar/scan");
//! # Ok::<(), teak::TopicNameError>(())
//! ```

mod codec;
mod protobuf_codec;
mod pubsub;
mod runtime;
mod topic;
pub mod transport;

pub use codec::Codec;
pub use protobuf_codec::ProtobufCodec;
pub use pubsub::{Delivery, Overflow, Publisher, Subscriber, Topic};
pub use runtime::{Runtime, TopicTypeMismatch};
pub use topic::{TopicName, TopicNameError};
