use std::{error, fmt};

pub type ControlPacketResult<T> = std::result::Result<T, Box<dyn error::Error>>;

/// Errores posibles en el procesamiento de un paquete de control.
#[derive(Debug)]
pub enum ControlPacketError {
    MaxMQTTStringLengthExceded,
    MaxRemainingLengthExceded,
    MalformedPacket,
    InvalidType,
    InvalidReservedFlags,
    MalformedRemainingLength,
    InvalidQoSLevel,
    UnexpectedData,
    NetworkError(std::io::Error),
}

impl fmt::Display for ControlPacketError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ControlPacketError::MaxMQTTStringLengthExceded => {
                write!(f, "UTF-8 String maximum length exceded")
            }
            ControlPacketError::MaxRemainingLengthExceded => {
                write!(f, "Maximum Packet's Remaining length exceded")
            }
            ControlPacketError::MalformedPacket => {
                write!(f, "Malformed packet")
            }
            ControlPacketError::InvalidType => {
                write!(f, "Invalid control packet type")
            }
            ControlPacketError::InvalidReservedFlags => {
                write!(f, "Invalid control packet reserved flags")
            }
            ControlPacketError::MalformedRemainingLength => {
                write!(f, "Malformed remaining length in control packet")
            }
            ControlPacketError::InvalidQoSLevel => {
                write!(f, "Invalid QoS level")
            }
            ControlPacketError::UnexpectedData => {
                write!(f, "Unexpected data received")
            }
            ControlPacketError::NetworkError(err) => {
                write!(f, "Network error ({}) ocurred", err)
            }
        }
    }
}

impl error::Error for ControlPacketError {}
