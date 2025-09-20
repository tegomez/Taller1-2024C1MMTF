use crate::models::{Camera, Incident};
use gtk::prelude::*;
use rand::Rng;
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, PartialEq)]
pub struct UIStructure {
    pub button_add_incident: gtk::Button,
    pub button_add_camera: gtk::Button,
    pub button_delete_camera: gtk::Button,
    pub entry_lat: gtk::Entry,
    pub entry_lng: gtk::Entry,
    pub entry_camera_id: gtk::Entry,
    pub entry_camera_lat: gtk::Entry,
    pub entry_camera_lng: gtk::Entry,
    pub drones_list_box: gtk::ListBox,
    pub cameras_list_box: gtk::ListBox,
    pub logs_list_box: gtk::ListBox,
    pub incidents_list_box: gtk::ListBox,
    pub map_container: gtk::Box,
}

impl UIStructure {
    pub fn new(builder: &gtk::Builder) -> UIStructure {
        let button_add_incident: gtk::Button = builder
            .object("button_add_incident")
            .expect("Failed to get object button_add_incident");
        let button_add_camera: gtk::Button = builder
            .object("button_add_camera")
            .expect("Failed to get object button_add_camera");
        let button_delete_camera: gtk::Button = builder
            .object("button_delete_camera")
            .expect("Failed to get object button_delete_camera");
        let entry_lat: gtk::Entry = builder
            .object("entry_lat")
            .expect("Failed to get object entry_lat");
        let entry_lng: gtk::Entry = builder
            .object("entry_lng")
            .expect("Failed to get object entry_lng");
        let entry_camera_id: gtk::Entry = builder
            .object("entry_camera_id")
            .expect("Failed to get object entry_camera_id");
        let entry_camera_lat: gtk::Entry = builder
            .object("entry_camera_lat")
            .expect("Failed to get object entry_camera_lat");
        let entry_camera_lng: gtk::Entry = builder
            .object("entry_camera_lng")
            .expect("Failed to get object entry_camera_lng");
        let drones_list_box: gtk::ListBox = builder
            .object("drones_listbox")
            .expect("Failed to get object drones_listbox");
        let cameras_list_box: gtk::ListBox = builder
            .object("cameras_listbox")
            .expect("Failed to get object cameras_listbox");
        let logs_list_box: gtk::ListBox = builder
            .object("logs_listbox")
            .expect("Failed to get object logs_listbox");
        let incidents_list_box: gtk::ListBox = builder
            .object("incident_listbox")
            .expect("Failed to get object incident_listbox");
        let map_container: gtk::Box = builder
            .object("map_container")
            .expect("Failed to get object map_container");

        UIStructure {
            button_add_incident,
            button_add_camera,
            button_delete_camera,
            entry_lat,
            entry_lng,
            entry_camera_id,
            entry_camera_lat,
            entry_camera_lng,
            drones_list_box,
            cameras_list_box,
            logs_list_box,
            incidents_list_box,
            map_container,
        }
    }
}
pub fn generate_random_id() -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(100..=100000)
}

pub fn setup_button_add_incident_event(ui_structure: &UIStructure, tx_incidents: Sender<Incident>) {
    let button_add = ui_structure.button_add_incident.clone();
    let cloned_ui_structure = ui_structure.clone();
    button_add.connect_clicked(move |_| {
        on_button_add_incident_clicked(cloned_ui_structure.clone(), tx_incidents.clone());
    });
}

pub fn on_button_add_incident_clicked(ui_structure: UIStructure, tx_incidents: Sender<Incident>) {
    let lat = ui_structure.entry_lat.text().parse::<f64>().unwrap_or(0.0);
    let lng = ui_structure.entry_lng.text().parse::<f64>().unwrap_or(0.0);

    let new_incident = Incident {
        id: generate_random_id(),
        lat,
        lng,
        status: "iniciado".to_string(),
    };

    match tx_incidents.send(new_incident.clone()) {
        Ok(_) => {
            println!("se envio incidente desde boton a server_manager")
        }
        Err(e) => {
            println!("fallo el envio de incidente desde boton a server_manager {e}");
        }
    }
}

pub fn setup_button_add_camera_event(
    ui_structure: &UIStructure,
    tx_cameras: Sender<Camera>,
    default_new_camera_status: String,
) {
    let button_add_camera = ui_structure.button_add_camera.clone();
    let cloned_ui_structure = ui_structure.clone();
    button_add_camera.connect_clicked(move |_| {
        on_button_add_camera_clicked(
            cloned_ui_structure.clone(),
            tx_cameras.clone(),
            default_new_camera_status.clone(),
        );
    });
}

pub fn on_button_add_camera_clicked(
    ui_structure: UIStructure,
    tx_cameras: Sender<Camera>,
    default_new_camera_status: String,
) {
    let id_text = ui_structure.entry_camera_id.text();
    if id_text.is_empty() {
        handle_add_camera(ui_structure.clone(), &tx_cameras, default_new_camera_status);
    } else {
        handle_modify_camera(ui_structure.clone(), &tx_cameras, default_new_camera_status);
    }
}

pub fn handle_add_camera(
    ui_structure: UIStructure,
    tx_cameras: &Sender<Camera>,
    default_new_camera_status: String,
) {
    let lat_text = ui_structure.entry_camera_lat.text();
    let lng_text = ui_structure.entry_camera_lng.text();

    // Determinar el próximo ID secuencial para la nueva cámara
    let new_id = generate_random_id();

    if lat_text.is_empty() || lng_text.is_empty() {
        println!("Latitude and Longitude are required to create a new camera.");
        return;
    }

    let lat = lat_text.parse::<f64>().unwrap_or(0.0);
    let lng = lng_text.parse::<f64>().unwrap_or(0.0);

    // Crear una cámara interna para agregar al estado de la aplicación
    let internal_camera = Camera {
        id: new_id, // Se inicializa con 0, el ID será asignado automáticamente por el sistema
        lat,
        lng,
        status: default_new_camera_status.clone(),
    };

    // Enviar la nueva cámara al server_manager a través del canal tx_cameras
    match tx_cameras.send(internal_camera.clone()) {
        Ok(_) => println!("Camera successfully added."),
        Err(e) => println!("Failed to send camera to server_manager: {e}"),
    }
}

pub fn handle_modify_camera(
    ui_structure: UIStructure,
    tx_cameras: &Sender<Camera>,
    default_new_camera_status: String,
) {
    let id_text = ui_structure.entry_camera_id.text();
    let lat_text = ui_structure.entry_camera_lat.text();
    let lng_text = ui_structure.entry_camera_lng.text();

    if id_text.is_empty() || lat_text.is_empty() || lng_text.is_empty() {
        println!("ID, Latitude, and Longitude are required to modify a camera.");
        return;
    }

    let id = id_text.parse::<i32>().unwrap_or(0);
    let lat = lat_text.parse::<f64>().unwrap_or(0.0);
    let lng = lng_text.parse::<f64>().unwrap_or(0.0);

    let internal_camera = Camera {
        id,
        lat,
        lng,
        status: default_new_camera_status.clone(),
    };
    match tx_cameras.send(internal_camera) {
        Ok(_) => println!("Camera successfully modified."),
        Err(e) => println!("Failed to send camera to server_manager: {e}"),
    }
}

pub fn setup_button_delete_camera_event(
    ui_structure: &UIStructure,
    tx_cameras: Sender<Camera>,
    disconnected_camera_status: String,
) {
    let button_delete_camera = ui_structure.button_delete_camera.clone();
    let cloned_ui_structure = ui_structure.clone();
    button_delete_camera.connect_clicked(move |_| {
        on_button_delete_camera_clicked(
            cloned_ui_structure.clone(),
            tx_cameras.clone(),
            disconnected_camera_status.clone(),
        );
    });
}

pub fn on_button_delete_camera_clicked(
    ui_structure: UIStructure,
    tx_cameras: Sender<Camera>,
    disconnected_camera_status: String,
) {
    let id_text = ui_structure.entry_camera_id.text();
    if id_text.is_empty() {
        println!("Camera ID is required to delete a camera.");
        return;
    }

    let id = id_text.parse::<i32>().unwrap_or(0);
    let camera = Camera {
        id,
        lat: 0.0,
        lng: 0.0,
        status: disconnected_camera_status,
    };
    match tx_cameras.send(camera.clone()) {
        Ok(_) => {
            println!("Camera successfully modified.");
        }
        Err(e) => {
            println!("Failed to send camera to server_manager: {e}");
        }
    }
}
