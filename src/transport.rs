//! Length-prefixed frames on an ordered stream. Configure one message type and
//! codec per stream. Discard the stream after a framing or I/O error.
use crate::Codec;
use bytes::Bytes;
use std::io::{self, Read, Write};

pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

pub fn write_message<T, C: Codec<T>>(
    mut stream: impl Write,
    codec: &C,
    message: &T,
    scratch: &mut Vec<u8>,
) -> io::Result<()>
where
    C::EncodeError: std::error::Error + Send + Sync + 'static,
{
    scratch.clear();
    codec.encode(message, scratch).map_err(io::Error::other)?;
    if scratch.len() > MAX_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "frame too large",
        ));
    }
    stream.write_all(&(scratch.len() as u32).to_be_bytes())?;
    stream.write_all(scratch)
}

/// Returns None only at a clean frame boundary at end of stream.
pub fn read_message<T, C: Codec<T>>(mut stream: impl Read, codec: &C) -> io::Result<Option<T>>
where
    C::DecodeError: std::error::Error + Send + Sync + 'static,
{
    let mut header = [0; 4];
    loop {
        match stream.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            result => {
                result?;
                break;
            }
        }
    }
    stream.read_exact(&mut header[1..])?;
    let size = u32::from_be_bytes(header) as usize;
    if size > MAX_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "frame too large",
        ));
    }
    let mut frame = vec![0; size];
    stream.read_exact(&mut frame)?;
    codec
        .decode(Bytes::from(frame))
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
