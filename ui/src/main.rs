mod config;
mod drawing;
mod models;
mod ui;

use crate::models::Report;
use gtk::glib;
use gtk::prelude::*;
use gtk::Window;

use std::sync::mpsc;
use std::sync::mpsc::channel;
use std::thread;
mod server_manager;
mod state_manager;

use crate::config::Config;
use crate::drawing::initialize_map;
use crate::ui::UIStructure;
use common::logger::{Logger, LoggerMessage};
use std::thread::JoinHandle;
use webkit2gtk::WebView;

/// Main function to initialize GTK and set up the UI
fn main() {
    let config = Config::from_file("config.txt").expect("Failed to read config file");
    let (logger_tx, logger_rx) = mpsc::channel::<LoggerMessage>();
    let mut main_handles: Vec<JoinHandle<()>> = vec![];
    let logger_option = Logger::new("error".to_string(), "ui_log".to_string());
    Logger::handle_option_and_run_thread(logger_option, logger_rx, &mut main_handles);
    if gtk::init().is_err() {
        println!("Failed to initialize GTK.");
        return;
    }
    let (tx_ui, rx_ui) = glib::MainContext::channel::<Report>(glib::PRIORITY_DEFAULT);

    let (tx_incidents, rx_incidents) = channel();
    let (tx_cameras, rx_cameras) = channel();

    let glade_src = include_str!("app.glade");
    let builder = gtk::Builder::from_string(glade_src);
    let window: Window = builder.object("window1").unwrap();

    let ui_structure = UIStructure::new(&builder);

    ui::setup_button_add_incident_event(&ui_structure, tx_incidents);
    ui::setup_button_add_camera_event(
        &ui_structure,
        tx_cameras.clone(),
        config.mqtt.default_new_camera_status.clone(),
    );
    ui::setup_button_delete_camera_event(
        &ui_structure,
        tx_cameras.clone(),
        config.mqtt.disconnected_camera_status.clone(),
    );

    let map_view = WebView::new();
    initialize_map(&map_view);

    ui_structure
        .map_container
        .pack_start(&map_view, true, true, 0);

    let server_handle = thread::spawn(move || {
        server_manager::run_server(
            rx_incidents,
            rx_cameras,
            tx_ui,
            logger_tx.clone(),
            config.clone(),
        );
    });

    let mut state_manager = state_manager::StateManager::new();
    rx_ui.attach(None, move |report| {
        match report {
            Report::Camera(camera_id, camera_lat, camera_lng, camera_status) => {
                state_manager.handle_camera(
                    camera_id,
                    camera_lat,
                    camera_lng,
                    camera_status,
                    &ui_structure.cameras_list_box,
                    &map_view,
                );
            }
            Report::Drone(drone_id, drone_lat, drone_lng, drone_status, drone_battery) => {
                state_manager.handle_drone(
                    drone_id,
                    drone_lat,
                    drone_lng,
                    drone_status,
                    drone_battery,
                    &ui_structure.drones_list_box,
                    &map_view,
                );
            }
            Report::Incident(id, lat, lng, resolved) => {
                state_manager.handle_incident(
                    id,
                    lat,
                    lng,
                    resolved,
                    &ui_structure.incidents_list_box,
                    &map_view,
                );
            }
        }
        glib::Continue(true)
    });

    window.show_all();
    gtk::main();

    // Join del thread del servidor
    if let Err(e) = server_handle.join() {
        println!("Error al unir el thread del servidor: {:?}", e);
    }

    common::utils::join_handles(main_handles);
}
