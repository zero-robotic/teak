use crate::{Topic, TopicName};
use std::{
    any::Any,
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex},
};

/// A local name registry. A name has one message type for this runtime's lifetime.
#[derive(Default)]
pub struct Runtime {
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

impl Runtime {
    pub fn topic<T: Send + Sync + 'static>(
        &self,
        name: TopicName,
    ) -> Result<Arc<Topic<T>>, TopicTypeMismatch> {
        let mut topics = self.topics.lock().unwrap();
        topics
            .entry(name.clone())
            .or_insert_with(|| Box::new(Arc::new(Topic::<T>::default())))
            .downcast_ref::<Arc<Topic<T>>>()
            .cloned()
            .ok_or(TopicTypeMismatch(name))
    }
}
