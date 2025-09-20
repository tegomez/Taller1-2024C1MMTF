use crate::config::Config;
use common::logger::LoggerMessage;
use mqtt_client::client::Client;
use mqtt_control_packet::control_packet::PacketType;
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::publish::Publish;
use std::fmt;
use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

pub struct Incident {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
    pub status: CameraStatus,
    pub coverage_range: CameraCoverageRange, // Rango de cobertura de la cámara
    pub coverage_system: CameraSystemRange,
    pub config: Config,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CameraStatus {
    PowerSaving,
    Active,
    Disconnected,
}

impl fmt::Display for CameraStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CameraStatus::PowerSaving => write!(f, "PowerSaving"),
            CameraStatus::Active => write!(f, "Active"),
            CameraStatus::Disconnected => write!(f, "Disconnected"),
        }
    }
}

// Corresponde al rango maximo de alcance de cada camara (lo que ve la camara)
#[derive(Clone, Debug, PartialEq)]
pub struct CameraCoverageRange {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
}

//Corresponde al rango de cobertura de todo el sistema, el mismo que el de los drones
// Ninguna camara puede estar fuera de este rango
#[derive(Clone, Debug, PartialEq)]

pub struct CameraSystemRange {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
}
impl Camera {
    pub fn new(config: Config, index: usize, username: String, password: String) -> Self {
        let coverage_system = CameraSystemRange {
            max_lat: config.camera_range.max_lat,
            max_lng: config.camera_range.max_lng,
            min_lat: config.camera_range.min_lat,
            min_lng: config.camera_range.min_lng,
        };

        let (initial_lat, initial_lng) = match index {
            1 => (config.camera_initial.lat_1, config.camera_initial.lng_1),
            2 => (config.camera_initial.lat_2, config.camera_initial.lng_2),
            3 => (config.camera_initial.lat_3, config.camera_initial.lng_3),
            4 => (config.camera_initial.lat_4, config.camera_initial.lng_4),
            5 => (config.camera_initial.lat_5, config.camera_initial.lng_5),
            6 => (config.camera_initial.lat_6, config.camera_initial.lng_6),
            7 => (config.camera_initial.lat_7, config.camera_initial.lng_7),
            8 => (config.camera_initial.lat_8, config.camera_initial.lng_8),
            9 => (config.camera_initial.lat_9, config.camera_initial.lng_9),
            _ => panic!("Invalid camera index"),
        };

        let latitude_diff_for_range_variation = common::utils::meters_to_lat_diff(
            config.camera_range.range_variation,
            config.camera_range.meters_per_degree,
        );
        let longitude_diff_for_range_variation = common::utils::meters_to_lng_diff(
            initial_lat,
            config.camera_range.range_variation,
            config.camera_range.meters_per_degree,
        );
        Self {
            id: index as i32,
            lat: initial_lat, //Una lat inicial
            lng: initial_lng, //Una lng inicial
            status: CameraStatus::PowerSaving,
            coverage_range: CameraCoverageRange {
                max_lat: initial_lat + latitude_diff_for_range_variation,
                max_lng: initial_lng + longitude_diff_for_range_variation,
                min_lat: initial_lat - latitude_diff_for_range_variation,
                min_lng: initial_lng - longitude_diff_for_range_variation,
            },
            coverage_system,
            config,
            username,
            password,
        }
    }

    // Función new para crear una cámara con latitud y longitud
    pub fn new_with_position(lat: f64, lng: f64, id: Option<i32>, config: Config) -> Self {
        // Configuración hardcodeada para usuario y contraseña
        let username = String::from("usuarioCam");
        let password = String::from("contraseñaCam");

        // Configuración del rango y sistema de cobertura
        let coverage_system = CameraSystemRange {
            max_lat: config.camera_range.max_lat,
            max_lng: config.camera_range.max_lng,
            min_lat: config.camera_range.min_lat,
            min_lng: config.camera_range.min_lng,
        };

        let latitude_diff_for_range_variation = common::utils::meters_to_lat_diff(
            config.camera_range.range_variation,
            config.camera_range.meters_per_degree,
        );
        let longitude_diff_for_range_variation = common::utils::meters_to_lng_diff(
            lat,
            config.camera_range.range_variation,
            config.camera_range.meters_per_degree,
        );

        // Definición del rango de cobertura de la cámara basado en la posición inicial
        let coverage_range = CameraCoverageRange {
            max_lat: lat + latitude_diff_for_range_variation,
            max_lng: lng + longitude_diff_for_range_variation,
            min_lat: lat - latitude_diff_for_range_variation,
            min_lng: lng - longitude_diff_for_range_variation,
        };
        println!(
            "{} {} {} {}",
            coverage_range.max_lat,
            coverage_range.min_lat,
            coverage_range.max_lng,
            coverage_range.min_lng
        );

        // Determinar el ID a utilizar
        let camera_id = id.unwrap_or_default();
        // Creación de la cámara
        Self {
            id: camera_id, // Id podría establecerse como 0 o algún valor predeterminado según necesites
            lat,
            lng,
            status: CameraStatus::PowerSaving,
            coverage_range,
            coverage_system,
            config,
            username,
            password,
        }
    }

    pub fn run(&mut self, receiver: Receiver<Incident>, logger_tx: mpsc::Sender<LoggerMessage>) {
        println!("soy una camara y estoy siendo creada");

        let client_mqtt = Client::new(
            self.config.mqtt.host.clone(),
            self.config.mqtt.port.clone(),
            self.username.clone(),
            self.password.clone(),
            logger_tx,
        );
        let address = format!("{}:{}", client_mqtt.get_host(), client_mqtt.get_port());
        if let Ok(mut stream) = TcpStream::connect(address) {
            if stream
                .set_read_timeout(Some(Duration::new(self.config.mqtt.read_timeout, 0)))
                .is_ok()
            {
                match self.connect_and_subscribe(&mut stream, &client_mqtt) {
                    Ok(_) => {}
                    Err(_) => {
                        println!("Cliente mqtt no se pudo conectar y suscribir. Camara finalizada");
                        return;
                    }
                }

                let mut finished = false;
                while !finished {
                    // Procesar incidentes del canal
                    while let Ok(incident) = receiver.try_recv() {
                        if let CameraStatus::PowerSaving = self.status {
                            let message = format!(
                                "{}|{}|{}",
                                incident.id.to_string().as_str(),
                                incident.lat.to_string().as_str(),
                                incident.lng.to_string().as_str()
                            );
                            let _ = client_mqtt.publish(
                                &mut stream,
                                &self.config.mqtt.topic_incidents.clone(),
                                message.as_str(),
                            );
                        }
                    }

                    match self.status {
                        CameraStatus::Active => {
                            self.publish_state(&mut stream, &client_mqtt);
                        }
                        CameraStatus::PowerSaving => {
                            self.publish_state(&mut stream, &client_mqtt);
                        }
                        _ => {}
                    }
                    let mut max_consecutive_packets =
                        self.config.camera_initial.number_of_default_cameras;
                    while max_consecutive_packets != 0 {
                        match get_control_packet(&mut stream) {
                            Ok(packet) => {
                                if let PacketType::Publish = packet.get_type() {
                                    if let Some(publish_packet) = packet.downcast_ref::<Publish>() {
                                        self.handle_publish(
                                            publish_packet,
                                            &client_mqtt,
                                            &mut stream,
                                            &self.config.mqtt.topic_incidents.clone(),
                                            &self.config.mqtt.topic_camera.clone(),
                                        );
                                    }
                                }
                            }

                            Err(e) => {
                                if let Some(recv_timeout_err) = e.downcast_ref::<RecvTimeoutError>()
                                {
                                    match recv_timeout_err {
                                        RecvTimeoutError::Disconnected => {
                                            //timeout por algo del server
                                            // intentamos reconectar y si falla, cerramos todo
                                            match client_mqtt.connect_with_credentials(&mut stream)
                                            {
                                                Ok(_) => {
                                                    //logramos reconectarnos asi que nos suscribimos al topico
                                                    // y seguimos como si nada
                                                    match client_mqtt.subscribe(
                                                        &mut stream,
                                                        self.config.mqtt.topic_incidents.clone(),
                                                    ) {
                                                        Ok(_) => {}
                                                        Err(_) => {
                                                            finished = true;
                                                        }
                                                    }
                                                }
                                                Err(_) => {
                                                    //cerramos el programa porque no nos pudimos reconectar
                                                    finished = true;
                                                }
                                            }
                                        }
                                        RecvTimeoutError::Timeout => {
                                            //Estamos en el timeout planificado para seguir nuestro ciclo
                                            //tiramos pingreq para que no nos desconecten
                                            let _ = client_mqtt.pingreq(&mut stream);
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                        max_consecutive_packets -= 1;
                    }
                    thread::sleep(Duration::from_secs(
                        self.config.camera_initial.time_per_sleep,
                    ));
                }
                //cerramos programa
                let _ = client_mqtt.unsubscribe(&mut stream);
                let _ = client_mqtt.disconnect(&mut stream);
            }
        }
    }

    pub fn handle_publish(
        &mut self,
        publish_packet: &Publish,
        client_mqtt: &Client,
        stream: &mut TcpStream,
        incidents_topic_name: &str,
        camera_topic_name: &str,
    ) {
        let app_message_vec = publish_packet.get_app_message();
        let app_message = String::from_utf8_lossy(app_message_vec);
        match publish_packet.get_topic_name() {
            topic if topic == incidents_topic_name => {
                if let Some(incident_location) = self.parse_incident(app_message.to_string()) {
                    if self.validate_range(incident_location.0, incident_location.1) {
                        self.status = CameraStatus::Active;
                        self.publish_state(stream, client_mqtt);
                    }
                }
            }
            topic if topic == camera_topic_name => {
                self.parse_camera_message(app_message.to_string(), client_mqtt, stream);
            }
            _ => {}
        }
    }

    fn publish_state(&self, stream: &mut TcpStream, client_mqtt: &Client) {
        let message = match self.status {
            CameraStatus::PowerSaving | CameraStatus::Active | CameraStatus::Disconnected => {
                format!("{}|{}|{}|{}", self.id, self.status, self.lat, self.lng)
            }
        };

        let _ = client_mqtt.publish(
            stream,
            &self.config.mqtt.topic_camera.clone(),
            message.as_str(),
        );
    }

    fn parse_camera_message(
        &mut self,
        message: String,
        client_mqtt: &Client,
        stream: &mut TcpStream,
    ) {
        //cuando tiene 3 posiciones (id lat lng), significa que  me mandaron desde el server mi nueva ubicacion
        // porque fue editada desde la ui
        let numbers: Result<Vec<f64>, _> = message
            .split('|')
            .map(|s| s.trim().parse::<f64>())
            .collect();
        if let Ok(vals) = numbers {
            let val = vals.len();
            println!("CAMARA - RECIVI VALS Y TIENE ESTA LEN {}", val);
            if vals.len() == 1 {
                let v1 = vals[0];
                let v2 = self.id;
                println!("SOY EL CASO LEN 1 y los vals son {} {}", v1, v2);
                if vals[0] == self.id as f64 {
                    println!("SOY YO asi que voy a desconectarme chau");
                    self.status = CameraStatus::Disconnected;
                    self.publish_state(stream, client_mqtt);
                    let _ = client_mqtt.disconnect(stream);
                }
            } else if vals.len() == 3 && vals[0] == self.id as f64 {
                self.lat = vals[1];
                self.lng = vals[2];
            }
        }
    }

    fn parse_incident(&mut self, message: String) -> Option<(f64, f64)> {
        // message format example "1|-64.23323|12.123123" (separated by pipe)
        let numbers: Result<Vec<f64>, _> = message
            .split('|')
            .map(|s| s.trim().parse::<f64>())
            .collect();
        match numbers {
            Ok(vals) => {
                if vals.len() == 1 {
                    // Incidente resuelto
                    self.status = CameraStatus::PowerSaving;
                    None
                } else if vals.len() == 3 {
                    // Nuevo incidente con latitud y longitud
                    Some((vals[1], vals[2]))
                } else {
                    // Formato de mensaje inesperado
                    None
                }
            }
            Err(_) => {
                // Error de parsing
                None
            }
        }
    }

    fn validate_range(&self, lat: f64, lng: f64) -> bool {
        {
            (self.coverage_range.min_lat <= lat)
                && (lat <= self.coverage_range.max_lat)
                && (self.coverage_range.min_lng <= lng)
                && (lng <= self.coverage_range.max_lng)
        }
    }

    fn connect_and_subscribe(
        &self,
        stream: &mut TcpStream,
        client_mqtt: &Client,
    ) -> Result<(), String> {
        match client_mqtt.connect_with_credentials(stream) {
            Ok(_) => {}
            Err(_) => {
                return Err("Camara no se pudo conectar".to_string());
            }
        }
        if !subscribe_to_topic(
            stream,
            self.config.mqtt.topic_incidents.clone(),
            client_mqtt,
        ) || !subscribe_to_topic(stream, self.config.mqtt.topic_camera.clone(), client_mqtt)
        {
            return Err("Camara no se pudo suscribir".to_string());
        }

        Ok(())
    }
}

pub fn subscribe_to_topic(stream: &mut TcpStream, string: String, client_mqtt: &Client) -> bool {
    match client_mqtt.subscribe(stream, string.clone()) {
        Ok(_) => true,
        Err(_) => {
            println!(
                "Camara no se pudo sucrcribir correctamente a {}. Desconectamos.",
                string.clone()
            );
            let _ = client_mqtt.disconnect(stream);
            false
        }
    }
}
