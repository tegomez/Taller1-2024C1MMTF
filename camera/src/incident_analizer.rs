use  crate::azure_config::AzureConfig;
use crate::azure_request;
use crate::camera::{CameraCoverageRange, Incident};
use common::logger::{LogLevel, LoggerMessage};
use rand::Rng;
use std::collections::HashSet;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::{fs, thread};

pub struct IncidentAnalyzer {}

impl Default for IncidentAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl IncidentAnalyzer {
    pub fn new() -> IncidentAnalyzer {
        Self {}
    }
    pub fn check_images_from_directory(
        _camera_id: usize,
        directory: String,
        sender: Sender<Incident>,
        config: AzureConfig,
        coverage_range: CameraCoverageRange,
        logger_tx: Sender<LoggerMessage>,
    ) {
        let _ = sender;
        let path = Path::new(directory.as_str());

        //Un hashset que guarda los archivos ya analizados
        let mut analyzed_files: HashSet<String> = HashSet::new();

        if path.is_dir() {
            loop {
                match fs::read_dir(path) {
                    Ok(entries) => {
                        for entry in entries.flatten() {
                           let entry_path = entry.path();
                                    if let Some(entry_path_str) = entry_path.to_str() {
                                        let entry_path_str = entry_path_str.to_string();
                                        if entry_path.is_file()
                                            && !analyzed_files.contains(&entry_path_str)
                                        {
                                            let entry_path_str_clone = entry_path_str.clone();
                                            let result =
                                                azure_request::analyze(entry_path, config.clone());
                                            analyzed_files.insert(entry_path_str);
                                            if result {
                                                let new_incident =
                                                    generate_incident_in_camera_range(
                                                        &coverage_range,
                                                    );
                                                if let Err(e) = sender.send(new_incident) {
                                                    let _ = logger_tx.send(LoggerMessage {
                                                        level: LogLevel::WARN,
                                                        message: format!(
                                                            "Failed to send incident: {}",
                                                            e
                                                        ),
                                                    });
                                                }
                                            } else {
                                                let _ = logger_tx.send(LoggerMessage {
                                                    level: LogLevel::WARN,
                                                    message: format!(
                                                        "No incident detected in file: {}",
                                                        entry_path_str_clone
                                                    ),
                                                });
                                            }
                                        }
                                    } else {
                                        println!(
                                            "Failed to convert path to string: {:?}",
                                            entry_path
                                        );
                                    }

                        }
                    }
                    Err(e) => println!("Failed to read directory: {}", e),
                }
                thread::sleep(Duration::from_secs(3));
            }
        } else {
            let _ = logger_tx.send(LoggerMessage {
                level: LogLevel::WARN,
                message: "La ruta proporcionada no es una carpeta.".to_string(),
            });
        }
    }
}

pub fn generate_incident_in_camera_range(coverage_range: &CameraCoverageRange) -> Incident {
    let mut rng = rand::thread_rng();
    let lat = rng.gen_range(coverage_range.min_lat..=coverage_range.max_lat);
    let lng = rng.gen_range(coverage_range.min_lng..=coverage_range.max_lng);
    let id = rng.gen_range(1..=1000000);
    Incident { id, lat, lng }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::sync::mpsc;
    use tempfile::tempdir;
    use tempfile::NamedTempFile;

    fn test_azure_config() -> AzureConfig {
        AzureConfig {
            key: "test_key".to_string(),
            analyze_url: "/computervision/imageanalysis:analyze".to_string(),
            features: "caption,read".to_string(),
            model_version: "latest".to_string(),
            language: "en".to_string(),
            api_version: "2024-02-01".to_string(),
            endpoint: "https://taller123.cognitiveservices.azure.com/".to_string(),
            keywords: vec![
                "accident".to_string(),
                "collision".to_string(),
                "crash".to_string(),
                "fire".to_string(),
                "explosion".to_string(),
                "theft".to_string(),
                "robbery".to_string(),
                "assault".to_string(),
                "fight".to_string(),
                "traffic".to_string(),
                "jam".to_string(),
                "congestion".to_string(),
                "emergency".to_string(),
                "disturbance".to_string(),
                "police".to_string(),
                "ambulance".to_string(),
                "smoke".to_string(),
                "weapon".to_string(),
                "vandalism".to_string(),
                "panic".to_string(),
                "riot".to_string(),
                "gun".to_string(),
            ],
            threshold: 0.3,
        }
    }
    #[test]
    fn test_directory_not_a_folder() {
        let (sender, _receiver) = mpsc::channel();
        let (logger_tx, _) = mpsc::channel();
        let config = test_azure_config();
        let coverage_range = CameraCoverageRange {
            min_lat: 0.0,
            max_lat: 0.0,
            min_lng: 0.0,
            max_lng: 0.0,
        };

        // Crea un archivo temporal en lugar de un directorio
        let temp_file = NamedTempFile::new().unwrap();
        IncidentAnalyzer::check_images_from_directory(
            1,
            temp_file.path().to_str().unwrap().to_string(),
            sender,
            config,
            coverage_range,
            logger_tx,
        );

        // Deberíamos ver "La ruta proporcionada no es una carpeta." como print
    }

    #[test]

    fn test_detect_new_files() {
        let (sender, receiver) = mpsc::channel();
        let config = test_azure_config();
        let coverage_range = CameraCoverageRange {
            min_lat: 0.0,
            max_lat: 1.0,
            min_lng: 0.0,
            max_lng: 1.0,
        };
        let (logger_tx, logger_rx) = mpsc::channel();

        // Crea un directorio temporal
        let temp_dir = tempdir().unwrap();
        let temp_dir_path = temp_dir.path().to_str().unwrap().to_string();

        // Simula un archivo de imagen en el directorio
        let temp_file_path = temp_dir.path().join("image.jpg");
        File::create(&temp_file_path).unwrap();

        // Ejecuta el analizador en un hilo separado
        let config_clone = config.clone();
        let coverage_range_clone = coverage_range.clone();
        let sender_clone = sender.clone();
        let temp_dir_path_clone = temp_dir_path.clone();

        let handle = thread::spawn(move || {
            IncidentAnalyzer::check_images_from_directory(
                1,
                temp_dir_path_clone,
                sender_clone,
                config_clone,
                coverage_range_clone,
                logger_tx,
            );
        });

        // Espera a que el archivo sea analizado
        thread::sleep(Duration::from_secs(5));

        // Verifica que se haya enviado un incidente
        match receiver.try_recv() {
            Ok(incident) => {
                assert!(incident.lat >= 0.0 && incident.lat <= 1.0);
                assert!(incident.lng >= 0.0 && incident.lng <= 1.0);
            }
            Err(_) => panic!("No incident was detected."),
        }

        handle.thread().unpark();
    }
}
