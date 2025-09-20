use std::any::Any;
use std::io::Read;

use crate::{
    control_packet::MQTTControlPacket, control_packet_reader::check_reserved_flags,
    errors::ControlPacketResult, mqtt_string::MQTTString, remaining_length::RemainingLength,
};

const CONNECT_PACKET_TYPE: u8 = 0x01;
const CONNECT_RESERVED_BITS: u8 = 0x00;

const PROTOCOL_NAME: &str = "MQTT";
const PROTOCOL_LEVEL: u8 = 4;
const USERNAME_FLAG_MASK: u8 = 0x80;
const PASSWORD_FLAG_MASK: u8 = 0x40;
const WILL_RETAIN_MASK: u8 = 0x20;
const WILL_QOS_MASK: u8 = 0x18;
const WILL_QOS_LAST_BIT: u8 = 3;
const WILL_FLAG_MASK: u8 = 0x04;
const CLEAN_SESSION_MASK: u8 = 0x02;
const RESERVED_FLAG_MASK: u8 = 0x01;

pub(crate) mod will;
use will::Will;

mod errors;
use crate::control_packet::PacketType;
use errors::ConnectError;

pub struct Connect {
    pub client_id: String,
    pub clean_session: bool,
    pub username: Option<String>,
    pub password: Option<String>,
    pub will: Option<Will>,
    pub keep_alive: u16,
}

impl Connect {
    pub fn new(
        client_id: String,
        clean_session: bool,
        username: Option<String>,
        password: Option<String>,
        will: Option<Will>,
        keep_alive: u16,
    ) -> Self {
        Self {
            client_id,
            clean_session,
            username,
            password,
            will,
            keep_alive,
        }
    }

    fn flags_byte(&self) -> u8 {
        let mut flags = 0;

        if self.clean_session {
            flags |= CLEAN_SESSION_MASK;
        }

        if let Some(will) = &self.will {
            flags |= WILL_FLAG_MASK;
            flags |= (will.qos() as u8) << WILL_QOS_LAST_BIT;
            if will.retain() {
                flags |= WILL_RETAIN_MASK;
            }
        }

        if self.password.is_some() {
            flags |= PASSWORD_FLAG_MASK;
        }

        if self.username.is_some() {
            flags |= USERNAME_FLAG_MASK;
        }

        flags
    }
}

impl MQTTControlPacket for Connect {
    fn control_packet_type(&self) -> u8 {
        CONNECT_PACKET_TYPE
    }

    fn reserved_bits(&self) -> u8 {
        CONNECT_RESERVED_BITS
    }

    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut variable_header = vec![];
        let mut protocol_name_encoded = MQTTString::from_string_slice(PROTOCOL_NAME)?.as_bytes();
        let flags = self.flags_byte();
        let keep_alive_bytes = self.keep_alive.to_be_bytes();

        variable_header.append(&mut protocol_name_encoded);
        variable_header.push(PROTOCOL_LEVEL);
        variable_header.push(flags);
        variable_header.push(keep_alive_bytes[0]);
        variable_header.push(keep_alive_bytes[1]);

        Ok(variable_header)
    }

    fn payload_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        let mut payload: Vec<u8> = vec![];

        let mut client_id_bytes =
            MQTTString::from_string_slice(self.client_id.as_str())?.as_bytes();
        payload.append(&mut client_id_bytes);

        if let Some(will) = &self.will {
            let mut will_message_bytes = MQTTString::from_string_slice(will.message())?.as_bytes();
            let mut will_topic_bytes = MQTTString::from_string_slice(will.topic())?.as_bytes();
            payload.append(&mut will_message_bytes);
            payload.append(&mut will_topic_bytes);
        }
        if let Some(username) = &self.username {
            let mut username_bytes = MQTTString::from_string_slice(username.as_str())?.as_bytes();
            payload.append(&mut username_bytes);
        }
        if let Some(password) = &self.password {
            let mut password_bytes = MQTTString::from_string_slice(password.as_str())?.as_bytes();
            payload.append(&mut password_bytes);
        }

        Ok(payload)
    }

    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self> {
        check_reserved_flags(control_byte, CONNECT_RESERVED_BITS)?;
        //stream.read_exact(&mut byte_buffer)?;
        //let control_byte = byte_buffer[0];
        //check_type(control_byte, CONNECT_PACKET_TYPE)?;
        //check_reserved_flags(control_byte, CONNECT_RESERVED_BITS)?;
        let _remaining_length = RemainingLength::from_stream(stream)?.value();

        let protocol = MQTTString::from_stream(stream)?;
        let protocol_name = protocol.data();
        if protocol_name != PROTOCOL_NAME {
            return Err(Box::new(ConnectError::InvalidProtocol));
        }

        let mut byte_buffer = [0u8; 1];
        stream.read_exact(&mut byte_buffer)?;
        let protocol_level = byte_buffer[0];
        if protocol_level != PROTOCOL_LEVEL {
            return Err(Box::new(ConnectError::InvalidProtocolLevel));
        }

        stream.read_exact(&mut byte_buffer)?;
        let flags = byte_buffer[0];

        if (flags & RESERVED_FLAG_MASK) != 0 {
            return Err(Box::new(ConnectError::IncorrectFlags));
        }
        let clean_session = (flags & CLEAN_SESSION_MASK) != 0;
        let will_flag = (flags & WILL_FLAG_MASK) != 0;
        let will_qos = (flags & WILL_QOS_MASK) >> WILL_QOS_LAST_BIT;
        let will_retain = (flags & WILL_RETAIN_MASK) != 0;
        if !will_flag && ((will_qos != 0) || will_retain) {
            return Err(Box::new(ConnectError::IncorrectFlags));
        }
        let password_flag = (flags & PASSWORD_FLAG_MASK) != 0;
        let username_flag = (flags & USERNAME_FLAG_MASK) != 0;
        if !username_flag && password_flag {
            return Err(Box::new(ConnectError::IncorrectFlags));
        }

        let mut keep_alive_buffer = [0u8; 2];
        stream.read_exact(&mut keep_alive_buffer)?;
        let keep_alive = u16::from_be_bytes(keep_alive_buffer);

        //PAYLOAD
        let client_id = MQTTString::from_stream(stream)?.data().to_string();
        let mut will = None;
        if will_flag {
            let will_topic = MQTTString::from_stream(stream)?.data().to_string();
            let will_message = MQTTString::from_stream(stream)?.data().to_string();
            will = Some(Will::new(will_topic, will_qos, will_retain, will_message)?);
            // está bien así o devuelvo mal el error?? --> testear.
        }
        let mut username = None;
        if username_flag {
            username = Some(MQTTString::from_stream(stream)?.data().to_string());
        }
        let mut password = None;
        if password_flag {
            password = Some(MQTTString::from_stream(stream)?.data().to_string());
        }

        let connect = Self {
            client_id,
            clean_session,
            username,
            password,
            will,
            keep_alive,
        };
        Ok(connect)
    }

    fn get_type(&self) -> PacketType {
        PacketType::Connect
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
    fn test_connect_encode() {
        let connect = Connect::new(
            "test_client".to_string(),
            true,
            Some("user".to_string()),
            Some("password".to_string()),
            None,
            60,
        );
        let mut buffer = Vec::new();
        connect.write_to(&mut buffer).unwrap();
        let expected_bytes: Vec<u8> = vec![
            0x10, // Packet type (CONNECT) and flags
            0x27, // Remaining length ajustado
            0x00, 0x04, // Protocol name length
            0x4D, 0x51, 0x54, 0x54, // Protocol name ("MQTT")
            0x04, // Protocol level
            0xC2, // Connect flags
            0x00, 0x3C, // Keep alive
            0x00, 0x0B, // Client ID length
            0x74, 0x65, 0x73, 0x74, 0x5F, 0x63, 0x6C, 0x69, 0x65, 0x6E,
            0x74, // Client ID ("test_client")
            0x00, 0x04, // Username length
            0x75, 0x73, 0x65, 0x72, // Username ("user")
            0x00, 0x08, // Password length
            0x70, 0x61, 0x73, 0x73, 0x77, 0x6F, 0x72, 0x64, // Password ("password")
        ];

        assert_eq!(
            buffer, expected_bytes,
            "La codificación de CONNECT no coincide con lo esperado."
        );
    }

    #[test]
    fn test_connect_decode() {
        let buffer: Vec<u8> = vec![
            0x10, // Packet type (CONNECT) and flags
            0x26, // Remaining length ajustado
            0x00, 0x04, // Protocol name length
            0x4D, 0x51, 0x54, 0x54, // Protocol name ("MQTT")
            0x04, // Protocol level
            0xC2, // Connect flags
            0x00, 0x3C, // Keep alive
            0x00, 0x0B, // Client ID length
            0x74, 0x65, 0x73, 0x74, 0x5F, 0x63, 0x6C, 0x69, 0x65, 0x6E,
            0x74, // Client ID ("test_client")
            0x00, 0x04, // Username length
            0x75, 0x73, 0x65, 0x72, // Username ("user")
            0x00, 0x08, // Password length
            0x70, 0x61, 0x73, 0x73, 0x77, 0x6F, 0x72, 0x64, // Password ("password")
        ];
        let mut cursor = Cursor::new(&buffer[1..]);
        let decoded = Connect::read_from(buffer[0], &mut cursor).unwrap();

        assert_eq!(
            decoded.client_id, "test_client",
            "El ID del cliente debería ser 'test_client'."
        );
        assert!(decoded.clean_session, "La sesión debería ser limpia.");
        assert_eq!(
            decoded.username.unwrap(),
            "user",
            "El nombre de usuario debería ser 'user'."
        );
        assert_eq!(
            decoded.password.unwrap(),
            "password",
            "La contraseña debería ser 'password'."
        );
        assert_eq!(decoded.keep_alive, 60, "El keep alive debería ser 60.");
    }

    #[test]
    fn test_connect_decode_invalid_protocol() {
        let buffer: Vec<u8> = vec![
            0x10, // Packet type (CONNECT) and flags
            0x18, // Remaining length
            0x00, 0x04, // Protocol name length
            0x4D, 0x51, 0x54, 0x54, // Protocol name ("MQTT")
            0x05, // Invalid protocol level
            0xC2, // Connect flags
            0x00, 0x3C, // Keep alive
            0x00, 0x0B, // Client ID length
            0x74, 0x65, 0x73, 0x74, 0x5F, 0x63, 0x6C, 0x69, 0x65, 0x6E,
            0x74, // Client ID ("test_client")
            0x00, 0x04, // Username length
            0x75, 0x73, 0x65, 0x72, // Username ("user")
            0x00, 0x08, // Password length
            0x70, 0x61, 0x73, 0x73, 0x77, 0x6F, 0x72, 0x64, // Password ("password")
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connect::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "La decodificación debería fallar debido al nivel de protocolo no válido."
        );
    }

    #[test]
    fn test_connect_decode_invalid_flags() {
        let buffer: Vec<u8> = vec![
            0x10, // Packet type (CONNECT) and flags
            0x18, // Remaining length
            0x00, 0x04, // Protocol name length
            0x4D, 0x51, 0x54, 0x54, // Protocol name ("MQTT")
            0x04, // Protocol level
            0x83, // Invalid flags
            0x00, 0x3C, // Keep alive
            0x00, 0x0B, // Client ID length
            0x74, 0x65, 0x73, 0x74, 0x5F, 0x63, 0x6C, 0x69, 0x65, 0x6E,
            0x74, // Client ID ("test_client")
            0x00, 0x04, // Username length
            0x75, 0x73, 0x65, 0x72, // Username ("user")
            0x00, 0x08, // Password length
            0x70, 0x61, 0x73, 0x73, 0x77, 0x6F, 0x72, 0x64, // Password ("password")
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connect::read_from(buffer[0], &mut cursor);

        assert!(
            result.is_err(),
            "La decodificación debería fallar debido a banderas no válidas."
        );
    }

    #[test]
    fn test_connect_decode_missing_username_with_password() {
        let buffer: Vec<u8> = vec![
            0x10, // Packet type (CONNECT) and flags
            0x18, // Remaining length
            0x00, 0x04, // Protocol name length
            0x4D, 0x51, 0x54, 0x54, // Protocol name ("MQTT")
            0x04, // Protocol level
            0xC0, // Connect flags (Password flag set but not username flag)
            0x00, 0x3C, // Keep alive
            0x00, 0x0B, // Client ID length
            0x74, 0x65, 0x73, 0x74, 0x5F, 0x63, 0x6C, 0x69, 0x65, 0x6E,
            0x74, // Client ID ("test_client")
            0x00, 0x08, // Password length
            0x70, 0x61, 0x73, 0x73, 0x77, 0x6F, 0x72, 0x64, // Password ("password")
        ];
        let mut cursor = Cursor::new(&buffer[2..]);
        let result = Connect::read_from(buffer[0], &mut cursor);

        assert!(result.is_err(), "La decodificación debería fallar debido a la falta de nombre de usuario cuando se proporciona una contraseña.");
    }
}
