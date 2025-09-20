use crate::config::Config;
use crate::config::MqttConfig;
use crate::models::{Camera, Incident, Report};
use common::logger::LoggerMessage;
use mqtt_client::client::Client;
use mqtt_control_packet::control_packet::PacketType;
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::publish::Publish;
use std::net::TcpStream;
use std::num::ParseFloatError;
use std::sync::mpsc;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::time::Duration;

pub fn run_server(
    rx_incidents: mpsc::Receiver<Incident>,
    rx_cameras: mpsc::Receiver<Camera>,
    tx_reports: webkit2gtk::glib::Sender<Report>,
    logger_tx: Sender<LoggerMessage>,
    config: Config,
) {
    let mqtt_config = config.mqtt.clone();

    let client_mqtt = Client::new(
        mqtt_config.host.clone(),
        mqtt_config.port.clone(),
        mqtt_config.username.clone(),
        mqtt_config.password.clone(),
        logger_tx,
    );

    let address = format!("{}:{}", client_mqtt.get_host(), client_mqtt.get_port());
    match TcpStream::connect(address) {
        Ok(mut stream) => {
            if stream.set_read_timeout(Some(Duration::new(2, 0))).is_ok() {
                match client_mqtt.connect_with_credentials(&mut stream) {
                    Ok(_) => {
                        if !subscribe_to_topic(
                            &mut stream,
                            mqtt_config.topic_incidents.clone(),
                            &client_mqtt,
                        ) || !subscribe_to_topic(
                            &mut stream,
                            mqtt_config.topic_drone.clone(),
                            &client_mqtt,
                        ) || !subscribe_to_topic(
                            &mut stream,
                            mqtt_config.topic_camera.clone(),
                            &client_mqtt,
                        ) {
                            let _ = client_mqtt.disconnect(&mut stream);
                            println!("Cliente mqtt no se pudo conectar y suscribir. server manager finalizado");
                            return;
                        }
                        let mut finished = false;

                        while !finished {
                            if let Ok(incident_receive) = rx_incidents.try_recv() {
                                let message = format!(
                                    "{}|{}|{}",
                                    incident_receive.id.to_string().as_str(),
                                    incident_receive.lat.to_string().as_str(),
                                    incident_receive.lng.to_string().as_str()
                                );
                                let _ = client_mqtt.publish(
                                    &mut stream,
                                    &mqtt_config.topic_incidents,
                                    message.as_str(),
                                );
                            }
                            if let Ok(new_camera) = rx_cameras.try_recv() {
                                match new_camera.status {
                                    //caso camara desconectada/eliminada, envio solo su id para reportar al topico
                                    status
                                        if status
                                            == config.mqtt.disconnected_camera_status.clone() =>
                                    {
                                        let message = new_camera.id.to_string();
                                        let _ = client_mqtt.publish(
                                            &mut stream,
                                            &mqtt_config.topic_camera,
                                            message.as_str(),
                                        );
                                    }
                                    _ => {
                                        //caso camara modificada de localizacion, envio su id y posicion
                                        let message = format!(
                                            "{}|{}|{}",
                                            new_camera.id.to_string().as_str(),
                                            new_camera.lat.to_string().as_str(),
                                            new_camera.lng.to_string().as_str()
                                        );
                                        let _ = client_mqtt.publish(
                                            &mut stream,
                                            &mqtt_config.topic_camera,
                                            message.as_str(),
                                        );
                                    }
                                }
                            }
                            match get_control_packet(&mut stream) {
                                Ok(packet) => {
                                    if let PacketType::Publish = packet.get_type() {
                                        if let Some(publish_packet) =
                                            packet.downcast_ref::<Publish>()
                                        {
                                            match publish_packet.get_topic_name() {
                                                topic if topic == mqtt_config.topic_drone => {
                                                    handle_drones(
                                                        publish_packet,
                                                        &client_mqtt,
                                                        &mut stream,
                                                        &mqtt_config,
                                                        &tx_reports,
                                                    );
                                                }
                                                topic if topic == mqtt_config.topic_camera => {
                                                    println!(
                                                        "UI - ME LLEGO EL REPORTE DE UNa camara"
                                                    );

                                                    handle_cameras(
                                                        publish_packet,
                                                        &client_mqtt,
                                                        &mut stream,
                                                        &mqtt_config,
                                                        &tx_reports,
                                                    );
                                                }
                                                topic if topic == mqtt_config.topic_incidents => {
                                                    handle_incidents(
                                                        publish_packet,
                                                        &client_mqtt,
                                                        &mut stream,
                                                        &mqtt_config,
                                                        &tx_reports,
                                                    );
                                                }
                                                _ => {}
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    if let Some(recv_timeout_err) =
                                        e.downcast_ref::<RecvTimeoutError>()
                                    {
                                        match recv_timeout_err {
                                            RecvTimeoutError::Disconnected => {
                                                finished = true;
                                            }
                                            RecvTimeoutError::Timeout => {
                                                let _ = client_mqtt.pingreq(&mut stream);
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(_) => {
                        println!("No se pudo conectar correctamente al mqtt server. Se cierra server manager.");
                    }
                }
            }
        }
        Err(_) => {
            println!("No se pudo conectar socket correctamente. Se cierra server manager");
        }
    }
}

fn handle_incidents(
    publish_packet: &Publish,
    _: &Client,
    _: &mut TcpStream,
    _: &MqttConfig,
    tx_reports: &webkit2gtk::glib::Sender<Report>,
) {
    let numbers: Result<Vec<f64>, _> = parse_report_received(publish_packet);
    if let Ok(vals) = numbers {
        if vals.len() == 3 {
            let incident_id = vals[0] as i32;
            let incident_lat = vals[1];
            let incident_lng = vals[2];
            let report = Report::Incident(
                incident_id,
                incident_lat,
                incident_lng,
                "iniciado".to_string(),
            );
            let _ = tx_reports.send(report);
        }
    }
}

fn handle_cameras(
    publish_packet: &Publish,
    _: &Client,
    _: &mut TcpStream,
    _: &MqttConfig,
    tx_reports: &webkit2gtk::glib::Sender<Report>,
) {
    let numbers: Result<Vec<String>, _> = parse_report_received_string(publish_packet);
    if let Ok(vals) = numbers {
        if vals.len() == 4 {
            let _id = vals[0].parse::<f64>().unwrap_or(0.0);
            let _st = &vals[1];
            if vals[1] == *"Disconnected" {
                let _id = vals[0].parse::<i32>().unwrap_or(0);
            }
            //caso una camara reporta su ubicacion
            let camera_id = vals[0].parse::<i32>().unwrap();
            let camera_status: &String = &vals[1];
            let camera_lat = vals[2].parse::<f64>().unwrap();
            let camera_lng = vals[3].parse::<f64>().unwrap();
            // vamos a el state y actualizamos la lat y long de el drone (drone_id)
            let report = Report::Camera(camera_id, camera_lat, camera_lng, camera_status.clone());
            let _ = tx_reports.send(report);
        } else if vals.len() == 1 {
            //Si le llega una sola posicion, es porque nos solicitaron del front a desconectar la camara
            let camera_id = vals[0].parse::<i32>().unwrap();
            let default_zero_value = 0.0;
            let report = Report::Camera(
                camera_id,
                default_zero_value,
                default_zero_value,
                "Disconnected".to_string(),
            );
            let _ = tx_reports.send(report);
        } else if vals.len() == 3 {
            // si llega 3 posiciones entonces es porque modificamos la posicion de la camara
            let camera_id = vals[0].parse::<i32>().unwrap();
            let camera_lat = vals[1].parse::<f64>().unwrap();
            let camera_lng = vals[2].parse::<f64>().unwrap();
            // por default al ser movida vamos a pasarla a power saving
            let report =
                Report::Camera(camera_id, camera_lat, camera_lng, "PowerSaving".to_string());
            let _ = tx_reports.send(report);
        }
    }
}

fn handle_drones(
    publish_packet: &Publish,
    client_mqtt: &Client,
    stream: &mut TcpStream,
    config: &MqttConfig,
    tx_reports: &webkit2gtk::glib::Sender<Report>,
) {
    let numbers: Result<Vec<String>, _> = parse_report_received_string(publish_packet);
    if let Ok(vals) = numbers {
        if vals.len() == 6 {
            //caso un drone reporta su ubicacion
            let drone_lat = vals[1].parse::<f64>().unwrap();
            let drone_lng = vals[2].parse::<f64>().unwrap();
            let drone_id = vals[3].parse::<i32>().unwrap();
            let drone_battery: f64 = vals[4].parse::<f64>().unwrap();

            let drone_status: &String = &vals[5];

            // vamos a el state y actualizamos la lat y long de el drone (drone_id)
            println!("UI - voy a llamar al state y le voy a pasar este id de drone {}, con esta nueva loc {}   {} y este estado {}", drone_id, drone_lat, drone_lng, drone_status);
            let report = Report::Drone(
                drone_id,
                drone_lat,
                drone_lng,
                drone_status.to_string(),
                drone_battery,
            );
            let _ = tx_reports.send(report);
        } else if vals.len() == 1 {
            //Si le llega una sola posicion, es porque el incidente se resolvio
            //avisa en Incidents para que lo lea la camara
            let incident_id = vals[0].parse::<i32>().unwrap();
            let message = incident_id.to_string();
            match client_mqtt.publish(stream, &config.topic_incidents, message.as_str()) {
                Ok(_) => println!("Publicación exitosa al tópico Incidents"),
                Err(e) => println!("Error al publicar en el tópico Incidents: {:?}", e),
            }
            let default_zero_value = 0.0;
            let report = Report::Incident(
                incident_id,
                default_zero_value,
                default_zero_value,
                "Resolved".to_string(),
            );
            let _ = tx_reports.send(report);
        }
    }
}

fn subscribe_to_topic(stream: &mut TcpStream, string: String, client_mqtt: &Client) -> bool {
    match client_mqtt.subscribe(stream, string.clone()) {
        Ok(_) => true,
        Err(_) => {
            println!(
                "server manager no se pudo sucrcribir correctamente a {}. Desconectamos.",
                string.clone()
            );
            let _ = client_mqtt.disconnect(stream);
            false
        }
    }
}

fn parse_report_received(publish_packet: &Publish) -> Result<Vec<f64>, ParseFloatError> {
    let app_message_vec = publish_packet.get_app_message();
    let app_message = String::from_utf8_lossy(app_message_vec);
    // los drones van a usar esto para saber si ya hay 1 drone en la ubicacion del incidente
    let numbers: Result<Vec<f64>, _> = app_message
        .split('|')
        .map(|s| s.trim().parse::<f64>())
        .collect();
    numbers
}

fn parse_report_received_string(publish_packet: &Publish) -> Result<Vec<String>, ()> {
    let app_message_vec = publish_packet.get_app_message();
    let app_message = String::from_utf8_lossy(app_message_vec);

    let parts: Vec<String> = app_message
        .split('|')
        .map(|s| s.trim().to_string())
        .collect();

    if !parts.is_empty() {
        Ok(parts)
    } else {
        Err(())
    }
}
