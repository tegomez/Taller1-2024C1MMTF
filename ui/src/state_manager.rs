use crate::drawing::draw_markers;
use crate::models::{AppState, Camera, Drone, Incident};
use gtk::prelude::{BoxExt, ContainerExt, WidgetExt};
use gtk::{gio, ListBox};
use webkit2gtk::{WebView, WebViewExt};

pub struct StateManager {
    pub state: AppState,
}

impl Default for StateManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StateManager {
    pub fn new() -> StateManager {
        Self {
            state: AppState {
                incidents: vec![],
                drones: vec![],
                cameras: vec![],
                logs: vec![],
            },
        }
    }

    pub fn handle_camera(
        &mut self,
        camera_id: i32,
        camera_lat: f64,
        camera_lng: f64,
        camera_status: String,
        cameras_list_box: &ListBox,
        map_view: &WebView,
    ) {
        let mut camera_is_registered = false;
        let mut has_been_modified = false;
        for (index, camera) in self.state.cameras.iter_mut().enumerate() {
            if camera.id == camera_id {
                if camera_status == *"Disconnected" {
                    self.state.cameras.remove(index);
                    return;
                }
                camera_is_registered = true;
                if camera.lat != camera_lat
                    || camera.lng != camera_lng
                    || camera.status != camera_status
                {
                    camera.lat = camera_lat;
                    camera.lng = camera_lng;
                    camera.status.clone_from(&camera_status);
                    has_been_modified = true;
                }
            }
        }
        if !camera_is_registered {
            self.state.cameras.push(Camera {
                id: camera_id,
                lat: camera_lat,
                lng: camera_lng,
                status: camera_status,
            });
            has_been_modified = true;
        }
        if has_been_modified {
            self.update_cameras_listbox(cameras_list_box);
            self.refresh_map(map_view);
        }
    }

    pub fn handle_drone(
        &mut self,
        drone_id: i32,
        drone_lat: f64,
        drone_lng: f64,
        drone_status: String,
        drone_battery: f64,
        drones_listbox: &ListBox,
        map_view: &WebView,
    ) {
        let mut drone_is_registered = false;
        let mut has_been_modified = false;

        for drone in &mut self.state.drones {
            if drone.id == drone_id {
                drone_is_registered = true;
                if drone.lat != drone_lat
                    || drone.lng != drone_lng
                    || drone.status != drone_status
                    || drone.battery_level != drone_battery
                {
                    drone.lat = drone_lat;
                    drone.lng = drone_lng;
                    drone.status.clone_from(&drone_status);
                    drone.battery_level = drone_battery;
                    has_been_modified = true;
                }
            }
        }
        if !drone_is_registered {
            self.state.drones.push(Drone {
                id: drone_id,
                lat: drone_lat,
                lng: drone_lng,
                status: drone_status,
                battery_level: drone_battery,
            });
            has_been_modified = true;
        }
        if has_been_modified {
            self.update_drones_listbox(drones_listbox);
            self.refresh_map(map_view);
        }
    }

    pub fn handle_incident(
        &mut self,
        id: i32,
        lat: f64,
        lng: f64,
        status: String,
        incidents_listbox: &ListBox,
        map_view: &WebView,
    ) {
        let mut incident_is_registered = false;
        let mut has_been_modified = false;
        for incident in &mut self.state.incidents {
            if incident.id == id {
                incident_is_registered = true;
                if incident.status != status.clone() {
                    incident.status.clone_from(&status);
                    has_been_modified = true;
                }
            }
        }
        if !incident_is_registered {
            self.state.incidents.push(Incident {
                id,
                lat,
                lng,
                status,
            });
            has_been_modified = true;
        }
        if has_been_modified {
            self.update_incident_listbox(incidents_listbox);
            self.refresh_map(map_view);
        }
    }

    pub fn update_drones_listbox(&mut self, drones_listbox: &ListBox) {
        drones_listbox.foreach(|child| {
            drones_listbox.remove(child);
        });
        for dron in &mut self.state.drones {
            let row = gtk::ListBoxRow::new();
            let label = gtk::Label::new(Some(&format!(
                "ID: {}, Lat: {}, Lng: {}, Estado: {}, Batería: {}%",
                dron.id, dron.lat, dron.lng, dron.status, dron.battery_level
            )));
            row.add(&label);
            drones_listbox.add(&row);
        }
        drones_listbox.show_all();
    }

    pub fn update_incident_listbox(&mut self, incident_listbox: &ListBox) {
        incident_listbox.foreach(|child| {
            incident_listbox.remove(child);
        });
        for incident in &mut self.state.incidents {
            let row = gtk::ListBoxRow::new();
            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 5);

            let label = gtk::Label::new(Some(&format!(
                "ID: {}, Lat: {}, Lng: {}, Status: {}",
                incident.id, incident.lat, incident.lng, incident.status
            )));

            hbox.pack_start(&label, true, true, 0);

            row.add(&hbox);
            incident_listbox.add(&row);
        }
        incident_listbox.show_all();
    }
    pub fn update_cameras_listbox(&mut self, cameras_listbox: &ListBox) {
        cameras_listbox.foreach(|child| {
            cameras_listbox.remove(child);
        });
        for camera in &mut self.state.cameras {
            let row = gtk::ListBoxRow::new();
            let label = gtk::Label::new(Some(&format!(
                "ID: {}, Lat: {}, Lng: {}, Estado: {}",
                camera.id, camera.lat, camera.lng, camera.status
            )));
            row.add(&label);
            cameras_listbox.add(&row);
        }
        cameras_listbox.show_all();
    }

    /*
    fn update_logs_listbox(&mut self, controls: &UIControls, logs: &[String]) {
        controls.logs_listbox.foreach(|child| {
            controls.logs_listbox.remove(child);
        });

        for log in logs {
            let row = gtk::ListBoxRow::new();
            let label = gtk::Label::new(Some(log));
            row.add(&label);
            controls.logs_listbox.add(&row);
        }
        controls.logs_listbox.show_all();
    }

     */

    pub fn refresh_map(&mut self, map_view: &WebView) {
        let clear_script = "window.map.eachLayer((layer) => {
        if (!!layer.toGeoJSON) {
            window.map.removeLayer(layer);
        }
    });";
        map_view.run_javascript(clear_script, None::<&gio::Cancellable>, |_| {});
        draw_markers(map_view, &self.state);
    }
}
