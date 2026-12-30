use crate::{TopicName, TopicTypeMismatch};

/// Writes one outgoing sample. Dropping the writer releases the connection.
pub type TransportWriter<T> = Box<dyn Fn(&T) -> Result<(), String> + Send + Sync>;

/// Connects a typed topic once. Incoming samples go directly to local queues.
pub trait Transport<T> {
    type Error: std::error::Error + From<TopicTypeMismatch> + 'static;

    fn open(
        &self,
        name: &TopicName,
        receive: Box<dyn Fn(T) + Send + Sync>,
    ) -> Result<Option<TransportWriter<T>>, Self::Error>;
}

pub struct Local;

impl<T> Transport<T> for Local {
    type Error = TopicTypeMismatch;

    fn open(
        &self,
        _: &TopicName,
        _: Box<dyn Fn(T) + Send + Sync>,
    ) -> Result<Option<TransportWriter<T>>, Self::Error> {
        Ok(None)
    }
}
