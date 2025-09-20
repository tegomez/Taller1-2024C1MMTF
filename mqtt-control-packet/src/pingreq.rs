use std::any::Any;
use std::io::Read;

use crate::control_packet::PacketType;
use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};

const PINGREQ_PACKET_TYPE: u8 = 0x0C;
const PINGREQ_RESERVED_BITS: u8 = 0x00;

pub struct PingReq;

impl PingReq {
    /// Crea una nueva instancia de PingReq.
    pub fn new() -> Self {
        PingReq
    }
}

impl Default for PingReq {
    fn default() -> Self {
        Self::new()
    }
}

impl MQTTControlPacket for PingReq {
    /// Returns the MQTT packet type for PINGREQ.
    fn control_packet_type(&self) -> u8 {
        PINGREQ_PACKET_TYPE
    }
    /// Returns the reserved bits for PINGREQ.
    fn reserved_bits(&self) -> u8 {
        PINGREQ_RESERVED_BITS
    }

    /// Reads a data stream and converts it into a PINGREQ packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a data stream representing the PINGREQ packet to decode.
    ///
    /// # Errors
    ///
    /// Returns an error if the "remaining length" is invalid.
    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, PINGREQ_RESERVED_BITS)?;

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

        // If the "remaining length" is 0, returns PingReq
        Ok(PingReq)
    }

    fn get_type(&self) -> PacketType {
        PacketType::PingReq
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
    fn test_pingreq_control_packet_type() {
        let pingreq = PingReq::new();
        assert_eq!(
            pingreq.control_packet_type(),
            PINGREQ_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_pingreq_reserved_bits() {
        let pingreq = PingReq::new();
        assert_eq!(
            pingreq.reserved_bits(),
            PINGREQ_RESERVED_BITS,
            "Los bits reservados no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_pingreq_read_from_with_valid_packet() {
        let buffer: Vec<u8> = vec![
            0xC0, // Control byte (PINGREQ)
            0x00, // Remaining length
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let pingreq = PingReq::read_from(buffer[0], &mut cursor);
        assert!(
            pingreq.is_ok(),
            "Se esperaba una decodificación exitosa para un paquete PINGREQ válido."
        );
    }

    #[test]
    fn test_pingreq_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0xC0, // Control byte (PINGREQ)
            0x01, // Remaining length != 0
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let result = PingReq::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a la longitud restante no válida."
        );
    }

    #[test]
    fn test_pingreq_fixed_header_bytes() {
        let pingreq = PingReq::new();
        let fixed_header = pingreq.fixed_header_bytes(0).unwrap();
        let expected_header = vec![0xC0, 0x00];
        assert_eq!(
            fixed_header, expected_header,
            "El header fijo no coincide con lo esperado."
        );
    }

    #[test]
    fn test_pingreq_write_to() {
        let pingreq = PingReq::new();
        let mut buffer = Vec::new();
        pingreq.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0xC0, 0x00, // Fixed header
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_pingreq_as_any() {
        let pingreq = PingReq::new();
        let any_ref = pingreq.as_any();
        assert!(
            any_ref.is::<PingReq>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
