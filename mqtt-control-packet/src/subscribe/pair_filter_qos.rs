use crate::{errors::ControlPacketError, qos::QoS};

#[derive(Debug, PartialEq, Clone)]
pub struct FilterWithQoS {
    filter: String,
    qos: QoS,
}

impl FilterWithQoS {
    pub fn new(filter: String, qos_level: u8) -> Result<Self, ControlPacketError> {
        let qos = QoS::try_from(qos_level)?;

        Ok(Self { filter, qos })
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn qos(&self) -> QoS {
        self.qos
    }
}
