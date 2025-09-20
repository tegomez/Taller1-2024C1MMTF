#[derive(Debug, Clone)]
pub struct Client {
    pub id: String,
    pub username: String,
    pub password: String,
}

impl Client {
    pub fn new(id: String, username: String, password: String) -> Self {
        Client {
            id,
            username,
            password,
        }
    }
}
