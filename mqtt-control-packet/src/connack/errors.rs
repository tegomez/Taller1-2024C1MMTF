use std::{error, fmt};

/// Errores posibles en el procesamiento de un paquete de control.
#[derive(Debug, PartialEq)]
pub enum ConnackError {
    InvalidReturnCode,
    NonZeroFlags,
    SessionPresentWhenConnectionRefused,
}

impl fmt::Display for ConnackError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            ConnackError::InvalidReturnCode => {
                write!(f, "Invalid return code")
            }
            ConnackError::NonZeroFlags => {
                write!(f, "Reserved flags has non zero value")
            }
            ConnackError::SessionPresentWhenConnectionRefused => {
                write!(
                    f,
                    "Connection was refused by the server, session present flag must be 0"
                )
            }
        }
    }
}

impl error::Error for ConnackError {}
