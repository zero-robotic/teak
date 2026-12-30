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

/// Object-safe wire interface used to select a backend at process startup.
pub type FrameWriter = Box<dyn Fn(Vec<u8>) -> Result<(), String> + Send + Sync>;

pub trait FrameTransport: Send + Sync {
    type Error: std::error::Error + From<TopicTypeMismatch> + 'static;

    fn open_frame(
        &self,
        name: &TopicName,
        message_type: &str,
        receive: Box<dyn Fn(Vec<u8>) + Send + Sync>,
    ) -> Result<Option<FrameWriter>, Self::Error>;
}

impl<T, B> Transport<T> for B
where
    T: prost::Name + Default + 'static,
    B: FrameTransport,
{
    type Error = B::Error;

    fn open(
        &self,
        name: &TopicName,
        receive: Box<dyn Fn(T) + Send + Sync>,
    ) -> Result<Option<TransportWriter<T>>, Self::Error> {
        let incoming = Box::new(move |bytes: Vec<u8>| {
            if let Ok(message) = T::decode(bytes.as_slice()) {
                receive(message);
            }
        });
        let Some(write) = self.open_frame(name, &T::full_name(), incoming)? else {
            return Ok(None);
        };
        Ok(Some(Box::new(move |message| {
            write(message.encode_to_vec())
        })))
    }
}
