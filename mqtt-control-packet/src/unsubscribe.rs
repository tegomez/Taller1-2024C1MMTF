mod errors;

use crate::control_packet::{MQTTControlPacket, PacketType};
use crate::control_packet_reader::check_reserved_flags;
use crate::errors::{ControlPacketError, ControlPacketResult};
use crate::mqtt_string::MQTTString;
use crate::remaining_length::RemainingLength;
use crate::unsubscribe::errors::UnsubscribeError;
use std::any::Any;
use std::io::Read;

const UNSUBSCRIBE_PACKET_TYPE: u8 = 0x0A;
const UNSUBSCRIBE_RESERVED_BITS: u8 = 0x00;

pub struct Unsubscribe {
    packet_identifier: u16,
    topic_filters: Vec<String>,
}

impl Unsubscribe {
    pub fn new(packet_identifier: u16, topic_filters: Vec<String>) -> Self {
        Self {
            packet_identifier,
            topic_filters,
        }
    }

    //solo se clona y se devuleve
    pub fn get_topics(&self) -> Vec<String> {
        self.topic_filters.clone()
    }
}

impl MQTTControlPacket for Unsubscribe {
    /// Returns the MQTT packet type for Unsubscribe.
    fn control_packet_type(&self) -> u8 {
        UNSUBSCRIBE_PACKET_TYPE
    }
    /// Returns the reserved bits for Unsubscribe.
    fn reserved_bits(&self) -> u8 {
        UNSUBSCRIBE_RESERVED_BITS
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

        if self.topic_filters.is_empty() {
            return Err(Box::new(UnsubscribeError::NoTopicFilter));
        }

        for topic_filter in &self.topic_filters {
            let mut filter_encoded = MQTTString::from_string_slice(topic_filter)?.as_bytes();
            payload.append(&mut filter_encoded);
        }

        Ok(payload)
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, UNSUBSCRIBE_RESERVED_BITS)?;
        //remaining length del fixed header
        let mut remaining_length = RemainingLength::from_stream(stream)?.value() as usize;

        let mut packet_id_buffer = [0u8; 2];
        stream
            .read_exact(&mut packet_id_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        remaining_length -= 2;
        //msb lsb de variable header
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);

        let mut topic_filters = vec![];
        while remaining_length > 0 {
            let filter = MQTTString::from_stream(stream)?.data().to_string();
            remaining_length -= filter.len() + 2;

            topic_filters.push(filter);
        }
        if topic_filters.is_empty() {
            return Err(Box::new(UnsubscribeError::NoTopicFilter));
        }

        if remaining_length != 0 {
            return Err(Box::new(ControlPacketError::MalformedPacket));
        }
        /*let mut additional_data = vec![];
        if let Ok(bytes_read) = stream.read_to_end(&mut additional_data) {
            if bytes_read > 0 {
                return Err(Box::new(ControlPacketError::UnexpectedData));
            }
        }*/

        Ok(Self {
            packet_identifier,
            topic_filters,
        })
    }

    fn get_type(&self) -> PacketType {
        PacketType::Unsubscribe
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
    fn test_unsubscribe_new() {
        let packet_identifier = 42;
        let topic_filters = vec!["topic/1".to_string(), "topic/2".to_string()];
        let unsubscribe = Unsubscribe::new(packet_identifier, topic_filters.clone());

        assert_eq!(unsubscribe.packet_identifier, packet_identifier);
        assert_eq!(unsubscribe.get_topics(), topic_filters);
    }

    #[test]
    fn test_unsubscribe_control_packet_type() {
        let unsubscribe = Unsubscribe::new(42, vec!["topic/1".to_string()]);
        assert_eq!(
            unsubscribe.control_packet_type(),
            UNSUBSCRIBE_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_unsubscribe_variable_header_bytes() {
        let unsubscribe = Unsubscribe::new(42, vec!["topic/1".to_string()]);
        let variable_header = unsubscribe.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x2A];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_unsubscribe_payload_bytes() {
        let topic_filters = vec!["topic/1".to_string(), "topic/2".to_string()];
        let unsubscribe = Unsubscribe::new(42, topic_filters.clone());
        let payload = unsubscribe.payload_bytes().unwrap();
        let expected_payload: Vec<u8> = vec![
            0x00, 0x07, // Length of "topic/1"
            0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x31, // "topic/1"
            0x00, 0x07, // Length of "topic/2"
            0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x32, // "topic/2"
        ];
        assert_eq!(
            payload, expected_payload,
            "El payload no coincide con lo esperado."
        );
    }

    #[test]
    fn test_unsubscribe_read_from_with_no_topic_filters() {
        let buffer: Vec<u8> = vec![
            0xA2, // Control byte (UNSUBSCRIBE)
            0x02, // Remaining length
            0x00, 0x2A, // Packet Identifier
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Unsubscribe::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a la falta de filtros de tópicos."
        );
    }

    #[test]
    fn test_unsubscribe_read_from_with_invalid_remaining_length() {
        let buffer: Vec<u8> = vec![
            0xA2, // Control byte (UNSUBSCRIBE)
            0x13, // Invalid remaining length
            0x00, 0x2A, // Packet Identifier
            0x00, 0x07, // Length of "topic/1"
            0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x31, // "topic/1"
            0x00, 0x07, // Length of "topic/2"
            0x74, 0x6F, 0x70, 0x63, 0x2F, 0x32, // "topic/2"
            0x00, // Extra byte to make length invalid
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Unsubscribe::read_from(buffer[0], &mut cursor);
        assert!(
            result.is_err(),
            "Se esperaba un error debido a un remaining length inválido."
        );
    }

    #[test]
    fn test_unsubscribe_as_any() {
        let unsubscribe = Unsubscribe::new(42, vec!["topic/1".to_string()]);
        let any_ref = unsubscribe.as_any();
        assert!(
            any_ref.is::<Unsubscribe>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
