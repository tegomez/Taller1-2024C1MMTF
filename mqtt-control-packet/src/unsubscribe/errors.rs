use std::{error, fmt};

#[derive(Debug, PartialEq)]
pub enum UnsubscribeError {
    NoTopicFilter,
}

impl fmt::Display for UnsubscribeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            UnsubscribeError::NoTopicFilter => {
                write!(f, "No Topic Filters (must contain at least one)")
            }
        }
    }
}

impl error::Error for UnsubscribeError {}
