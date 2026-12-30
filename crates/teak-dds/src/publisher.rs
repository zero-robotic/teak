use crate::{Frame, participant::Participant};
use dust_dds::publication::data_writer::DataWriter;
use prost::Message;
use std::sync::Arc;
use teak::TransportWriter;

pub(crate) fn outbound<T: Message>(
    participant: Arc<Participant>,
    writer: DataWriter<Frame>,
) -> TransportWriter<T> {
    Box::new(move |message| {
        // Keep the DDS domain alive if a publisher outlives its runtime.
        let _keep_alive = &participant;
        let frame = Frame {
            payload: message.encode_to_vec(),
        };
        writer
            .write(&frame, None)
            .map_err(|error| format!("{error:?}"))
    })
}
