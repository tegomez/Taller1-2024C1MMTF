pub struct PingReqBuilder;

impl PingReqBuilder {
    pub fn new() -> Self {
        PingReqBuilder
    }

    pub fn build(self) -> PingReq {
        PingReq::new();
    }
}
