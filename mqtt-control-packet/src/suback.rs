use std::io::Read;

use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    remaining_length::RemainingLength,
};
use std::any::Any;

const SUBACK_PACKET_TYPE: u8 = 0x09;
const SUBACK_RESERVED_BITS: u8 = 0x00;

mod errors;
use errors::SubackError;

pub mod return_code;
use crate::control_packet::PacketType;
use return_code::SubackReturnCode;

pub struct Suback {
    packet_identifier: u16,
    return_codes: Vec<SubackReturnCode>,
}

impl Suback {
    pub fn new(packet_identifier: u16, return_codes: Vec<SubackReturnCode>) -> Self {
        Self {
            packet_identifier,
            return_codes,
        }
    }
    pub fn return_code(&self) -> SubackReturnCode {
        if let Some(&code) = self.return_codes.first() {
            code
        } else {
            // Si no hay ningún código de retorno en el vector
            SubackReturnCode::Failure
        }
    }
}

impl MQTTControlPacket for Suback {
    fn control_packet_type(&self) -> u8 {
        SUBACK_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        SUBACK_RESERVED_BITS
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = Vec::new();

        let packet_identifier_bytes = self.packet_identifier.to_be_bytes();
        variable_header.push(packet_identifier_bytes[0]);
        variable_header.push(packet_identifier_bytes[1]);

        Ok(variable_header)
    }
    fn payload_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut payload = vec![];

        if self.return_codes.is_empty() {
            return Err(Box::new(SubackError::NoReturnCode));
        }
        for return_code in &self.return_codes {
            let code = u8::from(*return_code);
            payload.push(code);
        }

        Ok(payload)
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, SUBACK_RESERVED_BITS)?;
        let mut remaining_length = RemainingLength::from_stream(stream)?.value() as usize;

        let mut packet_id_buffer = [0u8; 2];
        stream
            .read_exact(&mut packet_id_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        remaining_length -= 2;
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);

        let mut return_codes = vec![];
        let mut byte_buffer = [0u8; 1];
        while remaining_length > 0 {
            stream
                .read_exact(&mut byte_buffer)
                .map_err(ControlPacketError::NetworkError)?;
            remaining_length -= 1;
            let code = byte_buffer[0];
            let return_code = SubackReturnCode::try_from(code)?;
            return_codes.push(return_code);
        }
        if return_codes.is_empty() {
            return Err(Box::new(SubackError::NoReturnCode));
        }

        if remaining_length != 0 {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }
        /*
        let mut additional_data = vec![];
        if let Ok(bytes_read) = stream.read_to_end(&mut additional_data) {
            if bytes_read > 0 {
                return Err(Box::new(ControlPacketError::UnexpectedData));
            }
        }*/

        Ok(Self {
            packet_identifier,
            return_codes,
        })
    }

    fn get_type(&self) -> PacketType {
        PacketType::Suback
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control_packet::MQTTControlPacket;
    use crate::suback::return_code::SubackReturnCode;
    use std::io::Cursor;

    #[test]
    fn test_suback_new() {
        let packet_identifier = 42;
        let return_codes = vec![
            SubackReturnCode::SuccesQoS0,
            SubackReturnCode::SuccesQoS1,
            SubackReturnCode::SuccesQoS2,
        ];

        let suback = Suback::new(packet_identifier, return_codes.clone());

        assert_eq!(suback.packet_identifier, packet_identifier);
        assert_eq!(suback.return_codes, return_codes);
    }

    #[test]
    fn test_suback_control_packet_type() {
        let suback = Suback::new(42, vec![SubackReturnCode::SuccesQoS0]);
        assert_eq!(
            suback.control_packet_type(),
            SUBACK_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_suback_variable_header_bytes() {
        let suback = Suback::new(42, vec![SubackReturnCode::SuccesQoS0]);
        let variable_header = suback.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x2A];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_suback_payload_bytes() {
        let return_codes = vec![
            SubackReturnCode::SuccesQoS0,
            SubackReturnCode::SuccesQoS1,
            SubackReturnCode::SuccesQoS2,
        ];
        let suback = Suback::new(42, return_codes.clone());
        let payload = suback.payload_bytes().unwrap();
        let expected_payload: Vec<u8> = return_codes.iter().map(|&code| u8::from(code)).collect();
        assert_eq!(
            payload, expected_payload,
            "El payload no coincide con lo esperado."
        );
    }

    #[test]
    fn test_suback_write_to() {
        let return_codes = vec![
            SubackReturnCode::SuccesQoS0,
            SubackReturnCode::SuccesQoS1,
            SubackReturnCode::SuccesQoS2,
        ];
        let suback = Suback::new(42, return_codes.clone());
        let mut buffer = Vec::new();
        suback.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0x90, 0x05, // Fixed header
            0x00, 0x2A, // Packet Identifier
            0x00, 0x01, 0x02, // Return Codes
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_suback_read_from_with_no_return_codes() {
        let buffer: Vec<u8> = vec![
            0x90, // Control byte (SUBACK)
            0x02, // Remaining length
            0x00, 0x2A, // Packet Identifier
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Suback::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "Se esperaba un error debido a la falta de códigos de retorno."
        );
    }

    #[test]
    fn test_suback_as_any() {
        let suback = Suback::new(42, vec![SubackReturnCode::SuccesQoS0]);
        let any_ref = suback.as_any();
        assert!(
            any_ref.is::<Suback>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
