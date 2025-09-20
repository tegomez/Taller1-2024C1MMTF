use camera::camera::Camera;
use camera::config::Config;
use camera::utils::{image_checker, initialize_directory};
use camera::{azure_config, camera_listener};

use std::fs::File;
use std::io::BufRead;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::{io, thread};

use azure_config::AzureConfig;
use camera::incident_analizer::IncidentAnalyzer;
use camera_listener::listen_to_new_cameras;
use common::logger::{Logger, LoggerMessage};

fn main() {
    let mut camera_handles: Vec<JoinHandle<()>> = vec![];
    let mut image_check_handles: Vec<JoinHandle<()>> = vec![];
    let mut main_handles: Vec<JoinHandle<()>> = vec![];
    let _incident_analyzer = IncidentAnalyzer::new();

    let camera_users =
        read_users_file(r#"../camera/users.txt"#).expect("Failed to read users file");

    let config =
        Config::from_file(r#"../camera/config.txt"#).expect("Failed to load configuration");

    let azure_config = AzureConfig::from_file(r#"../camera/config_azure.txt"#)
        .expect("Failed to load Azure configuration");

    let (logger_tx, logger_rx) = mpsc::channel::<LoggerMessage>();

    let logger_option = Logger::new(
        config.mqtt.log_level.clone(),
        config.mqtt.log_filename.clone(),
    );

    Logger::handle_option_and_run_thread(logger_option, logger_rx, &mut main_handles);

    let azure_config_cloned = azure_config.clone();
    let logger_tx_clone = logger_tx.clone();
    let camera_listener_thread = thread::spawn(move || {
        listen_to_new_cameras(azure_config_cloned, logger_tx_clone);
    });

    for (i, (username, password)) in camera_users
        .iter()
        .enumerate()
        .take(config.camera_initial.number_of_default_cameras)
    {
        let (sender, receiver) = mpsc::channel();
        let new_id = i + 1;
        let camera = Camera::new(config.clone(), new_id, username.clone(), password.clone());
        let directory = initialize_directory(new_id, config.clone());
        let image_checker_thread = image_checker(
            new_id,
            directory,
            sender.clone(),
            azure_config.clone(),
            camera.clone(),
            logger_tx.clone(),
        );
        image_check_handles.push(image_checker_thread);
        let mut camera_clone = camera.clone();
        let logger_tx_clone = logger_tx.clone();
        let camera_thread = thread::spawn(move || {
            camera_clone.run(receiver, logger_tx_clone);
        });
        camera_handles.push(camera_thread);
    }
    common::utils::join_handles(camera_handles);
    common::utils::join_handles(image_check_handles);
    common::utils::join_handles(main_handles);
    common::utils::join_handle(camera_listener_thread);
}

fn read_users_file(filename: &str) -> io::Result<Vec<(String, String)>> {
    let file = File::open(filename)?;
    let reader = io::BufReader::new(file);
    let mut users = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() == 2 {
            users.push((parts[0].to_string(), parts[1].to_string()));
        }
    }
    Ok(users)
}
