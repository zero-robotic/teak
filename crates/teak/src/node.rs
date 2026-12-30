use crate::{
    Context, FrameTransport, FrameWriter, Overflow, Publisher, Subscriber, Topic, TopicName,
    TopicNameError, TopicTypeMismatch,
};
use prost::Name;
use std::{
    fmt,
    num::NonZeroUsize,
    sync::{Arc, Mutex},
};

#[derive(Debug)]
pub enum NodeError {
    AlreadyInitialized,
    InvalidName(String),
    InvalidTopic(TopicNameError),
    TypeMismatch(TopicTypeMismatch),
    Backend(Box<dyn std::error::Error>),
}

impl From<TopicTypeMismatch> for NodeError {
    fn from(error: TopicTypeMismatch) -> Self {
        Self::TypeMismatch(error)
    }
}

impl fmt::Display for NodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyInitialized => f.write_str("the default context is already initialized"),
            Self::InvalidName(name) => write!(f, "invalid node name {name:?}"),
            Self::InvalidTopic(error) => error.fmt(f),
            Self::TypeMismatch(error) => error.fmt(f),
            Self::Backend(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for NodeError {}

type Receiver = Box<dyn Fn(Vec<u8>) + Send + Sync>;
type Open =
    dyn Fn(&TopicName, &str, Receiver) -> Result<Option<FrameWriter>, NodeError> + Send + Sync;

struct Backend(Option<Box<Open>>);

impl FrameTransport for Backend {
    type Error = NodeError;

    fn open_frame(
        &self,
        name: &TopicName,
        message_type: &str,
        receive: Receiver,
    ) -> Result<Option<FrameWriter>, NodeError> {
        match &self.0 {
            Some(open) => open(name, message_type, receive),
            None => Ok(None),
        }
    }
}

static DEFAULT: Mutex<Option<Arc<Context<Backend>>>> = Mutex::new(None);

fn default_context() -> Arc<Context<Backend>> {
    DEFAULT
        .lock()
        .unwrap()
        .get_or_insert_with(|| Arc::new(Context::builder().transport(Backend(None)).build()))
        .clone()
}

/// Initialize the local context eagerly. Node::new also initializes it on demand.
pub fn init() -> Result<(), NodeError> {
    default_context();
    Ok(())
}

/// Install a shared transport before creating the first node.
pub fn init_with_transport<B: FrameTransport + 'static>(backend: B) -> Result<(), NodeError> {
    let mut default = DEFAULT.lock().unwrap();
    if default.is_some() {
        return Err(NodeError::AlreadyInitialized);
    }
    let open = move |name: &TopicName, message_type: &str, receive: Receiver| {
        backend
            .open_frame(name, message_type, receive)
            .map_err(|error| NodeError::Backend(Box::new(error)))
    };
    *default = Some(Arc::new(
        Context::builder()
            .transport(Backend(Some(Box::new(open))))
            .build(),
    ));
    Ok(())
}

/// Detach the default context. Existing nodes retain their original context.
pub fn shutdown() {
    let previous = DEFAULT.lock().unwrap().take();
    drop(previous);
}

pub struct Node {
    name: String,
    context: Arc<Context<Backend>>,
}

impl Node {
    pub fn new(name: &str) -> Result<Self, NodeError> {
        if name.contains('/') || format!("/{name}").parse::<TopicName>().is_err() {
            return Err(NodeError::InvalidName(name.to_owned()));
        }
        Ok(Self {
            name: name.to_owned(),
            context: default_context(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn topic<T: Name + Default + 'static>(&self, name: &str) -> Result<Arc<Topic<T>>, NodeError> {
        self.context
            .topic(name.parse().map_err(NodeError::InvalidTopic)?)
    }

    pub fn create_publisher<T: Name + Default + 'static>(
        &self,
        name: &str,
    ) -> Result<Publisher<T>, NodeError> {
        Ok(self.topic(name)?.publisher())
    }

    /// Subscribe to the latest sample, replacing any queued older sample.
    pub fn create_subscriber<T: Name + Default + 'static>(
        &self,
        name: &str,
    ) -> Result<Subscriber<T>, NodeError> {
        self.create_subscriber_with_options(name, NonZeroUsize::MIN, Overflow::DropOldest)
    }

    pub fn create_subscriber_with_options<T: Name + Default + 'static>(
        &self,
        name: &str,
        capacity: NonZeroUsize,
        overflow: Overflow,
    ) -> Result<Subscriber<T>, NodeError> {
        Ok(self.topic(name)?.subscribe(capacity, overflow))
    }
}
