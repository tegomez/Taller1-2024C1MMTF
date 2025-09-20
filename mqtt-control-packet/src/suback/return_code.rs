use super::errors::SubackError;

const SUCCESS_QOS_0: u8 = 0x00;
const SUCCESS_QOS_1: u8 = 0x01;
const SUCCESS_QOS_2: u8 = 0x02;
const FAILURE: u8 = 0x80;

#[derive(Copy, Clone, PartialEq, Debug)]
/// Enumeration of possible return codes for a SUBACK packet.
pub enum SubackReturnCode {
    SuccesQoS0,
    SuccesQoS1,
    SuccesQoS2,
    Failure,
}

impl From<SubackReturnCode> for u8 {
    fn from(code: SubackReturnCode) -> Self {
        match code {
            SubackReturnCode::SuccesQoS0 => SUCCESS_QOS_0,
            SubackReturnCode::SuccesQoS1 => SUCCESS_QOS_1,
            SubackReturnCode::SuccesQoS2 => SUCCESS_QOS_2,
            SubackReturnCode::Failure => FAILURE,
        }
    }
}

impl TryFrom<u8> for SubackReturnCode {
    type Error = SubackError;

    fn try_from(return_code_byte: u8) -> Result<Self, Self::Error> {
        match return_code_byte {
            SUCCESS_QOS_0 => Ok(SubackReturnCode::SuccesQoS0),
            SUCCESS_QOS_1 => Ok(SubackReturnCode::SuccesQoS1),
            SUCCESS_QOS_2 => Ok(SubackReturnCode::SuccesQoS2),
            FAILURE => Ok(SubackReturnCode::Failure),
            _ => Err(SubackError::InvalidReturnCode),
        }
    }
}
