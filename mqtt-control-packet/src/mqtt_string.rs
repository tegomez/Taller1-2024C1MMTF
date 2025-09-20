use std::io::Read;

use super::errors::{ControlPacketError, ControlPacketResult};

const MAX_LEN: usize = 65535;

pub struct MQTTString {
    data: String,
}

impl MQTTString {
    pub fn from_string_slice(string: &str) -> Result<Self, ControlPacketError> {
        if string.len() > MAX_LEN {
            return Err(ControlPacketError::MaxMQTTStringLengthExceded);
        }

        Ok(Self {
            data: string.to_string(),
        })
    }

    pub fn from_stream(stream: &mut dyn Read) -> ControlPacketResult<Self> {
        let mut len_buffer = [0u8; 2];
        stream.read_exact(&mut len_buffer)?;
        let size = u16::from_be_bytes(len_buffer) as usize;

        let mut string_buffer = vec![0; size];
        stream.read_exact(&mut string_buffer)?;

        let str = std::str::from_utf8(&string_buffer)?;
        let mqtt_string = MQTTString {
            data: str.to_owned(),
        };
        Ok(mqtt_string)
    }

    pub fn data(&self) -> &str {
        &self.data
    }

    pub fn as_bytes(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(self.data.len() + 2);
        let length_encoded = self.data.len().to_be_bytes();
        //el MSB será el número que quede a la izquierda (posición 6) y el LSB el de la derecha (posición 7).
        encoded.push(length_encoded[6]);
        encoded.push(length_encoded[7]);
        for byte in self.data.as_bytes() {
            encoded.push(*byte);
        }

        encoded
    }
}
