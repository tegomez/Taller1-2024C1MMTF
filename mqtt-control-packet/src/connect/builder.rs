use super::{connect::Connect, will::Will};

pub struct ConnectBuilder {
    client_id: String,
    clean_session: bool,
    username: Option<String>,
    password: Option<String>,
    will: Option<Will>,
    keep_alive: u16,
}

impl ConnectBuilder {
    pub fn new(client_id: &str, clean_session: bool, keep_alive: u16) -> Self {
        ConnectBuilder {
            client_id: client_id.to_owned(),
            clean_session,
            username: None,
            password: None,
            will: None,
            keep_alive,
        }
    }

    pub fn build(self) -> Connect {
        Connect::new(
            self.client_id,
            self.clean_session,
            self.username,
            self.password,
            self.will,
            self.keep_alive,
        )
    }

    pub fn with_will(mut self, will: Will) -> Self {
        self.will = Some(will);
        self
    }

    pub fn with_username(mut self, username: String) -> Self {
        self.username = Some(username);
        self
    }

    pub fn with_password(mut self, password: String) -> Self {
        self.password = Some(password);
        self
    }
}
