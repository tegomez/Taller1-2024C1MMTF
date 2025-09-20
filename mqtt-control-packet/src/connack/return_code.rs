use super::errors::ConnackError;
const CONNECTION_ACCEPTED: u8 = 0;
const UNACCEPTABLE_PROTOCOL_VERSION: u8 = 1;
const IDENTIFIER_REJECTED: u8 = 2;
const SERVER_UNAVAILABLE: u8 = 3;
const BAD_USERNAME_OR_PASSWORD: u8 = 4;
const NOT_AUTHORIZED: u8 = 5;

#[derive(Copy, Clone, PartialEq, Debug)]
/// Enumeration of possible return codes for a CONNACK packet.
pub enum ConnackReturnCode {
    Accepted,
    UnacceptableProtocolVersion,
    IdentifierRejected,
    ServerUnavailable,
    BadUsernameOrPassword,
    NotAuthorized,
}

impl From<ConnackReturnCode> for u8 {
    fn from(code: ConnackReturnCode) -> Self {
        match code {
            ConnackReturnCode::Accepted => CONNECTION_ACCEPTED,
            ConnackReturnCode::UnacceptableProtocolVersion => UNACCEPTABLE_PROTOCOL_VERSION,
            ConnackReturnCode::IdentifierRejected => IDENTIFIER_REJECTED,
            ConnackReturnCode::ServerUnavailable => SERVER_UNAVAILABLE,
            ConnackReturnCode::BadUsernameOrPassword => BAD_USERNAME_OR_PASSWORD,
            ConnackReturnCode::NotAuthorized => NOT_AUTHORIZED,
        }
    }
}

impl TryFrom<u8> for ConnackReturnCode {
    type Error = ConnackError;

    fn try_from(return_code_byte: u8) -> Result<Self, Self::Error> {
        match return_code_byte {
            CONNECTION_ACCEPTED => Ok(ConnackReturnCode::Accepted),
            UNACCEPTABLE_PROTOCOL_VERSION => Ok(ConnackReturnCode::UnacceptableProtocolVersion),
            IDENTIFIER_REJECTED => Ok(ConnackReturnCode::IdentifierRejected),
            SERVER_UNAVAILABLE => Ok(ConnackReturnCode::ServerUnavailable),
            BAD_USERNAME_OR_PASSWORD => Ok(ConnackReturnCode::BadUsernameOrPassword),
            NOT_AUTHORIZED => Ok(ConnackReturnCode::NotAuthorized),
            _ => Err(ConnackError::InvalidReturnCode),
        }
    }
}
