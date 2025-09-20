use std::any::Any;

use std::io::{Read, Write};

use crate::{errors::ControlPacketResult, remaining_length::RemainingLength};

pub enum PacketType {
    Connect,
    Connack,
    Disconnect,
    PingResp,
    PingReq,
    Publish,
    Puback,
    Suback,
    Unsuback,
    Subscribe,
    Unsubscribe,
}

const PACKET_TYPE_LAST_BIT: u8 = 4;
// Trait for MQTT messages
pub trait MQTTControlPacket: Any {
    fn read_from(control_byte: u8, stream: &mut dyn Read) -> ControlPacketResult<Self>
    where
        Self: Sized;
    fn write_to(&self, stream: &mut dyn Write) -> ControlPacketResult<()> {
        let mut variable_header = self.variable_header_bytes()?;
        let mut payload = self.payload_bytes()?;
        let remaining_length = variable_header.len() + payload.len();
        let mut fixed_header = self.fixed_header_bytes(remaining_length as u32)?;

        let mut control_packet_bytes = Vec::with_capacity(fixed_header.len() + remaining_length);
        control_packet_bytes.append(&mut fixed_header);
        control_packet_bytes.append(&mut variable_header);
        control_packet_bytes.append(&mut payload);
        stream.write_all(&control_packet_bytes)?;

        Ok(())
    }
    fn fixed_header_bytes(&self, remaining_length: u32) -> ControlPacketResult<Vec<u8>> {
        let mut fixed_header = vec![];
        let control_byte =
            self.control_packet_type() << PACKET_TYPE_LAST_BIT | self.reserved_bits();

        let mut remaining_length_bytes = RemainingLength::from_usize(remaining_length)?.as_bytes();

        fixed_header.push(control_byte);
        fixed_header.append(&mut remaining_length_bytes);

        Ok(fixed_header)
    }
    fn control_packet_type(&self) -> u8;
    fn reserved_bits(&self) -> u8;
    fn variable_header_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        Ok(vec![])
    }
    fn payload_bytes(&self) -> ControlPacketResult<Vec<u8>> {
        Ok(vec![])
    }
    fn get_type(&self) -> PacketType;
    fn as_any(&self) -> &dyn Any;
}

impl dyn MQTTControlPacket {
    pub fn downcast_ref<T: MQTTControlPacket>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }
}
