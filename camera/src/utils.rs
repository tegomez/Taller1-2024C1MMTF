use common::logger::LoggerMessage;
use std::fs;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::thread;

use crate::azure_config::AzureConfig;
use crate::camera::{Camera, Incident};
use crate::config::Config;
use crate::incident_analizer::IncidentAnalyzer;

pub fn initialize_directory(camera_id: usize, config: Config) -> String {
    let path_string = format!("{}{}", config.camera_initial.path_string, camera_id);
    let path = Path::new(path_string.as_str());
    if !path.exists() {
        match fs::create_dir(path) {
            Ok(_) => {
                println!("Se creó la carpeta '{}'", path_string);
            }
            Err(e) => eprintln!("Error al crear la carpeta '{}': {}", path_string, e),
        }
    }
    path_string
}

pub fn image_checker(
    id: usize,
    directory: String,
    sender: Sender<Incident>,
    azure_config: AzureConfig,
    camera: Camera,
    logger_tx: Sender<LoggerMessage>,
) -> thread::JoinHandle<()> {
    let logger_tx_cloned = logger_tx.clone();
    thread::spawn(move || {
        IncidentAnalyzer::check_images_from_directory(
            id,
            directory,
            sender.clone(),
            azure_config.clone(),
            camera.coverage_range.clone(),
            logger_tx_cloned,
        );
    })
}
