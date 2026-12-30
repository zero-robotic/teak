use crate::Frame;
use dust_dds::{
    infrastructure::instance::InstanceHandle,
    subscription::{data_reader::DataReader, data_reader_listener::DataReaderListener},
};

pub(crate) struct Listener {
    pub participant: InstanceHandle,
    pub receive: Box<dyn Fn(Vec<u8>) + Send + Sync>,
}

impl DataReaderListener<'_> for Listener {
    type Foo = Frame;

    fn on_data_available(&mut self, reader: DataReader<Frame>) {
        while let Ok(sample) = reader.take_next_sample() {
            let info = sample.sample_info();
            // Dust 0.12 reports the RTPS writer GUID here, while the writer's
            // local handle is a counter. The first 12 bytes identify the participant.
            if !info.valid_data
                || info.publication_handle.as_ref()[..12] == self.participant.as_ref()[..12]
            {
                continue;
            }
            if let Ok(frame) = sample.data() {
                (self.receive)(frame.payload);
            }
        }
    }
}
