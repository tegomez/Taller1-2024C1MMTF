use std::fs::File;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::thread;
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

// Define los niveles de log
#[derive(Debug)]
pub enum LogLevel {
    INFO,
    WARN,
    ERROR,
}

impl LogLevel {
    fn from_str(s: &str) -> Option<LogLevel> {
        match s {
            "info" => Some(LogLevel::INFO),
            "warn" => Some(LogLevel::WARN),
            "error" => Some(LogLevel::ERROR),
            _ => None,
        }
    }
}

pub enum WriterType {
    Drone,
    Camera,
    TopicHandler,
    ClientHandler,
}

pub struct LoggerMessage {
    pub level: LogLevel,
    pub message: String,
}

pub struct Logger {
    level: LogLevel,
    file: File,
}

impl Logger {
    pub fn new(level: String, filename: String) -> Option<Self> {
        match LogLevel::from_str(level.as_str()) {
            Some(log_level) => {
                match OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(filename.as_str())
                {
                    Ok(file) => Some(Logger {
                        level: log_level,
                        file,
                    }),
                    Err(e) => {
                        println!("No se pudo levantar logger, error: {}", e);
                        None
                    }
                }
            }
            None => {
                println!("No se pudo parsear el log level e inicializarlo");
                None
            }
        }
    }
    pub fn run(&mut self, logger_rx: Receiver<LoggerMessage>) {
        for message in logger_rx {
            //cuando hayan termiando todos los threads, cerramos y nos hacen el join
            self.log(message.level, message.message.as_str());
        }
    }
    pub fn log(&mut self, level: LogLevel, message: &str) {
        if self.should_log(&level) {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let log_message = format!("[{:?}] {}: {}\n", level, timestamp, message);
            match self.file.write_all(log_message.as_bytes()) {
                Ok(_) => {}
                Err(_) => {
                    println!("No se pudo escribir en el archivo de log")
                }
            }
        }
    }

    pub fn should_log(&self, level: &LogLevel) -> bool {
        matches!(
            (&self.level, level),
            (LogLevel::ERROR, LogLevel::ERROR)
                | (LogLevel::WARN, LogLevel::WARN)
                | (LogLevel::WARN, LogLevel::ERROR)
                | (LogLevel::INFO, _)
        )
    }

    pub fn handle_option_and_run_thread(
        logger_option: Option<Logger>,
        logger_rx: Receiver<LoggerMessage>,
        main_handles: &mut Vec<JoinHandle<()>>,
    ) {
        match logger_option {
            None => {}
            Some(mut logger) => {
                let logger_handle: JoinHandle<()> = thread::spawn(move || {
                    logger.run(logger_rx);
                });
                main_handles.push(logger_handle);
            }
        }
    }
}
