use std::{error, fmt};

#[derive(Debug, PartialEq)]
pub enum SubscribeError {
    NoTopicFilter,
    InvalidRequestedQoSBits,
}

impl fmt::Display for SubscribeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            SubscribeError::NoTopicFilter => {
                write!(f, "No Topic Filters (must contain at least one)")
            }
            SubscribeError::InvalidRequestedQoSBits => {
                write!(f, "Invalid bits in Requested QoS byte")
            }
        }
    }
}

impl error::Error for SubscribeError {}
