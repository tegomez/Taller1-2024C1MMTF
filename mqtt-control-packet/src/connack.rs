//! Module that defines and manages CONNACK packets for MQTT.
//!
//! Provides functionality for creating, encoding, and decoding CONNACK messages,
//! which are server responses to client connection requests.

use std::any::Any;
use std::io::Read;

use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};

const CONNACK_PACKET_TYPE: u8 = 0x02;
const CONNACK_RESERVED_BITS: u8 = 0x00;
const CONNACK_REMAINING_LENGTH: u32 = 2;
const RESERVED_ACKNOWLEDGE_FLAGS_MASK: u8 = 0xFE;
const SP_FLAG: u8 = 0x01;

pub mod return_code;
use return_code::ConnackReturnCode;

mod errors;
use crate::control_packet::PacketType;
use errors::ConnackError;

/// Represents a CONNACK packet in MQTT.
///
/// Includes whether the session is present and the return code
/// from the connection attempt.
pub struct Connack {
    session_present: bool,
    return_code: ConnackReturnCode,
}

impl Connack {
    /// Creates a new instance of `Connack`.
    ///
    /// # Arguments
    ///
    /// * `session_present` - Indicates whether the session is present.
    /// * `return_code` - The connection return code, determined by `ConnackReturnCode`.
    pub fn new(session_present: bool, return_code: ConnackReturnCode) -> Self {
        Connack {
            session_present,
            return_code,
        }
    }
    pub fn return_code(&self) -> ConnackReturnCode {
        self.return_code
    }
}

impl MQTTControlPacket for Connack {
    fn control_packet_type(&self) -> u8 {
        CONNACK_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        CONNACK_RESERVED_BITS
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = Vec::new();
        let flags = if self.session_present { SP_FLAG } else { 0 };

        if (self.return_code != ConnackReturnCode::Accepted) && self.session_present {
            return Err(Box::new(ConnackError::SessionPresentWhenConnectionRefused));
        }

        variable_header.push(flags);
        variable_header.push(u8::from(self.return_code));

        Ok(variable_header)
    }

    /// Reads a stream and turns it into a CONNACK packet.
    ///
    /// # Arguments
    ///
    /// * `buffer` - A reference to a byte slice representing the CONNACK packet to decode.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is too short or if the return code is invalid.
    /// .....

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, CONNACK_RESERVED_BITS)?;

        let remaining_length = RemainingLength::from_stream(stream)?.value();
        if remaining_length != CONNACK_REMAINING_LENGTH {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }

        let mut byte_buffer = [0u8; 1];
        stream
            .read_exact(&mut byte_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        let acknowledge_flags = byte_buffer[0];
        if acknowledge_flags & RESERVED_ACKNOWLEDGE_FLAGS_MASK != 0 {
            return Err(Box::new(ConnackError::NonZeroFlags));
        }
        let session_present = acknowledge_flags & SP_FLAG != 0;

        stream
            .read_exact(&mut byte_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        let return_code_byte = byte_buffer[0];
        let return_code = ConnackReturnCode::try_from(return_code_byte)?;

        if (return_code != ConnackReturnCode::Accepted) && session_present {
            return Err(Box::new(ConnackError::SessionPresentWhenConnectionRefused));
        }

        //Check if there are more data available in the input stream.
        /*let mut additional_data = vec![];
        if let Ok(bytes_read) = stream.read_to_end(&mut additional_data) {
            if bytes_read > 0 {
                return Err(Box::new(ControlPacketError::UnexpectedData));
            }
        }*/

        Ok(Self {
            session_present,
            return_code,
        })
    }

    fn get_type(&self) -> PacketType {
        PacketType::Connack
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remaining_length::RemainingLength;
    use std::io::Cursor;
    use std::io::Write;

    #[test]
    fn test_connack_encode() {
        let connack = Connack::new(true, ConnackReturnCode::Accepted);
        let mut buffer = Vec::new();
        connack.write_to(&mut buffer).unwrap();
        let expected_bytes: Vec<u8> = vec![
            0x20, // Packet type (CONNACK) and flags
            0x02, // Remaining length
            0x01, // Flags (Session Present)
            0x00, // Return code (0x00 = Connection Accepted)
        ];

        assert_eq!(
            buffer, expected_bytes,
            "La codificación de CONNACK no coincide con lo esperado."
        );
    }

    #[test]
    fn test_connack_decode() {
        let buffer: [u8; 4] = [
            0x20, // Packet type (CONNACK) and flags
            0x02, // Remaining length
            0x01, // Flags (Session Present)
            0x00, // Return code (0x00 = Connection Accepted)
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let decoded = Connack::read_from(buffer[0], &mut cursor).unwrap();

        assert!(decoded.session_present, "La sesión debería estar presente.");
        assert_eq!(
            decoded.return_code,
            ConnackReturnCode::Accepted,
            "El código de retorno debería ser 0x00 (Conexión Aceptada)."
        );
    }

    #[test]
    fn test_connack_decode_with_nonzero_flags() {
        let buffer: [u8; 4] = [
            0x20, // Packet type (CONNACK) and flags
            0x02, // Remaining length
            0x02, // Non-zero reserved flags
            0x00, // Return code (0x00 = Connection Accepted)
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connack::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "La decodificación debería fallar debido a banderas no permitidas."
        );
    }

    #[test]
    fn test_connack_decode_with_invalid_return_code() {
        let buffer: [u8; 4] = [
            0x20, // Packet type (CONNACK) and flags
            0x02, // Remaining length
            0x01, // Flags (Session Present)
            0xFF, // Invalid return code
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connack::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "La decodificación debería fallar debido a un código de retorno no válido."
        );
    }

    #[test]
    fn test_connack_decode_with_session_present_when_refused() {
        let buffer: [u8; 4] = [
            0x20, // Packet type (CONNACK) and flags
            0x02, // Remaining length
            0x01, // Flags (Session Present)
            0x01, // Return code (0x01 = Connection Refused, unacceptable protocol version)
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connack::read_from(buffer[0], &mut cursor);

        assert!(result.is_err(), "La decodificación debería fallar cuando la sesión está presente pero la conexión es rechazada.");
    }
}
