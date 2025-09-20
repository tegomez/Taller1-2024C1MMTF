use mqtt_server::server::Server;
use mqtt_server::topic_message::Message;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn simulate_client(server_tx: mpsc::Sender<Message>, message: Message) {
    server_tx.send(message).unwrap();
}

#[cfg(test)]
mod integration_tests {
    use mqtt_server::client_handler::ClientHandler;

    use super::*;
    use std::collections::HashMap;
    use std::net::TcpStream;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn test_concurrent_messages() {
        let server_address = "127.0.0.1:1883";
        let mut server = Server::new(server_address).unwrap();
        let server_handle = thread::spawn(move || {
            server.run();
        });

        thread::sleep(Duration::from_secs(1));

        let (server_tx, server_rx) = channel();
        let server_tx = Arc::new(Mutex::new(server_tx));

        let mut handles = vec![];

        for i in 0..10 {
            let server_tx = Arc::clone(&server_tx);
            let handle = thread::spawn(move || {
                simulate_client(
                    server_tx.lock().unwrap().clone(),
                    Message::PublishToTopic(
                        "topic".to_string(),
                        format!("client_id_{}", i),
                        format!("Message {}", i),
                    ),
                );
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        let mut received_messages: Vec<Message> = vec![];
        for _ in 0..10 {
            received_messages.push(server_rx.recv().unwrap());
        }
        received_messages.sort();

        let expected_messages: Vec<Message> = (0..10)
            .map(|i| {
                Message::PublishToTopic(
                    "topic".to_string(),
                    format!("client_id_{}", i),
                    format!("Message {}", i),
                )
            })
            .collect();
        assert_eq!(received_messages, expected_messages);
    }

    #[test]
    fn test_mqtt_integration() {
        // Configuración del servidor y canales
        let (tx, rx) = mpsc::channel();
        let channel_client_transmissors = Arc::new(Mutex::new(tx));
        let shared_sessions = Arc::new(Mutex::new(HashMap::new()));
        let client_id = "test_client".to_string();

        let client_channel_client_transmissors = Arc::clone(&channel_client_transmissors);
        let client_shared_sessions = Arc::clone(&shared_sessions);
        let client_id_clone = client_id.clone();

        // Simular un cliente
        thread::spawn(move || {
            let mut stream =
                TcpStream::connect("127.0.0.1:8082").expect("Failed to connect to server");
            let mut handler = ClientHandler::new();

            handler
                .handle_client(
                    client_channel_client_transmissors,
                    rx,
                    &mut stream,
                    client_shared_sessions,
                    client_id_clone,
                )
                .expect("Client handler failed");
        });

        // Dar tiempo al servidor para iniciar
        thread::sleep(Duration::from_secs(1));

        // Simulación de la lógica del servidor
        let server_client_id = "server_client".to_string();
        let (server_tx, server_rx) = mpsc::channel();
        let server_channel_client_transmissors = Arc::new(Mutex::new(server_tx.clone()));
        let server_shared_sessions = Arc::clone(&shared_sessions);

        let server_channel_client_transmissors_clone =
            Arc::clone(&server_channel_client_transmissors);
        let server_shared_sessions_clone = Arc::clone(&server_shared_sessions);

        thread::spawn(move || {
            let mut stream =
                TcpStream::connect("127.0.0.1:8082").expect("Failed to connect to server");
            let mut handler = ClientHandler::new();

            handler
                .handle_client(
                    server_channel_client_transmissors_clone,
                    server_rx,
                    &mut stream,
                    server_shared_sessions_clone,
                    server_client_id,
                )
                .expect("Server handler failed");
        });

        // Dar tiempo para que el cliente y servidor se inicien y se conecten
        thread::sleep(Duration::from_secs(1));

        // Clonar el receptor para evitar moverlo
        let rx_clone = rx.clone();

        // Simular la lógica de publicación y suscripción
        let publish_message = Message::PublishToTopic(
            "test_topic".to_string(),
            "Test message".to_string(),
            client_id.clone(),
        );
        server_tx
            .send(publish_message)
            .expect("Failed to send publish message");

        // Verificar recepción del mensaje
        let received_message = rx_clone
            .recv_timeout(Duration::from_secs(5))
            .expect("Did not receive message in time");

        if let Message::PublishToSubscribers(topic, content, client) = received_message {
            assert_eq!(topic, "test_topic");
            assert_eq!(content, "Test message".to_string());
            assert_eq!(client, client_id);
        } else {
            panic!("Unexpected message type received");
        }
    }
}
