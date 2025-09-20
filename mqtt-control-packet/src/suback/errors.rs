use std::{error, fmt};

/// Errores posibles en el procesamiento de un paquete de control.
#[derive(Debug, PartialEq)]
pub enum SubackError {
    NoReturnCode,
    InvalidReturnCode,
}

impl fmt::Display for SubackError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            SubackError::NoReturnCode => {
                write!(f, "No return codes (must contain at least one)")
            }
            SubackError::InvalidReturnCode => {
                write!(f, "Invalid return code")
            }
        }
    }
}

impl error::Error for SubackError {}
