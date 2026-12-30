use crate::{Local, Topic, TopicName, Transport};
use std::{
    any::Any,
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex},
};

/// A typed topic registry. A name has one message type for this runtime's lifetime.
pub struct Runtime<B = Local> {
    backend: B,
    topics: Mutex<HashMap<TopicName, Box<dyn Any + Send + Sync>>>,
}

#[derive(Debug)]
pub struct TopicTypeMismatch(pub TopicName);

impl fmt::Display for TopicTypeMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "topic {} already has a different message type", self.0)
    }
}

impl std::error::Error for TopicTypeMismatch {}

pub struct RuntimeBuilder<B>(B);

impl RuntimeBuilder<Local> {
    pub fn transport<B>(self, backend: B) -> RuntimeBuilder<B> {
        RuntimeBuilder(backend)
    }
}

impl<B> RuntimeBuilder<B> {
    pub fn build(self) -> Runtime<B> {
        Runtime {
            backend: self.0,
            topics: Mutex::default(),
        }
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    pub fn new() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> RuntimeBuilder<Local> {
        RuntimeBuilder(Local)
    }
}

impl<B> Runtime<B> {
    pub fn topic<T: Send + Sync + 'static>(
        &self,
        name: TopicName,
    ) -> Result<Arc<Topic<T>>, B::Error>
    where
        B: Transport<T>,
    {
        let mut topics = self.topics.lock().unwrap();
        if let Some(topic) = topics.get(&name) {
            return topic
                .downcast_ref::<Arc<Topic<T>>>()
                .cloned()
                .ok_or_else(|| TopicTypeMismatch(name).into());
        }
        let topic = Arc::new(Topic::connect(&self.backend, &name)?);
        topics.insert(name, Box::new(topic.clone()));
        Ok(topic)
    }
}
