use std::any::Any;
use std::io::Read;

use crate::{
    control_packet::MQTTControlPacket,
    errors::{ControlPacketError, ControlPacketResult},
    mqtt_string::MQTTString,
    qos::QoS,
    remaining_length::RemainingLength,
};

const PUBLISH_PACKET_TYPE: u8 = 0x03;

const RETAIN_FLAG_MASK: u8 = 0b00000001;
const QOS_FLAG_MASK: u8 = 0b00000110;
const QOS_SHIFT: u8 = 1;
const DUP_FLAG_MASK: u8 = 0b00001000;

const SINGLE_LEVEL_WILDCARD: char = '+';
const MULTILEVEL_WILDCARD: char = '#';

mod errors;
use crate::control_packet::PacketType;
use errors::PublishError;

pub struct Publish {
    app_message: Vec<u8>,
    topic_name: String,
    dup: bool,
    qos: QoS,
    retain: bool,
    packet_identifier: u16,
}

impl Publish {
    pub fn new(
        app_message: Vec<u8>,
        topic_name: String,
        dup: bool,
        qos: QoS,
        retain: bool,
        packet_identifier: u16,
    ) -> Self {
        Self {
            app_message,
            topic_name,
            dup,
            qos,
            retain,
            packet_identifier,
        }
    }

    fn check_not_wildcard_characters_in_topic_name(topic_name: &str) -> ControlPacketResult<()> {
        if topic_name.contains(SINGLE_LEVEL_WILDCARD) || topic_name.contains(MULTILEVEL_WILDCARD) {
            return Err(Box::new(PublishError::WilcardsInTopicName));
        }
        Ok(())
    }

    pub fn get_topic_name(&self) -> &str {
        &self.topic_name
    }

    pub fn get_app_message(&self) -> &[u8] {
        &self.app_message
    }
}

impl MQTTControlPacket for Publish {
    fn control_packet_type(&self) -> u8 {
        PUBLISH_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        let mut reserved_bits = 0b00000000;
        if self.retain {
            reserved_bits |= RETAIN_FLAG_MASK;
        }
        let qos = u8::from(self.qos);
        reserved_bits |= qos << QOS_SHIFT;
        if self.dup {
            reserved_bits |= DUP_FLAG_MASK;
        }

        // QoS == 0 => dup debe ser 0,
        // para considerrar el error se deve modificar función del trait!

        reserved_bits
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = vec![];
        Self::check_not_wildcard_characters_in_topic_name(&self.topic_name)?;
        let mut topic_name_encoded = MQTTString::from_string_slice(&self.topic_name)?.as_bytes();

        let packet_identifier_bytes = self.packet_identifier.to_be_bytes();

        variable_header.append(&mut topic_name_encoded);
        variable_header.push(packet_identifier_bytes[0]);
        variable_header.push(packet_identifier_bytes[1]);

        Ok(variable_header)
    }
    fn payload_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut payload = vec![];
        payload.append(&mut self.app_message.clone());
        Ok(payload)
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        let dup = control_byte & DUP_FLAG_MASK != 0;
        let qos = QoS::try_from((control_byte & QOS_FLAG_MASK) >> QOS_SHIFT)?;
        let retain = control_byte & RETAIN_FLAG_MASK != 0;
        if (qos == QoS::AtMostOnce) && dup {
            return Err(Box::new(PublishError::DupFlagWithQoS0));
        }

        let mut remaining_length = RemainingLength::from_stream(stream)?.value() as usize;

        let topic_name = MQTTString::from_stream(stream)?.data().to_string();
        Self::check_not_wildcard_characters_in_topic_name(&topic_name)?;
        remaining_length -= topic_name.len() + 2;

        let mut packet_id_buffer = [0u8; 2];
        stream.read_exact(&mut packet_id_buffer)?;
        remaining_length -= 2;
        let packet_identifier = u16::from_be_bytes(packet_id_buffer);

        let mut app_message = vec![0u8; remaining_length];
        remaining_length -= stream.read(app_message.as_mut_slice())?;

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
            app_message,
            topic_name,
            dup,
            qos,
            retain,
            packet_identifier,
        })
    }

    fn get_type(&self) -> PacketType {
        PacketType::Publish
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
    use std::io::Cursor;

    #[test]
    fn test_publish_new() {
        let app_message = vec![1, 2, 3, 4];
        let topic_name = "test/topic".to_string();
        let dup = false;
        let qos = QoS::AtMostOnce;
        let retain = false;
        let packet_identifier = 42;

        let publish = Publish::new(
            app_message.clone(),
            topic_name.clone(),
            dup,
            qos,
            retain,
            packet_identifier,
        );

        assert_eq!(publish.app_message, app_message);
        assert_eq!(publish.topic_name, topic_name);
        assert_eq!(publish.dup, dup);
        assert_eq!(publish.qos, qos);
        assert_eq!(publish.retain, retain);
        assert_eq!(publish.packet_identifier, packet_identifier);
    }

    #[test]
    fn test_publish_control_packet_type() {
        let publish = Publish::new(vec![], "test".to_string(), false, QoS::AtMostOnce, false, 0);
        assert_eq!(
            publish.control_packet_type(),
            PUBLISH_PACKET_TYPE,
            "El tipo de paquete de control no coincide con lo esperado."
        );
    }

    #[test]
    fn test_publish_variable_header_bytes() {
        let publish = Publish::new(
            vec![],
            "test".to_string(),
            false,
            QoS::AtLeastOnce,
            false,
            42,
        );
        let variable_header = publish.variable_header_bytes().unwrap();
        let expected_header = vec![0x00, 0x04, 0x74, 0x65, 0x73, 0x74, 0x00, 0x2A];
        assert_eq!(
            variable_header, expected_header,
            "El header variable no coincide con lo esperado."
        );
    }

    #[test]
    fn test_publish_payload_bytes() {
        let app_message = vec![1, 2, 3, 4];
        let publish = Publish::new(
            app_message.clone(),
            "test".to_string(),
            false,
            QoS::AtLeastOnce,
            false,
            42,
        );
        let payload = publish.payload_bytes().unwrap();
        assert_eq!(
            payload, app_message,
            "El payload no coincide con lo esperado."
        );
    }

    #[test]
    fn test_publish_write_to() {
        let publish = Publish::new(
            vec![1, 2, 3, 4],
            "test".to_string(),
            false,
            QoS::AtLeastOnce,
            false,
            42,
        );
        let mut buffer = Vec::new();
        publish.write_to(&mut buffer).unwrap();
        let expected_bytes = vec![
            0x32, 0x0C, // Fixed header
            0x00, 0x04, // Topic name length
            0x74, 0x65, 0x73, 0x74, // Topic name ("test")
            0x00, 0x2A, // Packet Identifier
            0x01, 0x02, 0x03, 0x04, // Application message
        ];
        assert_eq!(
            buffer, expected_bytes,
            "Los bytes escritos no coinciden con lo esperado."
        );
    }

    #[test]
    fn test_publish_read_from_with_wildcards() {
        let buffer: Vec<u8> = vec![
            0x32, // Control byte (PUBLISH)
            0x0C, // Remaining length
            0x00, 0x04, // Topic name length
            0x2B, 0x65, 0x73, 0x74, // Topic name ("+est")
            0x00, 0x2A, // Packet Identifier
            0x01, 0x02, 0x03, 0x04, // Application message
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Publish::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "Se esperaba un error debido al uso de comodines en el nombre del tópico."
        );
    }

    #[test]
    fn test_publish_as_any() {
        let publish = Publish::new(
            vec![1, 2, 3, 4],
            "test".to_string(),
            false,
            QoS::AtLeastOnce,
            false,
            42,
        );
        let any_ref = publish.as_any();
        assert!(
            any_ref.is::<Publish>(),
            "El método as_any no devolvió el tipo correcto."
        );
    }
}
