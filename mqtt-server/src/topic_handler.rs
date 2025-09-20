use crate::topic::Topic;
use crate::topic_message::Message;
use common::logger::{LogLevel, LoggerMessage};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, Arc, Mutex};

//Alias para los channels
type ClientMap = HashMap<String, mpsc::Sender<Message>>;

type ClientMapMutex = Arc<Mutex<ClientMap>>;
type ControlReceiver = mpsc::Receiver<Message>;

pub struct TopicHandler {
    pub topic: Topic,
    pub control_rx: ControlReceiver,
    logger: Sender<LoggerMessage>,
}

impl TopicHandler {
    /// Creates a new `TopicHandler` with the topic name, mutex of transmitter map,
    /// control message receiver, and logger channel.
    ///
    /// # Arguments
    ///
    /// * `topic_message_tx_map_mutex` - Mutex of transmitter map by topic.
    /// * `control_rx` - Channel for receiving control messages.
    /// * `logger` - Logger channel for logging messages.
    /// * `topic_name` - Name of the topic associated with the `TopicHandler`.
    ///
    /// Returns a new `TopicHandler` configured with the given parameters.
    pub fn new(
        topic_message_tx_map_mutex: ClientMapMutex,
        control_rx: ControlReceiver,
        logger: Sender<LoggerMessage>,
        topic_name: String,
    ) -> TopicHandler {
        let topic = Topic::new(topic_name, Arc::clone(&topic_message_tx_map_mutex));
        Self {
            topic,
            control_rx,
            logger: logger.clone(),
        }
    }
    /// Executes the main loop of the `TopicHandler`, waiting for control messages and handling them based on their type.

    pub fn run(&mut self) {
        loop {
            let _ = self.logger.send(LoggerMessage {
                level: LogLevel::INFO,
                message: "Esperando mensajes...".to_string(),
            });
            if let Ok(message) = self.control_rx.recv() {
                match message {
                    Message::Subscribe(topic_name, client_id) => {
                        self.handle_subscribe(topic_name, client_id)
                    }
                    Message::PublishToTopic(topic_name, payload, client_id) => {
                        self.handle_publish(topic_name, client_id, payload);
                    }

                    Message::Unsubscribe(topic_name, client_id) => {
                        self.handle_unsubscribe(topic_name, client_id);
                    }
                    Message::Disconnect(client_id) => {
                        self.handle_disconnect(client_id);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Handles a subscription message for the topic from a client.
    ///
    /// # Arguments
    ///
    /// * `topic_name` - Name of the topic to which the client subscribes.
    /// * `client_id` - Unique identifier of the client subscribing.
    pub fn handle_subscribe(&mut self, topic_name: String, client_id: String) {
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::INFO,
            message: format!(
                "Se recibio en el Topic Handler un Subscribe para el topico: {} del cliente: {}",
                topic_name, client_id
            )
            .to_string(),
        });
        self.topic.add_subscriber(&client_id);
    }

    /// Handles a publish message to the topic from a client.
    ///
    /// # Arguments
    ///
    /// * `topic_name` - Name of the topic to which the message is published.
    /// * `client_id` - Unique identifier of the client publishing the message.
    /// * `payload` - Content of the published message.
    pub fn handle_publish(&mut self, topic_name: String, client_id: String, payload: String) {
        let _ = self.logger.send(LoggerMessage { level: LogLevel::INFO, message: format!(
            "Se recibio en el Topic Handler una publicacion para el topico: '{}' con el mensaje: '{}' del cliente: {}",
            topic_name, payload, client_id
        ).to_string()});
        for sender in self.topic.subscribers.values() {
            match sender.send(Message::PublishToSubscribers(
                self.topic.name.clone(),
                client_id.clone(),
                payload.clone(),
            )) {
                Ok(_) => {
                    let _ = self.logger.send(LoggerMessage {
                        level: LogLevel::INFO,
                        message: format!(
                            "Publish enviado correctamente a cliente: {} con el mensaje: {}",
                            client_id, payload
                        )
                        .to_string(),
                    });
                }

                Err(err) => {
                    let _ = self.logger.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: format!("ERROR {}", err).to_string(),
                    });
                }
            }
        }
    }

    /// Handles an unsubscribe message for the topic from a client.
    ///
    /// # Arguments
    ///
    /// * `topic_name` - Name of the topic from which the client unsubscribes.
    /// * `client_id` - Unique identifier of the client unsubscribing.
    pub fn handle_unsubscribe(&mut self, topic_name: String, client_id: String) {
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::ERROR,
            message: format!(
                "Se recibio en el Topic Handler un Unsubscribe del cliente: {} para el topico: {}",
                client_id, topic_name
            )
            .to_string(),
        });
        self.topic.remove_subscriber(&client_id);
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::ERROR,
            message: format!(
                "Se Desuscribio correctamente del topico: {} al cliente: {}",
                topic_name, client_id
            )
            .to_string(),
        });
    }

    /// Handles a disconnect message from a client.
    ///
    /// # Arguments
    ///
    /// * `client_id` - Unique identifier of the client disconnecting.
    pub fn handle_disconnect(&mut self, client_id: String) {
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::ERROR,
            message: format!(
                "Se recibio en el Topic Handler una desconexion del cliente:  {}",
                client_id
            )
            .to_string(),
        });
        self.topic.remove_subscriber(&client_id);
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::ERROR,
            message: format!(
                "Se removio con exito al cliente: {} del topico: {}",
                client_id, self.topic.name
            )
            .to_string(),
        });
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use crate::topic::Topic;
//     use crate::topic_message::Message;
//     use std::sync::{mpsc, Arc, Mutex};
//     use std::thread;

//     #[test]
//     fn test_new_topic_handler() {
//         let (tx, rx) = mpsc::channel();
//         let client_transmissors = Arc::new(Mutex::new(HashMap::new()));
//         let handler = TopicHandler::new(client_transmissors.clone(), rx);
//         assert!(handler.topics.is_empty());
//         assert_eq!(Arc::strong_count(&client_transmissors), 2);
//     }

//     #[test]
//     fn test_run_publish_message() {
//         let (tx, rx) = mpsc::channel();
//         let (client_tx, client_rx) = mpsc::channel();
//         let client_transmissors = Arc::new(Mutex::new(HashMap::new()));
//         client_transmissors.lock().unwrap().insert("client1".to_string(), client_tx);

//         let mut handler = TopicHandler::new(client_transmissors.clone(), rx);
//         let topic_name = "test_topic".to_string();
//         let mut topic = Topic::new(topic_name.clone(), Arc::clone(&client_transmissors));
//         topic.add_subscriber("client1".to_string());
//         handler.topics.insert(topic_name.clone(), topic);

//         thread::spawn(move || {
//             handler.run();
//         });

//         tx.send(Message::PublishToTopic(topic_name.clone(), "test_payload".to_string(), "client1".to_string())).unwrap();

//         match client_rx.recv() {
//             Ok(Message::PublishToSubscribers(received_topic, received_client_id, received_payload)) => {
//                 assert_eq!(received_topic, topic_name);
//                 assert_eq!(received_client_id, "client1".to_string());
//                 assert_eq!(received_payload, "test_payload");
//             }
//             _ => panic!("Did not receive the expected message"),
//         }
//     }
// }
