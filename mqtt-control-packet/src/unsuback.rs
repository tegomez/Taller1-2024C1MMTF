use crate::control_packet::{MQTTControlPacket, PacketType};
use crate::errors::{ControlPacketError, ControlPacketResult};
use crate::remaining_length::RemainingLength;
use std::any::Any;
use std::io::Read;

const UNSUBACK_PACKET_TYPE: u8 = 0x0B;
const UNSUBACK_RESERVED_FLAGS: u8 = 0x00;
const UNSUBACK_REMAINING_LENGTH: u32 = 2;

pub struct Unsuback {
    packet_identifier: u16,
}

impl Unsuback {
    /// Crea una nueva instancia de Unsuback.
    pub fn new(packet_identifier: u16) -> Self {
        Unsuback { packet_identifier }
    }
}
impl MQTTControlPacket for Unsuback {
    fn read_from(_control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self>
    where
        Self: Sized,
    {
        let remaining_length = RemainingLength::from_stream(stream)?.value();
        if remaining_length != UNSUBACK_REMAINING_LENGTH {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }

        let mut packet_id_buffer = [0u8; 2];
        stream.read_exact(&mut packet_id_buffer)?;
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);

        Ok(Self { packet_identifier })
    }

    fn control_packet_type(&self) -> u8 {
        UNSUBACK_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        UNSUBACK_RESERVED_FLAGS
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = Vec::new();

        let packet_identifier_bytes = self.packet_identifier.to_be_bytes();
        variable_header.push(packet_identifier_bytes[0]);
        variable_header.push(packet_identifier_bytes[1]);

        Ok(variable_header)
    }

    fn get_type(&self) -> PacketType {
        PacketType::Unsuback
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
    fn test_unsuback_new() {
        let packet_identifier = 42;
        let unsuback = Unsuback::new(packet_identifier);
        assert_eq!(unsuback.packet_identifier, packet_identifier);
    }

    #[test]
    fn test_unsuback_control_packet_type() {
        let unsuback = Unsuback::new(42);
        assert_eq!(
            unsuback.control_packet_type(),
            UNSUBACK_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_unsuback_variable_header_bytes() {
        let unsuback = Unsuback::new(42);
        let variable_header = unsuback.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x2A];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_unsuback_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0xB0, // Control byte (UNSUBACK)
            0x03, // Invalid remaining length
            0x00, 0x2A, 0x00, // Packet Identifier with extra byte
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Unsuback::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a un remaining length inválido."
        );
    }

    #[test]
    fn test_unsuback_as_any() {
        let unsuback = Unsuback::new(42);
        let any_ref = unsuback.as_any();
        assert!(
            any_ref.is::<Unsuback>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
