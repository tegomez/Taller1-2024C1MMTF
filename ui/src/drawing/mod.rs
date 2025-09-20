use crate::models::{AppState, Camera, Drone, Incident};
use webkit2gtk::{gio, WebView, WebViewExt};

/// Trait representing drawable objects on the map.
pub trait Drawable {
    /// Returns the JavaScript script to create a marker for the drawable object.
    fn get_marker_script(&self) -> String;

    /// Draws the marker on the map.
    ///
    /// # Arguments
    ///
    /// * `map_view` - Reference to the WebView containing the map.
    fn draw(&self, map_view: &WebView) {
        let script = self.get_marker_script();
        map_view.run_javascript(&script, None::<&gio::Cancellable>, |_| {});
    }
}

impl Drawable for Incident {
    fn get_marker_script(&self) -> String {
        if self.status == "Resolved" {
            format!(
                "L.marker([{}, {}], {{icon: solvedIncidentIcon}}).addTo(window.map).bindPopup('Incident ID: {}');",
                self.lat, self.lng, self.id
            )
        } else {
            format!(
                "L.marker([{}, {}], {{icon: incidentIcon}}).addTo(window.map).bindPopup('Incident ID: {}');",
                self.lat, self.lng, self.id
            )
        }
    }
}

impl Drawable for Drone {
    fn get_marker_script(&self) -> String {
        format!(
            "L.marker([{}, {}], {{icon: dronIcon}}).addTo(window.map).bindPopup('Dron ID: {}');",
            self.lat, self.lng, self.id
        )
    }
}

impl Drawable for Camera {
    fn get_marker_script(&self) -> String {
        format!(
            "L.marker([{}, {}], {{icon: cameraIcon}}).addTo(window.map).bindPopup('Camera ID: {}');",
            self.lat, self.lng, self.id
        )
    }
}

/// Initializes the map in the WebView.
///
/// # Arguments
///
/// * `map_view` - Reference to the WebView where the map will be displayed.
pub fn initialize_map(map_view: &WebView) {
    let map_html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Leaflet Map</title>
            <meta charset="utf-8" />
            <meta name="viewport" content="width=device-width, initial-scale=1.0">
            <link rel="stylesheet" href="https://unpkg.com/leaflet/dist/leaflet.css" />
            <style>
                #map { height: 100%; }
                html, body { height: 100%; margin: 0; padding: 0; }

                .solved-incident-marker {
                    background-image: url('https://www.iconpacks.net/icons/2/free-location-icon-2955-thumb.png');
                    background-size: cover;
                    width: 150px;
                    height: 150px;
                    border-radius: 100%;
                    position: absolute;
                    z-index: 1000;
                }

                .incident-marker {
                    background-image: url('https://www.iconpacks.net/icons/2/free-icon-pin-location-4345.png');
                    background-size: cover;
                    width: 150px;
                    height: 150px;
                    border-radius: 100%;
                    position: absolute;
                    z-index: 1000;
                }

                .dron-marker {
                    background-image: url('https://static.vecteezy.com/system/resources/thumbnails/024/673/802/small_2x/drone-flying-on-farming-to-inspection-and-scanning-the-area-for-monitoring-smart-farming-and-researching-technology-concept-transparent-background-ai-generated-generative-ai-png.png');
                    background-size: cover;
                    width: 150px;
                    height: 150px;
                    border-radius: 100%;
                    position: absolute;
                    z-index: 1000;
                }

                .camera-marker {
                    background-image: url('https://png.pngtree.com/png-vector/20230909/ourmid/pngtree-cctv-camera-3d-rendering-png-image_10012692.png');
                    background-size: cover;
                    width: 150px;
                    height: 150px;
                    border-radius: 100%;
                    position: absolute;
                    z-index: 1000;
                }

            </style>
        </head>
        <body>
            <div id="map"></div>
            <script src="https://unpkg.com/leaflet/dist/leaflet.js"></script>
            <script>
                var map = L.map('map').setView([-34.608, -58.381], 14);
                L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
                    attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors'
                }).addTo(map);
                window.map = map;
                var solvedIncidentIcon = L.divIcon({className: 'solved-incident-marker', iconSize: [30,30]});
                var incidentIcon = L.divIcon({className: 'incident-marker', iconSize: [30,30]});
                var dronIcon = L.divIcon({className: 'dron-marker', iconSize: [40,40]});
                var cameraIcon = L.divIcon({className: 'camera-marker',iconSize: [40,40]});

            </script>
        </body>
        </html>
    "#;

    map_view.load_html(map_html, None);
}

/// Draws all markers on the map based on the application state.
///
/// # Arguments
///
/// * `map_view` - Reference to the WebView containing the map.
/// * `state` - Reference to the application state.
pub fn draw_markers(map_view: &WebView, state: &AppState) {
    for incident in &state.incidents {
        incident.draw(map_view);
    }
    for dron in &state.drones {
        dron.draw(map_view);
    }
    for camera in &state.cameras {
        camera.draw(map_view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Camera, Drone, Incident};

    #[test]
    fn test_drawable_trait_for_incident() {
        let incident = Incident {
            id: 1,
            lat: -34.6175,
            lng: -58.3689,
            status: "iniciado".to_string(),
        };
        let expected_script =
            "L.marker([-34.6175, -58.3689], {icon: incidentIcon}).addTo(window.map).bindPopup('Incident ID: 1');";
        assert_eq!(incident.get_marker_script(), expected_script);
    }

    #[test]
    fn test_drawable_trait_for_dron() {
        let dron = Drone {
            id: 1,
            lat: -34.6176,
            lng: -58.3688,
            status: "en espera".to_string(),
            battery_level: 100.0,
        };
        let expected_script =
            "L.marker([-34.6176, -58.3688], {icon: dronIcon}).addTo(window.map).bindPopup('Dron ID: 1');";
        assert_eq!(dron.get_marker_script(), expected_script);
    }

    #[test]
    fn test_drawable_trait_for_camera() {
        let camera = Camera {
            id: 1,
            lat: -34.6177,
            lng: -58.3687,
            status: "activa".to_string(),
        };
        let expected_script =
            "L.marker([-34.6177, -58.3687], {icon: cameraIcon}).addTo(window.map).bindPopup('Camera ID: 1');";
        assert_eq!(camera.get_marker_script(), expected_script);
    }
}
