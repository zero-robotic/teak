//! DDS transport for named Protobuf messages.
mod participant;
mod publisher;
mod qos;
mod subscriber;

use dust_dds::{
    infrastructure::{
        error::DdsError,
        qos::QosKind,
        status::{NO_STATUS, StatusKind},
    },
    topic_definition::type_support::DdsType,
};
use participant::Participant;
pub use qos::{DdsConfig, Reliability};
use std::sync::Arc;
use teak_middleware::{FrameTransport, FrameWriter, TopicName, TopicTypeMismatch};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Topic(#[from] TopicTypeMismatch),
    #[error("DDS operation failed: {0}")]
    Dds(String),
    #[error("DDS domain ID must be between 0 and 232")]
    InvalidDomain,
}

impl From<DdsError> for Error {
    fn from(error: DdsError) -> Self {
        Self::Dds(format!("{error:?}"))
    }
}

#[derive(DdsType)]
pub(crate) struct Frame {
    payload: Vec<u8>,
}

pub struct DdsTransport {
    participant: Arc<Participant>,
    config: DdsConfig,
}

impl DdsTransport {
    pub fn new(config: DdsConfig) -> Result<Self, Error> {
        if !(0..=232).contains(&config.domain_id) {
            return Err(Error::InvalidDomain);
        }
        Ok(Self {
            participant: Arc::new(Participant::new(config.domain_id)?),
            config,
        })
    }
}

impl FrameTransport for DdsTransport {
    type Error = Error;

    fn open_frame(
        &self,
        name: &TopicName,
        message_type: &str,
        receive: Box<dyn Fn(Vec<u8>) + Send + Sync>,
    ) -> Result<Option<FrameWriter>, Error> {
        let participant = self.participant.clone();
        let topic = participant.domain.create_topic::<Frame>(
            name.as_str(),
            message_type,
            QosKind::Default,
            None,
            NO_STATUS,
        )?;
        let writer = match participant.publisher.create_datawriter::<Frame>(
            &topic,
            QosKind::Specific(self.config.writer()),
            None,
            NO_STATUS,
        ) {
            Ok(writer) => writer,
            Err(error) => {
                let _ = participant.domain.delete_topic(&topic);
                return Err(error.into());
            }
        };
        let listener = subscriber::Listener {
            participant: participant.domain.get_instance_handle(),
            receive,
        };
        if let Err(error) = participant.subscriber.create_datareader::<Frame>(
            &topic,
            QosKind::Specific(self.config.reader()),
            Some(Box::new(listener)),
            &[StatusKind::DataAvailable],
        ) {
            let _ = participant.publisher.delete_datawriter(&writer);
            let _ = participant.domain.delete_topic(&topic);
            return Err(error.into());
        }

        Ok(Some(publisher::outbound(participant, writer)))
    }
}
