use crate::{errors::ControlPacketError, qos::QoS};

pub struct Will {
    topic: String,
    qos: QoS,
    retain: bool,
    message: String,
}

impl Will {
    pub fn new(
        topic: String,
        qos_level: u8,
        retain: bool,
        message: String,
    ) -> Result<Self, ControlPacketError> {
        let qos = QoS::try_from(qos_level)?;
        Ok(Self {
            topic,
            qos,
            retain,
            message,
        })
    }

    pub fn qos(&self) -> QoS {
        self.qos
    }

    pub fn retain(&self) -> bool {
        self.retain
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}
