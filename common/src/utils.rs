use crate::logger::{LogLevel, LoggerMessage};
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

pub fn join_handle(handle: JoinHandle<()>) {
    match handle.join() {
        Ok(_) => {
            println!("Handleo exitoso");
        }
        Err(_) => {
            println!("Handleo fallido");
        }
    }
}
pub fn join_handles(handles: Vec<JoinHandle<()>>) {
    for handle in handles {
        join_handle(handle);
    }
}

pub fn join_and_log_handles(handles: Vec<JoinHandle<()>>, logger_tx: Sender<LoggerMessage>) {
    for handle in handles {
        match handle.join() {
            Ok(_) => {
                let _ = logger_tx.send(LoggerMessage {
                    level: LogLevel::INFO,
                    message: "Handle thread joineado correctamente".to_string(),
                });
            }
            Err(_) => {
                let _ = logger_tx.send(LoggerMessage {
                    level: LogLevel::WARN,
                    message: "No se pudo joinear al handler".to_string(),
                });
            }
        }
    }
}

pub fn meters_to_lat_diff(meters: f64, meters_per_degree: f64) -> f64 {
    meters / meters_per_degree
}

pub fn meters_to_lng_diff(origin_lat: f64, meters: f64, meters_per_degree: f64) -> f64 {
    let latitude_rad = origin_lat.to_radians();
    meters / (meters_per_degree * latitude_rad.cos())
}
