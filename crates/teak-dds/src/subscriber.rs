use crate::Frame;
use dust_dds::{
    infrastructure::instance::InstanceHandle,
    subscription::{data_reader::DataReader, data_reader_listener::DataReaderListener},
};
use prost::Message;

pub(crate) struct Listener<T> {
    pub participant: InstanceHandle,
    pub receive: Box<dyn Fn(T) + Send + Sync>,
}

impl<T: Message + Default + 'static> DataReaderListener<'_> for Listener<T> {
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
            if let Ok(frame) = sample.data()
                && let Ok(message) = T::decode(frame.payload.as_slice())
            {
                (self.receive)(message);
            }
        }
    }
}
