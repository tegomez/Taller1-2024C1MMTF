use std::any::Any;
use std::io::Read;

use crate::control_packet::PacketType;
use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};

const PINGRESP_PACKET_TYPE: u8 = 0x0D;
const PINGRESP_RESERVED_BITS: u8 = 0x00;

pub struct PingResp;

impl PingResp {
    /// Crea una nueva instancia de PingResp.
    pub fn new() -> Self {
        PingResp
    }
}

impl Default for PingResp {
    fn default() -> Self {
        Self::new()
    }
}
impl MQTTControlPacket for PingResp {
    /// Returns the MQTT packet type for pingresp.
    fn control_packet_type(&self) -> u8 {
        PINGRESP_PACKET_TYPE
    }
    /// Returns the reserved bits for PINGREQ.
    fn reserved_bits(&self) -> u8 {
        PINGRESP_RESERVED_BITS
    }

    /// Reads a data stream and converts it into a pingresp packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a data stream representing the pingresp packet to decode.
    ///
    /// # Errors
    ///
    /// Returns an error if the "remaining length" is invalid.
    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, PINGRESP_RESERVED_BITS)?;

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

        // If the "remaining length" is 0, returns pingresp
        Ok(PingResp)
    }

    fn get_type(&self) -> PacketType {
        PacketType::PingResp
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
    fn test_pingresp_control_packet_type() {
        let pingresp = PingResp::new();
        assert_eq!(
            pingresp.control_packet_type(),
            PINGRESP_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_pingresp_reserved_bits() {
        let pingresp = PingResp::new();
        assert_eq!(
            pingresp.reserved_bits(),
            PINGRESP_RESERVED_BITS,
            "Los bits reservados no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_pingresp_read_from_with_valid_packet() {
        let buffer: Vec<u8> = vec![
            0xD0, // Control byte (PINGRESP)
            0x00, // Remaining length
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let pingresp = PingResp::read_from(buffer[0], &mut cursor);
        assert!(
            pingresp.is_ok(),
            "Se esperaba una decodificación exitosa para un paquete PINGRESP válido."
        );
    }

    #[test]
    fn test_pingresp_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0xD0, // Control byte (PINGRESP)
            0x01, // Remaining length != 0
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let result = PingResp::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a la longitud restante no válida."
        );
    }

    #[test]
    fn test_pingresp_fixed_header_bytes() {
        let pingresp = PingResp::new();
        let fixed_header = pingresp.fixed_header_bytes(0).unwrap();
        let expected_header = vec![0xD0, 0x00];
        assert_eq!(
            fixed_header, expected_header,
            "El header fijo no coincide con lo esperado."
        );
    }

    #[test]
    fn test_pingresp_write_to() {
        let pingresp = PingResp::new();
        let mut buffer = Vec::new();
        pingresp.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0xD0, 0x00, // Fixed header
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_pingresp_as_any() {
        let pingresp = PingResp::new();
        let any_ref = pingresp.as_any();
        assert!(
            any_ref.is::<PingResp>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
