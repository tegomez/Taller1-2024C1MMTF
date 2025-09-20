use crate::topic_message::Message;
use std::sync::mpsc;
use std::{
    collections::HashMap,
    sync::{mpsc::Sender, Arc, Mutex},
};
type SubscribersChannelsMap = HashMap<String, mpsc::Sender<Message>>;
type AllClientsChannelsMap = HashMap<String, mpsc::Sender<Message>>;

#[derive(Debug, Clone)]
pub struct Topic {
    pub name: String,
    pub topic_message_tx_map_mutex: Arc<Mutex<AllClientsChannelsMap>>,
    pub subscribers: SubscribersChannelsMap,
}

impl Topic {
    pub fn new(name: String, arc: Arc<Mutex<HashMap<String, Sender<Message>>>>) -> Self {
        let subscribers: HashMap<String, Sender<Message>> = HashMap::new();
        Self {
            name,
            topic_message_tx_map_mutex: arc,
            subscribers,
        }
    }
    pub fn add_subscriber(&mut self, client_id: &String) {
        if let Ok(topic_message_tx_map) = self.topic_message_tx_map_mutex.lock() {
            match topic_message_tx_map.get(client_id) {
                None => {}
                Some(channel) => {
                    self.subscribers.insert(client_id.clone(), channel.clone());
                }
            }
        }
    }

    pub fn remove_subscriber(&mut self, client_id: &String) {
        self.subscribers.remove(client_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_topic() {
        let topic_name = "test_topic".to_string();
        let arc = Arc::new(Mutex::new(HashMap::new()));
        let topic = Topic::new(topic_name.clone(), arc);
        assert_eq!(topic.name, topic_name);
        assert!(topic.subscribers.is_empty());
    }

    #[test]
    fn test_add_subscriber() {
        let arc = Arc::new(Mutex::new(HashMap::new()));
        let mut topic = Topic::new("test_topic".to_string(), arc);
        let client_id = "client1".to_string();
        topic.add_subscriber(&client_id.clone());
        assert!(topic.subscribers.contains_key(&client_id));
    }

    #[test]
    fn test_remove_subscriber() {
        let arc = Arc::new(Mutex::new(HashMap::new()));
        let mut topic = Topic::new("test_topic".to_string(), arc);
        let client_id = "client1".to_string();
        topic.add_subscriber(&client_id.clone());
        topic.remove_subscriber(&client_id);
        assert!(!topic.subscribers.contains_key(&client_id));
    }
}
