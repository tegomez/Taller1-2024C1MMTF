use std::net::TcpStream;
use std::num::ParseFloatError;
use std::sync::mpsc;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;

use common::logger::LoggerMessage;
use mqtt_client::client::Client;
use mqtt_control_packet::control_packet::PacketType;
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::publish::Publish;

use crate::azure_config::AzureConfig;
use crate::camera::subscribe_to_topic;
use crate::camera::Camera;
use crate::config::Config;
use crate::utils::{image_checker, initialize_directory};

pub fn listen_to_new_cameras(azure_config: AzureConfig, _logger_tx: mpsc::Sender<LoggerMessage>) {
    let mut camera_handles: Vec<JoinHandle<()>> = vec![];
    let mut image_check_handles: Vec<JoinHandle<()>> = vec![];
    let config =
        Config::from_file(r#"../camera/config.txt"#).expect("Failed to load configuration");

    let (logger_tx, _logger_rx) = mpsc::channel::<LoggerMessage>();

    let mut client_mqtt = mqtt_client::client::Client::new(
        config.mqtt.host.clone(),
        config.mqtt.port.clone(),
        config.mqtt.dynamic_camera_user.clone(),
        config.mqtt.dynamic_camera_password.clone(),
        logger_tx.clone(),
    );

    let address = format!("{}:{}", client_mqtt.get_host(), client_mqtt.get_port());
    if let Ok(mut stream) = TcpStream::connect(address) {
        if stream
            .set_read_timeout(Some(Duration::new(config.mqtt.read_timeout, 0)))
            .is_ok()
        {
            match connect_and_subscribe(&mut stream, &client_mqtt, config.clone()) {
                Ok(_) => {}
                Err(_) => {
                    return;
                }
            }
            let mut finished = false;
            while !finished {
                match get_control_packet(&mut stream) {
                    Ok(packet) => {
                        if let PacketType::Publish = packet.get_type() {
                            if let Some(publish_packet) = packet.downcast_ref::<Publish>() {
                                handle_publish(
                                    publish_packet,
                                    &config,
                                    azure_config.clone(),
                                    &mut camera_handles,
                                    &mut image_check_handles,
                                    logger_tx.clone(),
                                );
                            }
                        }
                    }

                    Err(e) => {
                        if let Some(recv_timeout_err) = e.downcast_ref::<RecvTimeoutError>() {
                            match recv_timeout_err {
                                RecvTimeoutError::Disconnected => {
                                    //timeout por algo del server
                                    // intentamos reconectar y si falla, cerramos todo
                                    finished = !handle_disconnection(
                                        &mut client_mqtt,
                                        &mut stream,
                                        &config,
                                    );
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
    }

    common::utils::join_handles(camera_handles);
    common::utils::join_handles(image_check_handles);
}

fn handle_publish(
    publish_packet: &Publish,
    config: &Config,
    azure_config: AzureConfig,
    camera_handles: &mut Vec<JoinHandle<()>>,
    image_check_handles: &mut Vec<JoinHandle<()>>,
    logger_tx: Sender<LoggerMessage>,
) {
    let numbers = parse_received_message(publish_packet);
    if let Ok(vals) = numbers {
        if vals.len() == 3 {
            let new_id = vals[0];
            let lat = vals[1];
            let lng = vals[2];
            if new_id as i32 > 10 {
                let (sender, receiver) = mpsc::channel();
                let new_camera =
                    Camera::new_with_position(lat, lng, Some(new_id as i32), config.clone());
                let directory = initialize_directory(new_id as usize, config.clone());
                let image_checker_thread = image_checker(
                    new_id as usize,
                    directory,
                    sender.clone(),
                    azure_config.clone(),
                    new_camera.clone(),
                    logger_tx.clone(),
                );

                image_check_handles.push(image_checker_thread);
                let mut camera_clone = new_camera.clone();
                let logger_tx_clone = logger_tx.clone();
                let camera_thread = thread::spawn(move || {
                    camera_clone.run(receiver, logger_tx_clone);
                });
                camera_handles.push(camera_thread);
            }
        }
    }
}

fn connect_and_subscribe(
    stream: &mut TcpStream,
    client_mqtt: &Client,
    config: Config,
) -> Result<(), String> {
    match client_mqtt.connect_with_credentials(stream) {
        Ok(_) => {}
        Err(_) => {
            return Err("Camara no se pudo conectar".to_string());
        }
    }
    if !subscribe_to_topic(stream, config.mqtt.topic_camera.clone(), client_mqtt) {
        return Err("Camara no se pudo suscribir".to_string());
    }

    Ok(())
}

fn parse_received_message(publish_packet: &Publish) -> Result<Vec<f64>, ParseFloatError> {
    let app_message_vec = publish_packet.get_app_message();
    let numbers: Result<Vec<f64>, _> = String::from_utf8_lossy(app_message_vec)
        .split('|')
        .map(|s| s.trim().parse::<f64>())
        .collect();
    numbers
}

fn handle_disconnection(
    client_mqtt: &mut mqtt_client::client::Client,
    stream: &mut TcpStream,
    config: &Config,
) -> bool {
    match client_mqtt.connect_with_credentials(stream) {
        Ok(_) => {
            //logramos reconectarnos asi que nos suscribimos al topico
            // y seguimos como si nada
            client_mqtt
                .subscribe(stream, config.mqtt.topic_incidents.clone())
                .is_ok()
        }
        //cerramos el programa porque no nos pudimos reconectar
        Err(_) => false,
    }
}
