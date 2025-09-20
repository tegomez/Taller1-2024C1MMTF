use std::any::Any;
use std::io::Read;

use crate::control_packet::PacketType;
use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};

const PUBACK_PACKET_TYPE: u8 = 0x04;
const PUBACK_RESERVED_BITS: u8 = 0x00;
const PUBACK_REMAINING_LENGTH: u32 = 2;

pub struct Puback {
    packet_identifier: u16,
}

impl Puback {
    pub fn new(packet_identifier: u16) -> Self {
        Puback { packet_identifier }
    }
}

impl MQTTControlPacket for Puback {
    fn control_packet_type(&self) -> u8 {
        PUBACK_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        PUBACK_RESERVED_BITS
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, PUBACK_RESERVED_BITS)?;

        let remaining_length = RemainingLength::from_stream(stream)?.value();
        if remaining_length != PUBACK_REMAINING_LENGTH {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }

        let mut packet_id_buffer = [0u8; 2];
        stream
            .read_exact(&mut packet_id_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);
        /*
        let mut additional_data = vec![];
        if let Ok(bytes_read) = stream.read_to_end(&mut additional_data) {
            if bytes_read > 0 {
                return Err(Box::new(ControlPacketError::UnexpectedData));
            }
        }*/

        Ok(Self { packet_identifier })
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = Vec::new();

        let packet_identifier_bytes = self.packet_identifier.to_be_bytes();
        variable_header.push(packet_identifier_bytes[0]);
        variable_header.push(packet_identifier_bytes[1]);

        Ok(variable_header)
    }

    fn get_type(&self) -> PacketType {
        PacketType::Puback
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
    fn test_puback_control_packet_type() {
        let puback = Puback::new(1);
        assert_eq!(
            puback.control_packet_type(),
            PUBACK_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_puback_reserved_bits() {
        let puback = Puback::new(1);
        assert_eq!(
            puback.reserved_bits(),
            PUBACK_RESERVED_BITS,
            "Los bits reservados no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_puback_read_from_with_valid_packet() {
        let buffer: Vec<u8> = vec![
            0x40, // Control byte (PUBACK)
            0x02, // Remaining length
            0x00, 0x01, // Packet Identifier
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        match Puback::read_from(buffer[0], &mut cursor) {
            Ok(puback) => {
                assert_eq!(
                    puback.packet_identifier, 1,
                    "El identificador de paquete no coincide con lo esperado."
                );
            }
            Err(e) => {
                panic!("Se esperaba una decodificación exitosa para un paquete PUBACK válido, pero se obtuvo un error: {:?}", e);
            }
        }
    }

    #[test]
    fn test_puback_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0x40, // Control byte (PUBACK)
            0x01, // Remaining length != 2
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let result = Puback::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a la longitud restante no válida."
        );
    }

    #[test]
    fn test_puback_variable_header_bytes() {
        let puback = Puback::new(1);
        let variable_header = puback.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x01];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_puback_write_to() {
        let puback = Puback::new(1);
        let mut buffer = Vec::new();
        puback.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0x40, 0x02, // Fixed header
            0x00, 0x01, // Packet Identifier
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_puback_as_any() {
        let puback = Puback::new(1);
        let any_ref = puback.as_any();
        assert!(
            any_ref.is::<Puback>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
