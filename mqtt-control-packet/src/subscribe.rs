use std::any::Any;
use std::io::Read;

use crate::{
    control_packet::MQTTControlPacket,
    control_packet_reader::check_reserved_flags,
    errors::{ControlPacketError, ControlPacketResult},
    mqtt_string::MQTTString,
    remaining_length::RemainingLength,
};

const SUSCRIBE_PACKET_TYPE: u8 = 0x08;
const SUSCRIBE_RESERVED_FLAGS: u8 = 0x02;

const REQUESTED_QOS_HIGHER_BITS_MASK: u8 = 0b11111100;

mod errors;
use errors::SubscribeError;

pub mod pair_filter_qos;
use crate::control_packet::PacketType;
use pair_filter_qos::FilterWithQoS;

pub struct Subscribe {
    packet_identifier: u16,
    topic_filters: Vec<FilterWithQoS>,
}

impl Subscribe {
    pub fn new(packet_identifier: u16, topic_filters: Vec<FilterWithQoS>) -> Self {
        Self {
            packet_identifier,
            topic_filters,
        }
    }

    pub fn get_topics(&self) -> Vec<String> {
        self.topic_filters
            .iter()
            .map(|filter| filter.filter().to_string())
            .collect()
    }
    pub fn packet_identifier(&self) -> u16 {
        self.packet_identifier
    }

    fn check_requested_qos_bits(qos_bytes: u8) -> Result<(), SubscribeError> {
        let higher_bits = qos_bytes & REQUESTED_QOS_HIGHER_BITS_MASK;
        if higher_bits != 0 {
            return Err(SubscribeError::InvalidRequestedQoSBits);
        }
        Ok(())
    }
}

impl MQTTControlPacket for Subscribe {
    fn control_packet_type(&self) -> u8 {
        SUSCRIBE_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        SUSCRIBE_RESERVED_FLAGS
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
            return Err(Box::new(SubscribeError::NoTopicFilter));
        }

        for topic_filter in &self.topic_filters {
            let mut filter_encoded =
                MQTTString::from_string_slice(topic_filter.filter())?.as_bytes();
            let qos = u8::from(topic_filter.qos());

            payload.append(&mut filter_encoded);
            payload.push(qos);
        }

        Ok(payload)
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, SUSCRIBE_RESERVED_FLAGS)?;
        let mut remaining_length = RemainingLength::from_stream(stream)?.value() as usize;

        let mut packet_id_buffer = [0u8; 2];
        stream
            .read_exact(&mut packet_id_buffer)
            .map_err(ControlPacketError::NetworkError)?;
        remaining_length -= 2;
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);

        let mut topic_filters = vec![];
        let mut byte_buffer = [0u8; 1];
        while remaining_length > 0 {
            let filter = MQTTString::from_stream(stream)?.data().to_string();
            remaining_length -= filter.len() + 2;

            stream
                .read_exact(&mut byte_buffer)
                .map_err(ControlPacketError::NetworkError)?;
            remaining_length -= 1;
            let qos_byte = byte_buffer[0];
            Self::check_requested_qos_bits(qos_byte)?;

            let topic_filter = FilterWithQoS::new(filter, qos_byte)?;
            topic_filters.push(topic_filter);
        }
        if topic_filters.is_empty() {
            return Err(Box::new(SubscribeError::NoTopicFilter));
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
        PacketType::Subscribe
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control_packet::MQTTControlPacket;
    use crate::qos::QoS;
    use crate::subscribe::pair_filter_qos::FilterWithQoS;
    use std::io::Cursor;

    #[test]
    fn test_subscribe_new() {
        let packet_identifier = 42;
        let topic_filters = vec![
            FilterWithQoS::new("topic/1".to_string(), QoS::AtMostOnce.into()).unwrap(),
            FilterWithQoS::new("topic/2".to_string(), QoS::AtLeastOnce.into()).unwrap(),
        ];

        let subscribe = Subscribe::new(packet_identifier, topic_filters.clone());

        assert_eq!(subscribe.packet_identifier, packet_identifier);
        assert_eq!(subscribe.topic_filters, topic_filters);
    }

    #[test]
    fn test_subscribe_control_packet_type() {
        let subscribe = Subscribe::new(42, vec![]);
        assert_eq!(
            subscribe.control_packet_type(),
            SUSCRIBE_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_subscribe_variable_header_bytes() {
        let subscribe = Subscribe::new(42, vec![]);
        let variable_header = subscribe.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x2A];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_subscribe_payload_bytes() {
        let topic_filters = vec![
            FilterWithQoS::new("topic/1".to_string(), QoS::AtMostOnce.into()).unwrap(),
            FilterWithQoS::new("topic/2".to_string(), QoS::AtLeastOnce.into()).unwrap(),
        ];
        let subscribe = Subscribe::new(42, topic_filters.clone());
        let payload = subscribe.payload_bytes().unwrap();
        let expected_payload = vec![
            0x00, 0x07, 0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x31, 0x00, // "topic/1" con QoS 0
            0x00, 0x07, 0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x32, 0x01, // "topic/2" con QoS 1
        ];
        assert_eq!(
            payload, expected_payload,
            "El payload no coincide con lo esperado."
        );
    }

    #[test]
    fn test_subscribe_write_to() {
        let topic_filters = vec![
            FilterWithQoS::new("topic/1".to_string(), QoS::AtMostOnce.into()).unwrap(),
            FilterWithQoS::new("topic/2".to_string(), QoS::AtLeastOnce.into()).unwrap(),
        ];
        let subscribe = Subscribe::new(42, topic_filters.clone());
        let mut buffer = Vec::new();
        subscribe.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0x82, 0x16, // Fixed header
            0x00, 0x2A, // Packet Identifier
            0x00, 0x07, 0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x31, 0x00, // "topic/1" con QoS 0
            0x00, 0x07, 0x74, 0x6F, 0x70, 0x69, 0x63, 0x2F, 0x32, 0x01, // "topic/2" con QoS 1
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_subscribe_as_any() {
        let subscribe = Subscribe::new(42, vec![]);
        let any_ref = subscribe.as_any();
        assert!(
            any_ref.is::<Subscribe>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
