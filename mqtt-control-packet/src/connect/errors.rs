use std::{error, fmt};

/// Errores posibles en el procesamiento de un paquete de control.
#[derive(Debug, PartialEq)]
pub enum ConnectError {
    InvalidProtocol,
    InvalidProtocolLevel,
    // InvalidReservedFlag,
    // InvalidWillFlags,
    // PasswordWithoutUsername,
    IncorrectFlags,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            ConnectError::InvalidProtocol => {
                write!(f, "Invalid protocol in CONNECT packet")
            }
            ConnectError::InvalidProtocolLevel => {
                write!(f, "Invalid protocol level in CONNECT packet")
            }
            // ConnectError::InvalidReservedFlag => {
            //     write!(f, "Invalid Reserved flag in CONNECT packet")
            // }
            // ConnectError::InvalidWillFlags => {
            //     write!(f, "Incorrect will flags in CONNECT packet")
            // }
            // ConnectError::PasswordWithoutUsername => {
            //     write!(f, "Password without username in CONNECT packet")
            // },
            ConnectError::IncorrectFlags => {
                write!(f, "Incorrect flags in CONNECT packet")
            }
        }
    }
}

impl error::Error for ConnectError {}
