#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub enum Message {
    //topico, client_id
    Subscribe(String, String),
    //topíco, client_id, mensaje
    PublishToTopic(String, String, String),
    //topíco, client_id, mensaje
    PublishToSubscribers(String, String, String),
    //topíco, client_id
    Unsubscribe(String, String),
    //client_id
    Disconnect(String),
}
