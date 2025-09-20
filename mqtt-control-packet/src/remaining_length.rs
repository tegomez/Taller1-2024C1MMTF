use std::io::Read;

use super::errors::{ControlPacketError, ControlPacketResult};

const MAX_LEN: u32 = 268425455;
const MAX_MULTIPLIER: u32 = 128 * 128 * 128;

pub struct RemainingLength {
    value: u32,
}

impl RemainingLength {
    pub fn from_usize(value: u32) -> Result<Self, ControlPacketError> {
        if value > MAX_LEN {
            return Err(ControlPacketError::MaxRemainingLengthExceded);
        }

        Ok(Self { value })
    }

    pub fn from_stream(stream: &mut dyn Read) -> ControlPacketResult<Self> {
        let mut multiplier: u32 = 1;
        let mut value: u32 = 0;
        loop {
            let mut buffer = [0u8; 1];
            stream
                .read_exact(&mut buffer)
                .map_err(ControlPacketError::NetworkError)?;
            let byte = buffer[0];

            value += (byte & 127) as u32 * multiplier;
            multiplier *= 128;

            if (byte & 128) == 0 {
                //there is no continuation bit
                break;
            }
            if multiplier > MAX_MULTIPLIER {
                //remaining length cannot be more than 4 bytes
                return Err(Box::new(ControlPacketError::MalformedRemainingLength));
            }
        }

        let remaining_length = RemainingLength { value };
        Ok(remaining_length)
    }

    pub fn as_bytes(&self) -> Vec<u8> {
        let mut length = self.value;
        let mut remaining_length_bytes = vec![];
        loop {
            let mut encoded_byte = length % 128;
            length /= 128;
            if length > 0 {
                encoded_byte |= 128;
            }
            remaining_length_bytes.push(encoded_byte as u8);
            if length == 0 {
                break;
            }
        }

        remaining_length_bytes
    }

    pub fn value(&self) -> u32 {
        self.value
    }
}
