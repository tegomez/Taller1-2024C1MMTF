use crate::config::Config;
use crate::drone::DroneStatus::AttendingIncident;
use common::logger::{LogLevel, Logger, LoggerMessage};
use mqtt_client::client::Client;
use mqtt_control_packet::control_packet::PacketType;
use mqtt_control_packet::control_packet_reader::get_control_packet;
use mqtt_control_packet::publish::Publish;
use rand::Rng;
use std::fmt;
use std::io;
use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;

// corresponde al rango maximo de los drones
#[derive(Clone, Debug, PartialEq)]
pub struct DroneRange {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DroneStatus {
    Available,
    AttendingIncident(f64, f64, f64), //id , lat, lng
    LowBattery,
    ReturningToDefaultLocation,
}

impl fmt::Display for DroneStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DroneStatus::Available => write!(f, "Available"),
            DroneStatus::AttendingIncident(id, lat, lng) => {
                write!(
                    f,
                    "AttendingIncident(id: {}, lat: {}, lng: {})",
                    id, lat, lng
                )
            }
            DroneStatus::LowBattery => write!(f, "LowBattery"),
            DroneStatus::ReturningToDefaultLocation => write!(f, "ReturningToDefaultLocation"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IncidentSolver {
    drone_id: i32,
    attendance_time: u64,
    pub incident_id: f64,
}

// Corresponde al rango maximo de alcance de cada drone
#[derive(Clone, Debug, PartialEq)]
pub struct DroneCovergeRange {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drone {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
    pub status: DroneStatus,
    pub battery_level: f64,
    pub range: DroneCovergeRange,
    pub config: Config,
    pub current_incident_solvers: Vec<IncidentSolver>,
    pub base_lat: f64,
    pub base_lng: f64,
    pub initial_lat: f64,
    pub initial_lng: f64,
    pub username: String,
    pub password: String,
    pub current_time: u64,
}

impl Drone {
    pub fn new(config_file: &str, username: String, password: String) -> Self {
        let config = Config::from_file(config_file).expect("Failed to load configuration");

        //Genera posiciones iniciales dentro del rango maximo de drones
        let (initial_lat, initial_lng) = generate_random_position_within_range(
            config.drone.range.max_lat,
            config.drone.range.min_lat,
            config.drone.range.max_lng,
            config.drone.range.min_lng,
        );
        let latitude_diff_for_range_variation = common::utils::meters_to_lat_diff(
            config.drone.range_variation,
            config.drone.meters_per_degree,
        );
        let longitude_diff_for_range_variation = common::utils::meters_to_lng_diff(
            initial_lat,
            config.drone.range_variation,
            config.drone.meters_per_degree,
        );

        let range = DroneCovergeRange {
            max_lat: initial_lat + latitude_diff_for_range_variation,
            max_lng: initial_lng + longitude_diff_for_range_variation,
            min_lat: initial_lat - latitude_diff_for_range_variation,
            min_lng: initial_lng - longitude_diff_for_range_variation,
        };

        Self {
            id: generate_drone_id(),
            lat: initial_lat, //la lat inicial proporcionada
            lng: initial_lng, //la lng inicial proporcionada
            status: DroneStatus::Available,
            battery_level: config.drone.battery_level,
            range,
            config: config.clone(),
            current_incident_solvers: vec![],
            base_lat: config.drone.base_lat,
            base_lng: config.drone.base_lng,
            initial_lat,
            initial_lng,
            username,
            password,
            current_time: 0,
        }
    }

    pub fn run(&mut self) {
        let mut main_handles: Vec<JoinHandle<()>> = vec![];
        let (logger_tx, logger_rx) = mpsc::channel::<LoggerMessage>();
        let logger_option = Logger::new(
            self.config.mqtt.log_level.clone(),
            self.config.mqtt.log_filename.clone(),
        );
        Logger::handle_option_and_run_thread(logger_option, logger_rx, &mut main_handles);

        let client_mqtt = Client::new(
            self.config.mqtt.host.clone(),
            self.config.mqtt.port.clone(),
            self.username.clone(),
            self.password.clone(),
            logger_tx.clone(),
        );
        let address = format!("{}:{}", client_mqtt.get_host(), client_mqtt.get_port());
        match TcpStream::connect(address) {
            Ok(mut stream) => {
                let simulated_time_duration = self.config.drone.time_simulation_secs;

                match self.connect_and_subscribe(&mut stream, &client_mqtt) {
                    Ok(_) => {}
                    Err(_) => {
                        let _ = logger_tx.send(LoggerMessage {
                            level: LogLevel::WARN,
                            message:
                                "Cliente mqtt no se pudo conectar y suscribir. Drone finalizado"
                                    .to_string(),
                        });
                        common::utils::join_handles(main_handles);
                        return;
                    }
                }
                loop {
                    self.move_location();
                    match self.publish_location(&mut stream, &client_mqtt) {
                        Ok(_) => {}
                        Err(_) => {
                            if !self.reconnect(&client_mqtt, &mut stream, &logger_tx) {
                                break;
                            }
                        }
                    }
                    self.update_state(&mut stream, &client_mqtt);
                    let mut max_consecutive_packets = self.config.mqtt.number_of_drones;
                    while max_consecutive_packets != 0 {
                        match get_control_packet(&mut stream) {
                            Ok(packet) => {
                                if let PacketType::Publish = packet.get_type() {
                                    if let Some(publish_packet) = packet.downcast_ref::<Publish>() {
                                        if !self.handle_publish(
                                            publish_packet,
                                            &client_mqtt,
                                            &mut stream,
                                            &self.config.mqtt.topic_incidents.clone(),
                                            &self.config.mqtt.topic_drones.clone(),
                                        ) {
                                            max_consecutive_packets += 1;
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                if let Some(recv_timeout_err) = e.downcast_ref::<RecvTimeoutError>()
                                {
                                    match recv_timeout_err {
                                        RecvTimeoutError::Disconnected => {
                                            // timeout por algo del server
                                            // intentamos reconectar y si falla, cerramos todo
                                            match self
                                                .connect_and_subscribe(&mut stream, &client_mqtt)
                                            {
                                                Ok(_) => {}
                                                Err(_) => {
                                                    let _ = logger_tx.send(LoggerMessage {
                                                        level: LogLevel::WARN,
                                                        message: "Cliente mqtt no se pudo reconectar y suscribir. Drone finalizado".to_string(),
                                                    });
                                                    break;
                                                }
                                            }
                                        }
                                        RecvTimeoutError::Timeout => {
                                            // Estamos en el timeout planificado para seguir nuestro ciclo
                                            // tiramos pingreq para que no nos desconecten
                                            let _ = client_mqtt.pingreq(&mut stream);
                                        }
                                    }
                                }
                            }
                        }
                        max_consecutive_packets -= 1;
                    }
                    thread::sleep(Duration::from_secs(simulated_time_duration));
                    self.current_time += 1;
                }
                // cerramos programa
                let _ = client_mqtt.unsubscribe(&mut stream);
                let _ = client_mqtt.disconnect(&mut stream);
            }
            Err(_) => {
                let _ = logger_tx.send(LoggerMessage {
                    level: LogLevel::WARN,
                    message: "Drone no se ha podido conectar al servidor".to_string(),
                });
            }
        }
        common::utils::join_and_log_handles(main_handles, logger_tx.clone());
    }

    pub fn handle_publish(
        &mut self,
        publish_packet: &Publish,
        _: &Client,
        _: &mut TcpStream,
        incidents_topic_name: &str,
        drone_topic_name: &str,
    ) -> bool {
        let app_message_vec = publish_packet.get_app_message();
        let app_message = String::from_utf8_lossy(app_message_vec);
        let topic_name = publish_packet.get_topic_name().to_string();
        let drone_topic_name = drone_topic_name.to_string();
        let incidents_topic_name = incidents_topic_name.to_string();
        if topic_name == drone_topic_name {
            self.parse_and_save_drone_received(app_message.to_string())
        } else if topic_name == incidents_topic_name {
            if self.battery_level > self.config.drone.min_battery_level {
                match self.parse_incident_received(app_message.to_string()) {
                    None => {}
                    Some(attending_incident) => {
                        if self.validate_range(attending_incident.clone()) {
                            self.status = attending_incident.clone();
                        }
                    }
                }
            }
            return false;
        } else {
            return false;
        }
    }

    fn parse_and_save_drone_received(&mut self, message: String) -> bool {
        let vals: Vec<String> = message.split('|').map(|s| s.trim().to_string()).collect();
        if vals.len() == 6 {
            //caso un drone reporta su ubicacion
            let incident_id = vals[0].parse::<f64>().unwrap_or(-1.0);
            let drone_lat = vals[1].parse::<f64>().unwrap_or(0.0);
            let drone_lng = vals[2].parse::<f64>().unwrap_or(0.0);
            let drone_id = vals[3].parse::<f64>().unwrap_or(0.0);

            if let AttendingIncident(my_id, my_lat, my_lng) = self.status {
                if drone_lng == my_lng
                    && drone_lat == my_lat
                    && my_id == incident_id
                    && (drone_id != self.id as f64)
                    && self.current_incident_solvers.len()
                        <= self.config.drone.minimum_incident_solvers
                {
                    self.add_to_current_solvers(drone_id as i32, self.current_time, incident_id);
                }
            }
            true
        } else if vals.len() == 1 {
            let incident_id = vals[0].parse::<f64>().unwrap();
            if let AttendingIncident(my_id, _, _) = self.status {
                if my_id == incident_id {
                    self.status = DroneStatus::ReturningToDefaultLocation;
                    self.current_incident_solvers = vec![];
                }
            }

            return false;
        } else {
            return false;
        }
    }

    fn parse_incident_received(&mut self, message: String) -> Option<DroneStatus> {
        let numbers: Result<Vec<f64>, _> = message
            .split('|')
            .map(|s| s.trim().parse::<f64>())
            .collect();
        match numbers {
            Ok(vals) => {
                if vals.len() == 3 {
                    Some(AttendingIncident(vals[0], vals[1], vals[2]))
                } else {
                    None
                }
            }
            Err(_) => {
                //Error
                None
            }
        }
    }

    pub fn reconnect(
        &mut self,
        client_mqtt: &Client,
        stream: &mut TcpStream,
        logger_tx: &Sender<LoggerMessage>,
    ) -> bool {
        match self.connect_and_subscribe(stream, client_mqtt) {
            Ok(_) => true,
            Err(_) => {
                let _ = logger_tx.send(LoggerMessage {
                    level: LogLevel::WARN,
                    message: "Cliente mqtt no se pudo reconectar y suscribir. Drone finalizado"
                        .to_string(),
                });
                false
            }
        }
    }

    fn validate_range(&mut self, drone_status: DroneStatus) -> bool {
        match drone_status {
            DroneStatus::AttendingIncident(_id, lat, lng) => {
                (self.range.min_lat <= lat)
                    && (lat <= self.range.max_lat)
                    && (self.range.min_lng <= lng)
                    && (lng <= self.range.max_lng)
            }
            _ => false,
        }
    }

    fn update_battery_level(&mut self) {
        if self.battery_level >= 3.0 {
            self.battery_level -= 3.0;
        } else {
            self.battery_level = 0.0
        }
        if self.battery_level < self.config.drone.min_battery_level {
            self.status = DroneStatus::LowBattery;
        }
    }

    fn update_state(&mut self, stream: &mut TcpStream, client_mqtt: &Client) {
        match self.status {
            DroneStatus::Available => {
                // Si estoy available pongo bateria en 100
                self.battery_level = self.config.drone.battery_level;
            }
            DroneStatus::AttendingIncident(incident_id, incident_lat, incident_lng) => {
                //me fijo si estoy en el lugar del incidente y en caso de que aun no me haya agregado , me agrego
                if self.lat == incident_lat
                    && self.lng == incident_lng
                    && !self.am_i_solving_incident()
                    && self.current_incident_solvers.len()
                        < self.config.drone.time_simulation_iterations_for_solving
                {
                    self.add_to_current_solvers(self.id, self.current_time, incident_id);
                }
                // si hay 2 solvers y ademas estuvieron el tiempo suficiente, esto esta resuelto asi que simplemente vuelvo a la base
                if self.current_incident_has_two_solvers()
                    && self.second_incident_solver_has_been_there_enough_time()
                {
                    // pero ademas, si yo fui el ultimo en llegar, reporto por drones asi desde la estacion se enteran
                    if self.am_i_solving_incident() {
                        self.publish_solved_incident(
                            stream,
                            client_mqtt,
                            (incident_id as i32).to_string(),
                        );
                    }
                    self.status = DroneStatus::ReturningToDefaultLocation;
                    self.current_incident_solvers = vec![];
                }
            }
            DroneStatus::LowBattery => {
                //Si estoy low battery me fijo si estoy en la base, en ese caso paso a returning to default location
                if self.lat == self.base_lat && self.lng == self.base_lng {
                    self.battery_level = self.config.drone.battery_level;
                    self.status = DroneStatus::ReturningToDefaultLocation;
                }
            }
            DroneStatus::ReturningToDefaultLocation => {
                // Si estoy returning me fijo si llegue a mi default location. en ese caso paso a available
                if self.lat == self.initial_lat && self.lng == self.initial_lng {
                    self.status = DroneStatus::Available;
                }
            }
        }
    }

    fn publish_solved_incident(
        &mut self,
        stream: &mut TcpStream,
        client_mqtt: &Client,
        incident_id: String,
    ) {
        match client_mqtt.publish(
            stream,
            self.config.mqtt.topic_drones.as_str(),
            incident_id.as_str(),
        ) {
            Ok(_) => {}
            Err(_) => {
                println!("Fallo la pubicacion de incidente resuelto");
            }
        }
    }

    fn publish_location(&mut self, stream: &mut TcpStream, client_mqtt: &Client) -> io::Result<()> {
        let state = format!("{}", self.status); // Convertimos el estado del drone a String
        match self.status {
            DroneStatus::AttendingIncident(incident_id, _, _) => {
                // let message = format!("{}|{}|{}|{}|{}", incident_id, self.lat, self.lng, self.id, self.battery_level);
                let message = format!(
                    "{}|{}|{}|{}|{}|{}",
                    incident_id, self.lat, self.lng, self.id, self.battery_level, state
                );
                client_mqtt.publish(
                    stream,
                    self.config.mqtt.topic_drones.as_str(),
                    message.as_str(),
                )?;
                Ok(())
            }
            _ => {
                let message = format!(
                    "-1|{}|{}|{}|{}|{}",
                    self.lat, self.lng, self.id, self.battery_level, state
                );
                client_mqtt.publish(
                    stream,
                    self.config.mqtt.topic_drones.as_str(),
                    message.as_str(),
                )?;
                Ok(())
            }
        }
    }

    fn move_location(&mut self) {
        match self.status {
            DroneStatus::Available => {
                //Si estoy available no me muevo porque estoy en default location
            }
            DroneStatus::AttendingIncident(_incident_id, incident_lat, incident_lng) => {
                //Si estoy attending incident me acerco al incidente (a menos que ya este ahi)
                self.move_to_destination(
                    self.lat,
                    self.lng,
                    incident_lat,
                    incident_lng,
                    self.config.drone.speed,
                );
            }
            DroneStatus::LowBattery => {
                //Si estoy low battery voy hacia la base
                self.move_to_destination(
                    self.lat,
                    self.lng,
                    self.base_lat,
                    self.base_lng,
                    self.config.drone.speed,
                );
            }
            DroneStatus::ReturningToDefaultLocation => {
                //Si estoy returning avanzo hacia la default location
                self.move_to_destination(
                    self.lat,
                    self.lng,
                    self.initial_lat,
                    self.initial_lng,
                    self.config.drone.speed,
                );
            }
        }
        self.update_battery_level();
    }

    fn add_to_current_solvers(&mut self, drone_id: i32, attendance_time: u64, incident_id: f64) {
        let has_drone_id = self
            .current_incident_solvers
            .iter()
            .any(|incident| incident.drone_id == drone_id);
        if !has_drone_id {
            self.current_incident_solvers.push(IncidentSolver {
                drone_id,
                attendance_time,
                incident_id,
            });
        }
    }
    fn move_to_destination(
        &mut self,
        origin_lat: f64,
        origin_lng: f64,
        destination_lat: f64,
        destination_lng: f64,
        speed_in_meters: f64,
    ) {
        //111_320.0  es la aproximada de un grado de latitud en metros
        let movement_latitude_distance =
            common::utils::meters_to_lat_diff(speed_in_meters, self.config.drone.meters_per_degree);
        let movement_longitude_distance = common::utils::meters_to_lng_diff(
            self.lat,
            speed_in_meters,
            self.config.drone.meters_per_degree,
        );
        self.lat = self.move_by_coordinate(movement_latitude_distance, origin_lat, destination_lat);
        self.lng =
            self.move_by_coordinate(movement_longitude_distance, origin_lng, destination_lng);
    }

    fn move_by_coordinate(
        &mut self,
        distance: f64,
        original_position: f64,
        destination_position: f64,
    ) -> f64 {
        if destination_position > original_position {
            //caso me tengo que mover en latitud  o longitud hacia el lado positivo (el nro crece)
            if (original_position + distance) > destination_position {
                //si puedo avanzar X metros pero el destino esta mas cerca que X metros, directamente
                // con este movimiento llego al destino asi que devuelvo ya ese valor
                destination_position
            } else {
                //caso avanzo X metros y me falta para llegar
                original_position + distance
            }
        } else if destination_position < original_position {
            //caso me tengo que mover en latitud o longitud hacia el lado negativo (el numero decrece)
            if (original_position - distance) < destination_position {
                //si puedo avanzar X metros pero el destino esta mas cerca que X metros, directamente
                // con este movimiento llego al destino asi que devuelvo ya ese valor
                return destination_position;
            } else {
                //caso avanzo X metros y me falta para llegar
                return original_position - distance;
            }
        } else {
            //caso ya estoy en el lugar
            return destination_position;
        }
    }

    fn am_i_solving_incident(&self) -> bool {
        for solver in self.current_incident_solvers.clone() {
            if solver.drone_id == self.id {
                return true;
            }
        }
        false
    }

    fn current_incident_has_two_solvers(&self) -> bool {
        self.current_incident_solvers.len() >= 2
    }

    fn second_incident_solver_has_been_there_enough_time(&self) -> bool {
        match self.current_incident_solvers.get(1) {
            None => false,
            Some(solver) => (self.current_time - solver.attendance_time) >= 2,
        }
    }

    ///funcion que intenta conectarse al servidor y suscribirse a los topicos necesarios
    /// en caso de fallar devuelve un result de error para ser validado por quien lo llame
    fn connect_and_subscribe(
        &self,
        stream: &mut TcpStream,
        client_mqtt: &Client,
    ) -> Result<(), String> {
        match stream.set_read_timeout(Some(Duration::new(
            self.config.timeouts.read_timeout_secs,
            0,
        ))) {
            Ok(_) => {}
            Err(_err) => {
                return Err("Drone no se pudo inicializar".to_string());
            }
        }
        match client_mqtt.connect_with_credentials(stream) {
            Ok(_) => {}
            Err(_err) => {
                return Err("Drone no se pudo conectar".to_string());
            }
        }
        if !self.subscribe_to_topic(
            stream,
            self.config.mqtt.topic_incidents.clone(),
            client_mqtt,
        ) || !self.subscribe_to_topic(stream, self.config.mqtt.topic_drones.clone(), client_mqtt)
        {
            return Err("Drone no se pudo suscribir".to_string());
        }
        Ok(())
    }
    fn subscribe_to_topic(
        &self,
        stream: &mut TcpStream,
        string: String,
        client_mqtt: &Client,
    ) -> bool {
        match client_mqtt.subscribe(stream, string.clone()) {
            Ok(_) => true,
            Err(_) => {
                println!(
                    "Dron no se pudo sucrcribir correctamente a {}. Desconectamos.",
                    string.clone()
                );
                let _ = client_mqtt.disconnect(stream);
                false
            }
        }
    }
}

fn generate_drone_id() -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(1..=100000)
}

fn generate_random_position_within_range(
    max_lat: f64,
    min_lat: f64,
    max_lng: f64,
    min_lng: f64,
) -> (f64, f64) {
    assert!(max_lat > min_lat, "max_lat debe ser mayor que min_lat");
    assert!(max_lng > min_lng, "max_lng debe ser mayor que min_lng");
    let mut rng = rand::thread_rng();
    let lat = rng.gen_range(min_lat..=max_lat);
    let lng = rng.gen_range(min_lng..=max_lng);
    (lat, lng)
}
