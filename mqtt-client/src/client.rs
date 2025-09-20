use common::logger::{LogLevel, LoggerMessage};
use mqtt_control_packet::connack::return_code::ConnackReturnCode;
use mqtt_control_packet::connack::Connack;
use mqtt_control_packet::connect::Connect;
use mqtt_control_packet::control_packet::{MQTTControlPacket, PacketType};
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::disconnect::Disconnect;
use mqtt_control_packet::pingreq::PingReq;
use mqtt_control_packet::pingresp::PingResp;
use mqtt_control_packet::puback::Puback;
use mqtt_control_packet::publish::Publish;
use mqtt_control_packet::qos::QoS;
use mqtt_control_packet::suback::return_code::SubackReturnCode;
use mqtt_control_packet::suback::Suback;
use mqtt_control_packet::subscribe::pair_filter_qos::FilterWithQoS;
use mqtt_control_packet::subscribe::Subscribe;
use mqtt_control_packet::unsuback::Unsuback;
use mqtt_control_packet::unsubscribe::Unsubscribe;
use std::io;
use std::net::TcpStream;
use std::sync::mpsc;

pub struct Client {
    host: String,
    port: String,
    username: String,
    password: String,
    logger_tx: mpsc::Sender<LoggerMessage>,
}

impl Client {
    pub fn new(
        host: String,
        port: String,
        username: String,
        password: String,
        logger_tx: mpsc::Sender<LoggerMessage>,
    ) -> Client {
        Self {
            host,
            port,
            username,
            password,
            logger_tx,
        }
    }

    pub fn connect_with_credentials(&self, stream: &mut TcpStream) -> io::Result<()> {
        let connect = Connect::new(
            "1".to_string(),
            true,
            Some(self.username.clone()),
            Some(self.password.clone()),
            None,
            300,
        );

        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Envio del paquete Connect".to_string(),
        });

        match connect.write_to(stream) {
            Ok(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Paquete Connect enviado".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Connect ha fallado".to_string(),
                });
                return Err(io::Error::new(io::ErrorKind::Other, "Connect ha fallado"));
            }
        }

        let packet_result = get_control_packet(stream);
        match packet_result {
            Ok(packet) => {
                if let PacketType::Connack = packet.get_type() {
                    if let Some(connack_packet) = packet.downcast_ref::<Connack>() {
                        let _ = self.logger_tx.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: format!(
                                "Connack recibido con código de retorno: {:?}",
                                connack_packet.return_code()
                            ),
                        });
                        match connack_packet.return_code() {
                            ConnackReturnCode::Accepted => {
                                let _ = self.logger_tx.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Conexión aceptada por el servidor".to_string(),
                                });
                            }
                            ConnackReturnCode::NotAuthorized => {
                                let _ = self.logger_tx.send(LoggerMessage {
                                    level: LogLevel::ERROR,
                                    message: "Conexión rechazada: Credenciales incorrectas"
                                        .to_string(),
                                });
                                return Err(io::Error::new(
                                    io::ErrorKind::Other,
                                    "Conexión rechazada: Credenciales incorrectas",
                                ));
                            }
                            _ => {
                                let _ = self.logger_tx.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Conexión rechazada por el servidor".to_string(),
                                });
                                return Err(io::Error::new(
                                    io::ErrorKind::Other,
                                    "Conexión rechazada por el servidor",
                                ));
                            }
                        }
                    }
                }
            }
            Err(e) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: format!("Error al leer Connack: {:?}", e),
                });

                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("Error al leer Connack: {:?}", e),
                ));
            }
        }
        Ok(())
    }

    pub fn subscribe(&self, stream: &mut TcpStream, topic_name: String) -> io::Result<()> {
        let filter_result = FilterWithQoS::new(topic_name, 1);
        if let Ok(filter) = filter_result {
            let subscribe = Subscribe::new(1, vec![filter]);
            let _ = self.logger_tx.send(LoggerMessage {
                level: LogLevel::INFO,
                message: "Enviando paquete Subscribe".to_string(),
            });
            match subscribe.write_to(stream) {
                Ok(_) => {
                    let _ = self.logger_tx.send(LoggerMessage {
                        level: LogLevel::INFO,
                        message: "Paquete Subscribe enviado".to_string(),
                    });
                }
                Err(_) => {
                    let _ = self.logger_tx.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: "El envio de subscribe ha fallado".to_string(),
                    });
                }
            }

            let packet_result = get_control_packet(stream);
            match packet_result {
                Ok(packet) => {
                    if let PacketType::Suback = packet.get_type() {
                        if let Some(suback_packet) = packet.downcast_ref::<Suback>() {
                            if suback_packet.return_code() != SubackReturnCode::SuccesQoS1 {
                                let _ = self.logger_tx.send(LoggerMessage {
                                    level: LogLevel::ERROR,
                                    message: "Suback rechazado".to_string(),
                                });

                                return Err(io::Error::new(
                                    io::ErrorKind::Other,
                                    "Suback rechazado",
                                ));
                            } else {
                                let _ = self.logger_tx.send(LoggerMessage {
                                    level: LogLevel::INFO,
                                    message: "Suscripción aceptada por el servidor".to_string(),
                                });
                            }
                        }
                    }
                }
                Err(e) => {
                    let _ = self.logger_tx.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: format!("Error al leer Suback: {:?}", e),
                    });
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("Error al leer Suback: {:?}", e),
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn publish(&self, stream: &mut TcpStream, topic: &str, message: &str) -> io::Result<()> {
        let publish = Publish::new(
            message.as_bytes().to_vec(),
            topic.to_string(),
            false,
            QoS::AtLeastOnce,
            false,
            0,
        );
        /*
        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Enviando paquete Publish".to_string(),
        });*/
        match publish.write_to(stream) {
            Ok(_) => {
                /*
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Paquete Publish enviado".to_string(),
                });*/
            }
            Err(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Envio de paquete Publish ha fallado".to_string(),
                });
            }
        }

        let packet_result = get_control_packet(stream);
        match packet_result {
            Ok(packet) => {
                if let PacketType::Puback = packet.get_type() {
                    if let Some(_puback_packet) = packet.downcast_ref::<Puback>() {
                        let _ = self.logger_tx.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Puback recibido".to_string(),
                        });
                    }
                }
            }
            Err(e) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: format!("Error al leer Puback: {:?}", e),
                });
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("Error al leer Puback: {:?}", e),
                ));
            }
        }

        Ok(())
    }

    pub fn pingreq(&self, stream: &mut TcpStream) -> io::Result<()> {
        let pingreq = PingReq::new();
        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Enviando paquete PingReq".to_string(),
        });
        match pingreq.write_to(stream) {
            Ok(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Paquete PingReq enviado".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Envio de paquete PingReq ha fallado".to_string(),
                });
            }
        }

        let packet_result = get_control_packet(stream);
        match packet_result {
            Ok(packet) => {
                if let PacketType::PingResp = packet.get_type() {
                    if let Some(_pingresp_packet) = packet.downcast_ref::<PingResp>() {
                        let _ = self.logger_tx.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "PingResp recibido".to_string(),
                        });
                    }
                }
            }

            Err(e) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: format!("Error al leer PingResp: {:?}", e),
                });
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("Error al leer Pingresp: {:?}", e),
                ));
            }
        }
        Ok(())
    }

    pub fn unsubscribe(&self, stream: &mut TcpStream) -> io::Result<()> {
        let unsubscribe = Unsubscribe::new(1, vec!["Incidents".to_string()]);
        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Enviando paquete Unsubscribe".to_string(),
        });

        match unsubscribe.write_to(stream) {
            Ok(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Paquete Unsubscribe enviado".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Envio de paquete Unsubscribe ha fallado".to_string(),
                });
            }
        }

        let packet_result = get_control_packet(stream);
        match packet_result {
            Ok(packet) => {
                if let PacketType::Unsuback = packet.get_type() {
                    if let Some(_unsuback_packet) = packet.downcast_ref::<Unsuback>() {
                        let _ = self.logger_tx.send(LoggerMessage {
                            level: LogLevel::INFO,
                            message: "Unsuback recibido".to_string(),
                        });
                    }
                }
            }
            Err(e) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: format!("Error al leer Unsuback: {:?}", e),
                });
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("Error al leer unsuback: {:?}", e),
                ));
            }
        }
        Ok(())
    }

    pub fn disconnect(&self, stream: &mut TcpStream) -> io::Result<()> {
        let unsubscribe = Disconnect::new();
        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Enviando paquete Disconnect".to_string(),
        });
        match unsubscribe.write_to(stream) {
            Ok(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Paquete Disconnect enviado".to_string(),
                });
            }
            Err(_) => {
                let _ = self.logger_tx.send(LoggerMessage {
                    level: LogLevel::ERROR,
                    message: "Envio de paquete Disconnect ha fallado".to_string(),
                });
            }
        }
        Ok(())
    }

    pub fn handle_publish(&self, publish_packet: &Publish) {
        let app_message_vec = publish_packet.get_app_message();
        let app_message = String::from_utf8_lossy(app_message_vec);

        let _ = self.logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: format!(
                "Mensaje publicado en el tópico {}: {}",
                publish_packet.get_topic_name(),
                app_message
            ),
        });
    }
    pub fn get_host(&self) -> &str {
        &self.host
    }
    pub fn get_port(&self) -> &str {
        &self.port
    }
}

// #[cfg(test)]
// mod connection_tests {
//     use crate::client::Client;

//     #[test]
//     fn test_connection() {
//         // Configura el cliente para conectar al servidor
//         let client = Client::new("127.0.0.1".to_string(), "8082".to_string());

//         // Intenta conectar al servidor
//         let connect_result = client.run_topic_listener();

//         // Verifica que la conexión se haya realizado con éxito
//         assert!(
//             connect_result.is_ok(),
//             "No se pudo establecer la conexión al servidor"
//         );
//     }
// }
