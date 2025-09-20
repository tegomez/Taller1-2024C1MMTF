use crate::connack::Connack;
use crate::connect::Connect;
use crate::control_packet::MQTTControlPacket;
use crate::disconnect::Disconnect;
use crate::errors::{ControlPacketError, ControlPacketResult};
use crate::pingreq::PingReq;
use crate::pingresp::PingResp;
use crate::puback::Puback;
use crate::publish::Publish;
use crate::suback::Suback;
use crate::subscribe::Subscribe;
use crate::unsuback::Unsuback;
use crate::unsubscribe::Unsubscribe;
use std::io::{ErrorKind, Read};
use std::sync::mpsc::RecvTimeoutError;

const PACKET_TYPE_MASK: u8 = 0xF0;
const BYTE_PACKET_TYPE_SHIFT: u8 = 4;
const PACKET_FLAGS_MASK: u8 = 0x0F;

const SUSCRIBE_RESERVED_BITS: u8 = 0x02;
const SUSCRIBE_PACKET_TYPE: u8 = 0x08;
const PUBLISH_PACKET_TYPE: u8 = 0x03;
const PUBACK_RESERVED_BITS: u8 = 0x00;
const SUBACK_RESERVED_BITS: u8 = 0x00;
const CONNECT_PACKET_TYPE: u8 = 0x01;
const CONNACK_PACKET_TYPE: u8 = 0x02;
const SUBACK_PACKET_TYPE: u8 = 0x09;
const UNSUBSCRIBE_RESERVED_BITS: u8 = 0x00;
const DISCONNECT_RESERVED_BITS: u8 = 0x00;
const PINGREQ_RESERVED_BITS: u8 = 0x00;
const PINGRESP_RESERVED_BITS: u8 = 0x00;
const UNSUBACK_RESERVED_BITS: u8 = 0x00;
const DISCONNECT_PACKET_TYPE: u8 = 0x0E;
const PINGREQ_PACKET_TYPE: u8 = 0x0C;
const PUBACK_PACKET_TYPE: u8 = 0x04;
const UNSUBSCRIBE_PACKET_TYPE: u8 = 0x0A;
const PINGRESP_PACKET_TYPE: u8 = 0x0D;
const UNSUBACK_PACKET_TYPE: u8 = 0x0B;

pub fn check_reserved_flags(
    control_byte: u8,
    expected_flags: u8,
) -> Result<(), ControlPacketError> {
    let byte_flags = control_byte & PACKET_FLAGS_MASK;

    if byte_flags != expected_flags {
        Err(ControlPacketError::InvalidReservedFlags)
    } else {
        Ok(())
    }
}

#[allow(dead_code)]
pub fn get_control_packet(
    stream: &mut dyn Read,
) -> ControlPacketResult<Box<dyn MQTTControlPacket>> {
    let mut byte_buffer = [0u8; 1];
    match stream.read_exact(&mut byte_buffer) {
        Ok(_) => {}
        Err(e) => {
            return match e.kind() {
                ErrorKind::WouldBlock => Err(Box::new(RecvTimeoutError::Timeout)),
                _ => Err(Box::new(RecvTimeoutError::Disconnected)),
            }
        }
    }

    let control_byte = byte_buffer[0];
    let byte_packet_type = (control_byte & PACKET_TYPE_MASK) >> BYTE_PACKET_TYPE_SHIFT;

    match byte_packet_type {
        CONNECT_PACKET_TYPE => {
            let connect = Connect::read_from(control_byte, stream)?;
            Ok(Box::new(connect))
        }
        CONNACK_PACKET_TYPE => {
            let connack = Connack::read_from(control_byte, stream)?;
            Ok(Box::new(connack))
        }
        PUBLISH_PACKET_TYPE => {
            let publish = Publish::read_from(control_byte, stream)?;
            Ok(Box::new(publish))
        }
        SUSCRIBE_PACKET_TYPE => {
            check_reserved_flags(control_byte, SUSCRIBE_RESERVED_BITS)?;
            let subscribe = Subscribe::read_from(control_byte, stream)?;
            Ok(Box::new(subscribe))
        }
        PUBACK_PACKET_TYPE => {
            check_reserved_flags(control_byte, PUBACK_RESERVED_BITS)?;
            let puback = Puback::read_from(control_byte, stream)?;
            Ok(Box::new(puback))
        }
        SUBACK_PACKET_TYPE => {
            check_reserved_flags(control_byte, SUBACK_RESERVED_BITS)?;
            let suback = Suback::read_from(control_byte, stream)?;
            Ok(Box::new(suback))
        }
        UNSUBSCRIBE_PACKET_TYPE => {
            check_reserved_flags(control_byte, UNSUBSCRIBE_RESERVED_BITS)?;
            let unsubscribe = Unsubscribe::read_from(control_byte, stream)?;
            Ok(Box::new(unsubscribe))
        }
        DISCONNECT_PACKET_TYPE => {
            check_reserved_flags(control_byte, DISCONNECT_RESERVED_BITS)?;
            let disconnect = Disconnect::read_from(control_byte, stream)?;
            Ok(Box::new(disconnect))
        }
        PINGREQ_PACKET_TYPE => {
            check_reserved_flags(control_byte, PINGREQ_RESERVED_BITS)?;
            let pingreq = PingReq::read_from(control_byte, stream)?;
            Ok(Box::new(pingreq))
        }
        PINGRESP_PACKET_TYPE => {
            check_reserved_flags(control_byte, PINGRESP_RESERVED_BITS)?;
            let pingresp = PingResp::read_from(control_byte, stream)?;
            Ok(Box::new(pingresp))
        }
        UNSUBACK_PACKET_TYPE => {
            check_reserved_flags(control_byte, UNSUBACK_RESERVED_BITS)?;
            let unsuback = Unsuback::read_from(control_byte, stream)?;
            Ok(Box::new(unsuback))
        }
        _ => Err(Box::new(ControlPacketError::InvalidType)),
    }
}
