mod errors;
use crate::client::Client;
use crate::client_handler::ClientHandler;
use crate::config::Config;
use crate::topic::Topic;
use crate::topic_handler::TopicHandler;
use crate::topic_message::Message;
use common::logger::{LogLevel, Logger, LoggerMessage};
use rand::Rng;
use std::collections::HashMap;
use std::net::TcpListener;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;

//Alias para los channels
type TopicMessageTxMapMutex = Arc<Mutex<HashMap<String, Sender<Message>>>>;

pub struct Server {
    pub address: String,
    pub topics: HashMap<Message, Topic>,
    pub clients: Vec<Client>,
    pub current_client: Client,
    pub config: Config,
}

impl Server {
    /// Creates a new `Server` instance from a configuration file.
    ///
    /// # Arguments
    ///
    /// * `config_file` - A string slice that holds the path to the configuration file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Box<dyn std::error::Error>>` - Returns an `Ok` containing the new `Server` instance if successful,
    ///   or an `Err` containing a boxed `std::error::Error` if there was an error.
    ///
    /// # Errors
    ///
    /// This function will return an error if the configuration file cannot be loaded.

    pub fn new(config_file: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let config = Config::from_file(config_file).expect("Failed to load configuration");
        let address = format!("{}:{}", config.server.host, config.server.port);

        Ok(Server {
            address,
            topics: HashMap::new(),
            clients: vec![],
            current_client: Client::new(
                "fake_id".to_string(),
                "fake_user".to_string(),
                "fake_pass".to_string(),
            ),
            config: config.clone(),
        })
    }

    /// Runs the server, listening for incoming client connections and handling them.
    ///
    /// This function initializes the logging system, binds to the server address, and spawns threads to handle
    /// incoming client connections and topic handlers.
    ///
    ///    
    pub fn run(&mut self) {
        println!("========================");
        println!("Servidor en ejecución...");
        println!("========================");

        let mut main_handles: Vec<JoinHandle<()>> = vec![];

        let (logger_tx, logger_rx) = mpsc::channel::<LoggerMessage>();
        let logger_option = Logger::new(
            self.config.server.log_level.clone(),
            self.config.server.log_filename.clone(),
        );
        Logger::handle_option_and_run_thread(logger_option, logger_rx, &mut main_handles);

        let mut handles: Vec<JoinHandle<()>> = vec![];
        let mut topic_handles: Vec<JoinHandle<()>> = vec![];

        let listener_result = TcpListener::bind(&self.address);

        // CANAL 1 ES PARA QUE se comunique el topic handler y todos los client handler
        // por los cuales nos mandamos los disconnect, subscribe, suback, ETC.
        // el channel 1 tx lo va a tener cada instancia de client handler (RECURSO COMPARTIDO)
        // el channel 1 rx lo va a tener el unico topic handler

        let topic_message_tx_map: HashMap<String, Sender<Message>> = HashMap::new();
        let topic_message_tx_map_mutex: TopicMessageTxMapMutex =
            Arc::new(Mutex::new(topic_message_tx_map));
        let mut topic_handler_control_tx_map: HashMap<String, Sender<Message>> = HashMap::new();

        for topic_name in self.config.server.topic_names.clone() {
            self.create_topic_handler(
                topic_name,
                &mut topic_handles,
                &mut topic_handler_control_tx_map,
                Arc::clone(&topic_message_tx_map_mutex),
                logger_tx.clone(),
            );
        }
        let topic_handler_control_tx_map_arc: Arc<RwLock<HashMap<String, Sender<Message>>>> =
            Arc::new(RwLock::new(topic_handler_control_tx_map));

        if let Ok(listener) = listener_result {
            let keep_alive_time = self.config.server.keep_alive;
            for client_stream_result in listener.incoming() {
                let _ = logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Estableciendo conexión con el cliente".to_string(),
                });
                if let Ok(client_stream) = client_stream_result {
                    let _ = logger_tx.send(LoggerMessage {
                        level: LogLevel::INFO,
                        message: "Cliente recibido".to_string(),
                    });
                    let mut current_client_handler =
                        ClientHandler::new(logger_tx.clone(), keep_alive_time);
                    // hacemos arc clone del canal 1 para pasarselo al cliente handler actual
                    let topic_handler_control_tx_map_arc =
                        Arc::clone(&topic_handler_control_tx_map_arc); // Clonamos logger antes de pasar al cierre
                    let (topic_message_tx, topic_message_rx) = mpsc::channel::<Message>();
                    let client_id = generate_new_client_id();
                    match topic_message_tx_map_mutex.lock() {
                        Ok(mut unlocked_topic_message_tx_map) => {
                            unlocked_topic_message_tx_map
                                .insert(client_id.clone(), topic_message_tx);
                            let _ = logger_tx.clone().send(LoggerMessage {
                                level: LogLevel::INFO,
                                message: format!(
                                    "Cliente {} registrado en el mapa de transmisores de mensajes",
                                    client_id
                                ),
                            });
                        }
                        Err(_) => {
                            let _ = logger_tx.clone().send(LoggerMessage {
                                level: LogLevel::ERROR,
                                message: "Error al lockear el mapa de transmisores de mensajes"
                                    .to_string(),
                            });
                        }
                    }

                    let _cloned_topic_handler_control_tx_map_arc =
                        topic_handler_control_tx_map_arc.clone();
                    let cloned_logger_tx = logger_tx.clone(); //CLONE ANTES DE METERLO EN EL CLOSURE DEL THREAD#
                    let read_timeout = self.config.server.read_timeout as u64;
                    let handle: JoinHandle<()> = thread::spawn(move || {
                        let client_id = client_id.clone();
                        let mut client_stream = client_stream;
                        if client_stream
                            .set_read_timeout(Some(Duration::new(read_timeout, 0)))
                            .is_ok()
                        {
                            match current_client_handler.handle_client(
                                Arc::clone(&topic_handler_control_tx_map_arc),
                                topic_message_rx,
                                &mut client_stream,
                                client_id,
                            ) {
                                Ok(_) => {
                                    let _ = cloned_logger_tx.send(LoggerMessage {
                                        level: LogLevel::INFO,
                                        message: "Client handler creado".to_string(),
                                    });
                                }
                                Err(_) => {
                                    let _ = cloned_logger_tx.send(LoggerMessage {
                                        level: LogLevel::ERROR,
                                        message: "Error en client handler".to_string(),
                                    });
                                }
                            }
                        }
                    });

                    handles.push(handle);
                } else {
                    let _ = logger_tx.send(LoggerMessage {
                        level: LogLevel::ERROR,
                        message: "Error al enlazar la dirección del servidor".to_string(),
                    });
                }
            }
            common::utils::join_and_log_handles(handles, logger_tx.clone());
        }
        common::utils::join_and_log_handles(topic_handles, logger_tx.clone());
        let _ = logger_tx.send(LoggerMessage {
            level: LogLevel::INFO,
            message: "Fin de ejecución...".to_string(),
        });
        common::utils::join_handles(main_handles);
    }

    /// Creates a new topic handler and spawns its execution in a new thread.
    ///
    /// # Arguments
    ///
    /// * `topic_name` - The name of the topic to create a handler for.
    /// * `topic_handles` - A mutable reference to a vector of thread join handles for topic handlers.
    /// * `topic_handler_control_tx_map` - A mutable reference to a map of topic handler control transmitters.
    /// * `topic_message_tx_map_mutex` - An `Arc<Mutex<HashMap<String, Sender<Message>>>>` for topic message transmitters.
    /// * `logger_tx` - A logger message sender.
    fn create_topic_handler(
        &self,
        topic_name: String,
        topic_handles: &mut Vec<JoinHandle<()>>,
        topic_handler_control_tx_map: &mut HashMap<String, Sender<Message>>,
        topic_message_tx_map_mutex: TopicMessageTxMapMutex,
        logger_tx: Sender<LoggerMessage>,
    ) {
        let (control_tx, control_rx) = mpsc::channel::<Message>();
        topic_handler_control_tx_map.insert(topic_name.clone(), control_tx);
        let mut topic_handler = TopicHandler::new(
            Arc::clone(&topic_message_tx_map_mutex),
            control_rx,
            logger_tx.clone(),
            topic_name.clone(),
        );
        let topic_handler_thread = thread::spawn(move || {
            topic_handler.run();
        });
        topic_handles.push(topic_handler_thread);
    }
}

/// Generates a new client ID.
///
/// # Returns
///
/// A string representing the new client ID.
///
/// This function generates a random number between 0 and a very high number,
/// converts it to a string, and returns it. This string serves as the new client ID.
pub fn generate_new_client_id() -> String {
    let really_high_number = 100000000;
    let mut rng = rand::thread_rng();
    rng.gen_range(0..really_high_number).to_string()
}
