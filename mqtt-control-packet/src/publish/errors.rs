use std::{error, fmt};

/// Errores posibles en el procesamiento de un paquete de control.
#[derive(Debug, PartialEq)]
pub enum PublishError {
    WilcardsInTopicName,
    DupFlagWithQoS0,
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            PublishError::WilcardsInTopicName => {
                write!(f, "Wildcard character found in PUBLISH packet's topic name")
            }
            PublishError::DupFlagWithQoS0 => {
                write!(f, "DUP flag should be 0 when PUBLISH QoS level is 0")
            }
        }
    }
}

impl error::Error for PublishError {}
