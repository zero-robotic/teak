use crate::{Local, Topic, TopicName, Transport};
use std::{
    any::Any,
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex},
};

/// A typed topic registry. A name has one message type for this context's lifetime.
pub struct Context<B = Local> {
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

pub struct ContextBuilder<B>(B);

impl ContextBuilder<Local> {
    pub fn transport<B>(self, backend: B) -> ContextBuilder<B> {
        ContextBuilder(backend)
    }
}

impl<B> ContextBuilder<B> {
    pub fn build(self) -> Context<B> {
        Context {
            backend: self.0,
            topics: Mutex::default(),
        }
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

impl Context {
    pub fn new() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> ContextBuilder<Local> {
        ContextBuilder(Local)
    }
}

impl<B> Context<B> {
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
