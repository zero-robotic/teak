use bytes::Bytes;

/// Converts between a typed message and its wire representation.
pub trait Codec<T> {
    type EncodeError;
    type DecodeError;

    /// Appends one message payload to `out`. The transport provides framing.
    fn encode(&self, message: &T, out: &mut Vec<u8>) -> Result<(), Self::EncodeError>;

    /// Decodes one complete message payload from the transport.
    fn decode(&self, frame: Bytes) -> Result<T, Self::DecodeError>;
}
