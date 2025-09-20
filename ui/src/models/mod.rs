/// Represents an incident with an ID, latitude, longitude, and status
#[derive(Clone, Debug, PartialEq)]
pub struct Incident {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
    pub status: String, // "iniciado" o "resuelto"
}

/// Represents a Dron in the monitoring system
#[derive(Clone, Debug, PartialEq)]
pub struct Drone {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
    pub status: String, // "en espera", "atendiendo un incidente", "regresando a la central"
    pub battery_level: f64, // percentage
}

/// Represents a Camera in the monitoring system
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub id: i32,
    pub lat: f64,
    pub lng: f64,
    pub status: String, // "ahorro de energia" o "activa"
}

/// Holds the application state
#[derive(Clone, Debug, PartialEq)]
pub struct AppState {
    pub incidents: Vec<Incident>,
    pub drones: Vec<Drone>,
    pub cameras: Vec<Camera>,
    pub logs: Vec<String>,
}

pub enum Report {
    Camera(i32, f64, f64, String),     //id, lat, lon, state
    Drone(i32, f64, f64, String, f64), //id, lat, lon, state, battery_level
    Incident(i32, f64, f64, String),   //id, lat, lon, resolved
}

impl Default for AppState {
    /// Creates a new AppState with default values
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// Creates a new AppState
    pub fn new() -> Self {
        AppState {
            incidents: vec![],
            drones: vec![],
            cameras: vec![],
            logs: vec![],
        }
    }
}
