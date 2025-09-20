use crate::topic_message::Message;
use crate::users_login::Usuario;
use common::logger::{LogLevel, LoggerMessage};
use connack::Connack;
use mqtt_control_packet::connack;
use mqtt_control_packet::connack::return_code::ConnackReturnCode;
use mqtt_control_packet::connect::Connect;
use mqtt_control_packet::control_packet::{MQTTControlPacket, PacketType};
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::pingresp::PingResp;
use mqtt_control_packet::puback::Puback;
use mqtt_control_packet::publish::Publish;
use mqtt_control_packet::qos::QoS;
use mqtt_control_packet::suback::return_code::SubackReturnCode;
use mqtt_control_packet::suback::Suback;
use mqtt_control_packet::subscribe::Subscribe;
use mqtt_control_packet::unsuback::Unsuback;
use mqtt_control_packet::unsubscribe::Unsubscribe;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::sync::{mpsc, Arc, RwLock};
use std::time::Instant;

pub struct ClientHandler {
    logger: Sender<LoggerMessage>,
    keep_alive_time: u16,
}

impl ClientHandler {
    /// Creates a new `ClientHandler` instance.
    ///
    /// # Arguments
    ///
    /// * `logger` - A `Sender<LoggerMessage>` used for logging messages.
    /// * `keep_alive_time` - A `u16` representing the keep-alive time for the client handler.
    ///
    /// # Returns
    ///
    /// * `Self` - A new instance of `ClientHandler`.
    ///
    /// This function initializes a `ClientHandler` with the given logger and keep-alive time.
    pub fn new(logger: Sender<LoggerMessage>, keep_alive_time: u16) -> Self {
        ClientHandler {
            logger,
            keep_alive_time,
        }
    }

    /// Handles the client connection and processes incoming MQTT packets.
    ///
    /// # Arguments
    ///
    /// * `control_tx_hashmap_arc` - An `Arc<RwLock<HashMap<String, Sender<Message>>>>` containing the control transmitters for the topics.
    /// * `topic_message_rx` - A `mpsc::Receiver<Message>` for receiving messages from topics the client is subscribed to.
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `client_id` - A `String` representing the client's unique identifier.
    ///
    /// # Returns
    ///
    /// * `std::io::Result<()>` - An `Ok(())` if the function completes successfully, or an error if an issue occurs.
    ///
    /// This function manages the lifecycle of a client connection, handling different types of MQTT packets such as
    /// Connect, Disconnect, PingReq, Publish, Subscribe, and Unsubscribe. It also monitors for timeouts and logs
    /// relevant events and errors.
    pub fn handle_client(
        &mut self,
        control_tx_hashmap_arc: Arc<RwLock<HashMap<String, Sender<Message>>>>,
        topic_message_rx: mpsc::Receiver<Message>,
        stream: &mut TcpStream,
        client_id: String,
    ) -> std::io::Result<()> {
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::INFO,
            message: format!("Client Handler iniciado para el cliente {}", client_id).to_string(),
        });

        let mut connected = true;
        let _current_client_id = client_id.clone();

        while connected {
            // Chequeamos si llegaron mensajes desde algún tópico al que estemos suscritos
            if let Err(e) = ClientHandler::handle_topic_messages(self, &topic_message_rx, stream) {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: format!("Error manejando mensajes de tópico: {}", e).to_string(),
                });
            }

            let start_time = Instant::now();
            let packet_result = get_control_packet(stream);
            let end_time = Instant::now();
            let elapsed_time = end_time.duration_since(start_time);

            if elapsed_time.as_secs() as u16 > self.keep_alive_time {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "Timeout"));
            }

            match packet_result {
                Ok(packet) => match packet.get_type() {
                    PacketType::Connect => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Se ha recibido un paquete Connect".to_string(),
                        });

                        if let Some(connect_packet) = packet.downcast_ref::<Connect>() {
                            self.handle_connect(stream, connect_packet, client_id.clone())?;
                        }
                    }

                    PacketType::Disconnect => {
                        self.handle_disconnect(stream, client_id.clone(), &control_tx_hashmap_arc);
                        connected = false;
                    }

                    PacketType::PingReq => {
                        let pingresp = PingResp::new();
                        match pingresp.write_to(stream) {
                            Ok(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Pingresp enviado correctamente".to_string(),
                                });
                            }
                            Err(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::ERROR,
                                    message: "Ha fallado envío de Pingresp".to_string(),
                                });
                            }
                        }
                        continue;
                    }

                    PacketType::Publish => {
                        if let Some(publish_packet) = packet.downcast_ref::<Publish>() {
                            self.handle_publish(
                                stream,
                                publish_packet,
                                client_id.clone(),
                                &control_tx_hashmap_arc,
                            );
                        }
                    }

                    PacketType::Subscribe => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Se ha recibido un paquete Subscribe".to_string(),
                        });
                        if let Some(subscribe_packet) = packet.downcast_ref::<Subscribe>() {
                            self.handle_subscribe(
                                stream,
                                subscribe_packet,
                                client_id.clone(),
                                &control_tx_hashmap_arc,
                            );
                        }
                    }

                    PacketType::Unsubscribe => {
                        if let Some(unsubscribe_packet) = packet.downcast_ref::<Unsubscribe>() {
                            self.handle_unsubscribe(
                                stream,
                                unsubscribe_packet,
                                client_id.clone(),
                                &control_tx_hashmap_arc,
                            );
                        }
                    }
                    _ => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::WARN,
                            message: "Packet type recibido no tiene coincidencia".to_string(),
                        });
                    }
                },
                Err(e) => {
                    if let Some(recv_timeout_err) = e.downcast_ref::<RecvTimeoutError>() {
                        match recv_timeout_err {
                            RecvTimeoutError::Disconnected => {
                                connected = false;
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Desconexión detectada".to_string(),
                                });
                            }
                            RecvTimeoutError::Timeout => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Timeout esperado detectado".to_string(),
                                });
                                continue;
                            }
                        }
                    } else {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::ERROR,
                            message: format!("Tipo de error desconocido: {}", e).to_string(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Handles incoming messages from topics the client is subscribed to and sends them to the client.
    ///
    /// # Arguments
    ///
    /// * `topic_message_rx` - A reference to a `mpsc::Receiver<Message>` for receiving messages from topics.
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    ///
    /// # Returns
    ///
    /// * `std::io::Result<()>` - An `Ok(())` if the function completes successfully, or an error if an issue occurs.
    ///
    /// This function checks for any messages received from the topics the client is subscribed to and sends them to the client.
    /// If a message of type `Message::PublishToSubscribers` is received, it creates a `Publish` packet and writes it to the client's stream.
    /// It logs the outcome of these operations.
    fn handle_topic_messages(
        &self,
        topic_message_rx: &mpsc::Receiver<Message>,
        stream: &mut TcpStream,
    ) -> std::io::Result<()> {
        while let Ok(message_received) = topic_message_rx.try_recv() {
            if let Message::PublishToSubscribers(topic, _client_id, message) = message_received {
                let publish = Publish::new(
                    message.into_bytes(),
                    topic,
                    false,
                    QoS::AtMostOnce,
                    false,
                    0,
                );
                match publish.write_to(stream) {
                    Ok(_) => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Client Handler envio correctamente por el hacia el cliente"
                                .to_string(),
                        });
                    }
                    Err(err) => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::ERROR,
                            message: format!(
                                "Client Handler no envio correctamente el Publish a: {}",
                                err
                            )
                            .to_string(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Sends a Connack packet to the client with the given return code.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `return_code` - A `ConnackReturnCode` indicating the result of the connection attempt.
    ///
    /// This function creates a `Connack` packet with the given return code and writes it to the client's stream.
    /// It logs whether the Connack packet was sent successfully or if there was an error.
    fn send_connack(&self, stream: &mut TcpStream, return_code: ConnackReturnCode) {
        let connack = Connack::new(false, return_code);
        match connack.write_to(stream) {
            Ok(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Connack enviado correctamente".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Ha fallado envío de Connack".to_string(),
                });
            }
        }
    }

    /// Validates the client's credentials against a list of authorized users.
    ///
    /// # Arguments
    ///
    /// * `username` - A `&str` representing the client's username.
    /// * `password` - A `&str` representing the client's password.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the credentials are valid, `false` otherwise.
    ///
    /// This function loads the list of authorized users from a file and checks if the provided username and password match
    /// any of the entries. It returns `true` if a match is found and `false` otherwise.
    fn validate_credentials(&self, username: &str, password: &str) -> bool {
        let usuarios = match Usuario::cargar_usuarios("users.txt") {
            Ok(usuarios) => usuarios,
            Err(_) => return false,
        };
        for usuario in &usuarios {
            if usuario.autenticar(username, password) {
                return true;
            }
        }

        false
    }

    /// Handles the Connect packet from the client, validating the credentials and responding with a Connack packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `connect_packet` - A reference to a `Connect` packet received from the client.
    /// * `client_id` - A `String` representing the client's unique identifier.
    ///
    /// # Returns
    ///
    /// * `std::io::Result<()>` - An `Ok(())` if the function completes successfully, or an error if the credentials are invalid.
    ///
    /// This function validates the client's credentials contained in the Connect packet. If the credentials are valid,
    /// it sends a Connack packet with a return code of `Accepted`. Otherwise, it sends a Connack packet with a return code
    /// of `NotAuthorized` and returns an error.
    fn handle_connect(
        &mut self,
        stream: &mut TcpStream,
        connect_packet: &Connect,
        client_id: String,
    ) -> std::io::Result<()> {
        let connect = connect_packet;
        let username = connect.username.clone().ok_or(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Missing username",
        ))?;
        let password = connect.password.clone().ok_or(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Missing password",
        ))?;

        self.keep_alive_time = connect.keep_alive;

        if !self.validate_credentials(&username, &password) {
            let _ = self.logger.send(LoggerMessage {
                level: LogLevel::WARN,
                message: format!(
                    "Credenciales inválidas para el usuario: {}, {}",
                    username, client_id
                )
                .to_string(),
            });

            self.send_connack(stream, ConnackReturnCode::NotAuthorized);

            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Invalid credentials",
            ))
        } else {
            self.send_connack(stream, ConnackReturnCode::Accepted);
            Ok(())
        }
    }

    /// Handles the client's disconnect packet, notifying all subscribed topics about the disconnection.
    ///
    /// # Arguments
    ///
    /// * `_stream` - A mutable reference to a `TcpStream` representing the client's connection (not used in this function).
    /// * `client_id` - A `String` representing the client's unique identifier.
    /// * `control_tx_hashmap_arc` - An `Arc<RwLock<HashMap<String, Sender<Message>>>>` containing the transmitters for topic messages.
    ///
    /// This function sends a `Disconnect` message to all topic handlers indicating that the client has disconnected.
    /// It logs the outcome of these operations.
    fn handle_disconnect(
        &self,
        _stream: &mut TcpStream,
        client_id: String,
        control_tx_hashmap_arc: &Arc<RwLock<HashMap<String, Sender<Message>>>>,
    ) {
        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Se ha recibido un paquete Disconnect".to_string(),
        });
        match control_tx_hashmap_arc.read() {
            Ok(control_tx_hashmap) => {
                for (topic_name, tx) in control_tx_hashmap.iter() {
                    let message = Message::Disconnect(client_id.clone());
                    match tx.send(message) {
                        Ok(_) => {
                            let _ = self.logger.send(LoggerMessage { level: LogLevel::INFO, message: format ! ("Se envió desde Client Handler al Topic Handler la desconexión del cliente {}", client_id).to_string() });
                        }
                        Err(_) => {
                            let _ = self.logger.send(LoggerMessage {
                                level: LogLevel::ERROR,
                                message: format!(
                                    "Fallo al enviar desconexión al tópico {}",
                                    topic_name
                                )
                                .to_string(),
                            });
                        }
                    }
                }
            }
            Err(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Error al leer el control_tx_hashmap en Disconnect".to_string(),
                });
            }
        }
    }

    /// Handles the client's unsubscribe packet, notifying the relevant topics and responding with an Unsuback packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `unsubscribe_packet` - A reference to an `Unsubscribe` packet received from the client.
    /// * `client_id` - A `String` representing the client's unique identifier.
    /// * `control_tx_hashmap_arc` - An `Arc<RwLock<HashMap<String, Sender<Message>>>>` containing the transmitters for topic messages.
    ///
    /// This function sends an `Unsubscribe` message to the relevant topic handlers and responds to the client with an `Unsuback` packet.
    /// It logs the outcome of these operations.
    fn handle_unsubscribe(
        &self,
        stream: &mut TcpStream,
        unsubscribe_packet: &Unsubscribe,
        client_id: String,
        control_tx_hashmap_arc: &Arc<RwLock<HashMap<String, Sender<Message>>>>,
    ) {
        for topic_name in unsubscribe_packet.get_topics() {
            let _ = self.logger.send(LoggerMessage {
                level: LogLevel::INFO,
                message: format!(
                    "Unsubscribe recibido por cliente para tópico {}",
                    topic_name
                )
                .to_string(),
            });

            match control_tx_hashmap_arc.read() {
                Ok(control_tx_hashmap) => match control_tx_hashmap.get(topic_name.as_str()) {
                    Some(tx) => {
                        let message =
                            Message::Unsubscribe(topic_name.to_string(), client_id.to_string());
                        match tx.send(message) {
                            Ok(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Se envió al tópico el Unsubscribe".to_string(),
                                });
                            }
                            Err(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: format!(
                                        "Error al enviar Unsubscribe al tópico {}",
                                        topic_name
                                    )
                                    .to_string(),
                                });
                            }
                        }
                        let unsuback = Unsuback::new(1);
                        match unsuback.write_to(stream) {
                            Ok(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Unsuback enviado correctamente".to_string(),
                                });
                            }
                            Err(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::ERROR,
                                    message: "Ha fallado envío de Unsuback".to_string(),
                                });
                            }
                        }
                    }
                    _ => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::ERROR,
                            message: "No se encontro topico".to_string(),
                        });
                    }
                },
                Err(_) => {
                    let _ = self.logger.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: "Error al leer el control_tx_hashmap en Unsubscribe".to_string(),
                    });
                }
            }
        }
    }

    /// Handles the client's subscribe packet, notifying the relevant topics and responding with a Suback packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `subscribe_packet` - A reference to a `Subscribe` packet received from the client.
    /// * `client_id` - A `String` representing the client's unique identifier.
    /// * `control_tx_hashmap_arc` - An `Arc<RwLock<HashMap<String, Sender<Message>>>>` containing the transmitters for topic messages.
    ///
    /// This function sends a `Subscribe` message to the relevant topic handlers and responds to the client with a `Suback` packet.
    /// It logs the outcome of these operations.
    fn handle_subscribe(
        &self,
        stream: &mut TcpStream,
        subscribe_packet: &Subscribe,
        client_id: String,
        control_tx_hashmap_arc: &Arc<RwLock<HashMap<String, Sender<Message>>>>,
    ) {
        let topics = subscribe_packet.get_topics();
        let mut return_codes = Vec::new();

        for topic_name in topics {
            let _ = self.logger.send(LoggerMessage {
                level: LogLevel::INFO,
                message: format!(
                    "El Cliente: {} se está suscribiendo al tópico: {}",
                    client_id, topic_name
                )
                .to_string(),
            });

            match control_tx_hashmap_arc.read() {
                Ok(control_tx_hashmap) => match control_tx_hashmap.get(topic_name.as_str()) {
                    Some(tx) => {
                        let message =
                            Message::Subscribe(topic_name.to_string(), client_id.to_string());
                        match tx.send(message) {
                            Ok(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Se envió al tópico el Subscribe".to_string(),
                                });
                            }
                            Err(_) => {
                                let _ = self.logger.send(LoggerMessage {
                                    level: LogLevel::ERROR,
                                    message: format!(
                                        "Error al enviar Subscribe al tópico {}",
                                        topic_name
                                    )
                                    .to_string(),
                                });
                            }
                        }
                    }
                    _ => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::ERROR,
                            message: "No se encontro topico".to_string(),
                        });
                    }
                },
                Err(_) => {
                    let _ = self.logger.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: "Error al leer el control_tx_hashmap en Subscribe".to_string(),
                    });
                }
            }
        }

        return_codes.push(SubackReturnCode::SuccesQoS1);

        let suback = Suback::new(subscribe_packet.packet_identifier(), return_codes.clone());

        match suback.write_to(stream) {
            Ok(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Suback enviado correctamente".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Ha fallado envío de Suback".to_string(),
                });
            }
        }

        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::INFO,
            message: format!(
                "Suback enviado al cliente con los códigos de retorno: {:?}",
                return_codes
            )
            .to_string(),
        });
    }

    /// Handles the client's publish packet, notifying the relevant topic and responding with a Puback packet.
    ///
    /// # Arguments
    ///
    /// * `stream` - A mutable reference to a `TcpStream` representing the client's connection.
    /// * `publish_packet` - A reference to a `Publish` packet received from the client.
    /// * `client_id` - A `String` representing the client's unique identifier.
    /// * `control_tx_hashmap_arc` - An `Arc<RwLock<HashMap<String, Sender<Message>>>>` containing the transmitters for topic messages.
    ///
    /// This function sends a `PublishToTopic` message to the relevant topic handler and responds to the client with a `Puback` packet.
    /// It logs the outcome of these operations.
    fn handle_publish(
        &self,
        stream: &mut TcpStream,
        publish_packet: &Publish,
        client_id: String,
        control_tx_hashmap_arc: &Arc<RwLock<HashMap<String, Sender<Message>>>>,
    ) {
        let topic_name = publish_packet.get_topic_name().to_string();
        let app_message = String::from_utf8(publish_packet.get_app_message().to_vec())
            .unwrap_or_else(|_| String::from("<invalid utf-8>"));
        let client_id = client_id.clone();

        let _ = self.logger.send(LoggerMessage {
            level: LogLevel::INFO,
            message: format!(
                "Se recibió un Publish para el tópico '{}' con el mensaje: {} desde el cliente: {}",
                topic_name, app_message, client_id
            )
            .to_string(),
        });

        let puback = Puback::new(0);
        match puback.write_to(stream) {
            Ok(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Puback enviado correctamente".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Ha fallado envío de Puback".to_string(),
                });
            }
        }

        // Genero el mensaje para pasarle al topic_handler por el canal
        let message = Message::PublishToTopic(topic_name.clone(), app_message, client_id);
        match control_tx_hashmap_arc.read() {
            Ok(control_tx_hashmap) => match control_tx_hashmap.get(topic_name.as_str()) {
                Some(tx) => match tx.send(message) {
                    Ok(_) => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Se envió al tópico el Publish".to_string(),
                        });
                    }
                    Err(_) => {
                        let _ = self.logger.send(LoggerMessage {
                            level: LogLevel::ERROR,
                            message: format!("Error al enviar Publish al tópico {}", topic_name)
                                .to_string(),
                        });
                    }
                },
                _ => {
                    let _ = self.logger.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: "No se encontro topico".to_string(),
                    });
                }
            },
            Err(_) => {
                let _ = self.logger.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Error al leer el control_tx_hashmap en Publish".to_string(),
                });
            }
        }
    }
}
