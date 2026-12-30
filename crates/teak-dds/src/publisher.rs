use crate::{Frame, participant::Participant};
use dust_dds::publication::data_writer::DataWriter;
use std::sync::Arc;
use teak_middleware::FrameWriter;

pub(crate) fn outbound(participant: Arc<Participant>, writer: DataWriter<Frame>) -> FrameWriter {
    Box::new(move |payload| {
        // Keep the DDS domain alive if a publisher outlives its runtime.
        let _keep_alive = &participant;
        let frame = Frame { payload };
        writer
            .write(&frame, None)
            .map_err(|error| format!("{error:?}"))
    })
}
