use std::any::Any;
use std::io::Read;

use crate::control_packet::PacketType;
use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};

const DISCONNECT_PACKET_TYPE: u8 = 0x0E;
const DISCONNECT_RESERVED_BITS: u8 = 0x00;

pub struct Disconnect;

impl Disconnect {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for Disconnect {
    fn default() -> Self {
        Self::new()
    }
}

impl MQTTControlPacket for Disconnect {
    /// Returns the MQTT packet type for DISCONNECT.
    fn control_packet_type(&self) -> u8 {
        DISCONNECT_PACKET_TYPE
    }

    /// Returns the reserved bits for DISCONNECT.
    fn reserved_bits(&self) -> u8 {
        DISCONNECT_RESERVED_BITS
    }

    /// Reads a data stream and converts it into a DISCONNECT packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a data stream representing the DISCONNECT packet to decode.
    ///
    /// # Errors
    ///
    /// Returns an error if the "remaining length" is invalid.
    ///
    /// # Remarks
    ///
    /// According to MQTT specification, DISCONNECT packet has no variable header or payload.
    /// The "remaining length" should be 0.
    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, DISCONNECT_RESERVED_BITS)?;

        let remaining_length = RemainingLength::from_stream(stream)?.value();
        if remaining_length != 0 {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }

        //Check if there are more data available in the input stream.
        /*let mut additional_data = vec![];
        if let Ok(bytes_read) = stream.read_to_end(&mut additional_data) {
            if bytes_read > 0 {
                return Err(Box::new(ControlPacketError::UnexpectedData));
            }
        }*/

        // If the "remaining length" is 0, returns Disconnect
        Ok(Disconnect)
    }

    fn get_type(&self) -> PacketType {
        PacketType::Disconnect
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control_packet::MQTTControlPacket;
    use std::io::Cursor;

    #[test]
    fn test_disconnect_control_packet_type() {
        let disconnect = Disconnect::new();
        assert_eq!(
            disconnect.control_packet_type(),
            DISCONNECT_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_disconnect_reserved_bits() {
        let disconnect = Disconnect::new();
        assert_eq!(
            disconnect.reserved_bits(),
            DISCONNECT_RESERVED_BITS,
            "Los bits reservados no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_disconnect_read_from_with_valid_packet() {
        let buffer: Vec<u8> = vec![
            0xE0, // Control byte (DISCONNECT)
            0x00, // Remaining length
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let disconnect = Disconnect::read_from(buffer[0], &mut cursor);
        assert!(
            disconnect.is_ok(),
            "Se esperaba una decodificación exitosa para un paquete DISCONNECT válido."
        );
    }

    #[test]
    fn test_disconnect_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0xE0, // Control byte (DISCONNECT)
            0x01, // Remaining length != 0
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let result = Disconnect::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a la longitud restante no válida."
        );
    }

    #[test]
    fn test_disconnect_read_from_with_additional_data() {
        let buffer: Vec<u8> = vec![
            0xE0, // Control byte (DISCONNECT)
            0x00, // Remaining length
            0xFF, 0xFF, // Additional data
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let result = Disconnect::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_ok(),
            "Se esperaba una decodificación exitosa, pero hay datos adicionales en el flujo."
        );
    }

    #[test]
    fn test_disconnect_fixed_header_bytes() {
        let disconnect = Disconnect::new();
        let fixed_header = disconnect.fixed_header_bytes(0).unwrap();
        let expected_header = vec![0xE0, 0x00];
        assert_eq!(
            fixed_header, expected_header,
            "El header fijo no coincide con lo esperado."
        );
    }

    #[test]
    fn test_disconnect_write_to() {
        let disconnect = Disconnect::new();
        let mut buffer = Vec::new();
        disconnect.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0xE0, 0x00, // Fixed header
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_disconnect_as_any() {
        let disconnect = Disconnect::new();
        let any_ref = disconnect.as_any();
        assert!(
            any_ref.is::<Disconnect>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
