use crate::Codec;
use bytes::Bytes;
use prost::Message;

/// Encodes and decodes raw Protobuf payloads for prost message types.
///
/// ```
/// use teak_middleware::{Codec, ProtobufCodec};
///
/// #[derive(Clone, PartialEq, prost::Message)]
/// struct RobotState {
///     #[prost(uint32, tag = "1")]
///     sequence: u32,
/// }
///
/// let state = RobotState { sequence: 42 };
/// let mut buffer = Vec::new();
/// ProtobufCodec.encode(&state, &mut buffer)?;
/// let received: RobotState = ProtobufCodec.decode(buffer.into())?;
/// assert_eq!(received, state);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct ProtobufCodec;

impl<T: Message + Default> Codec<T> for ProtobufCodec {
    type EncodeError = prost::EncodeError;
    type DecodeError = prost::DecodeError;

    fn encode(&self, message: &T, out: &mut Vec<u8>) -> Result<(), Self::EncodeError> {
        message.encode(out)
    }

    fn decode(&self, frame: Bytes) -> Result<T, Self::DecodeError> {
        T::decode(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq, Message)]
    struct Sample {
        #[prost(uint32, tag = "1")]
        value: u32,
    }

    #[test]
    fn appends_raw_payload_to_existing_buffer() {
        let mut out = vec![0xff];
        ProtobufCodec
            .encode(&Sample { value: 150 }, &mut out)
            .unwrap();
        assert_eq!(out, [0xff, 0x08, 0x96, 0x01]);
    }

    #[test]
    fn rejects_truncated_payload() {
        let result: Result<Sample, _> = ProtobufCodec.decode(Bytes::from_static(&[0x08, 0x96]));
        assert!(result.is_err());
    }
}
