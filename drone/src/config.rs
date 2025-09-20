use std::collections::HashMap;
use std::error::Error;
use std::fs;
#[derive(Clone, Debug, PartialEq)]
pub struct MqttConfig {
    pub host: String,
    pub port: String,
    pub topic_incidents: String,
    pub topic_drones: String,
    pub number_of_drones: i32,
    pub log_filename: String,
    pub log_level: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DroneRangeConfig {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
}
#[derive(Clone, Debug, PartialEq)]

pub struct DroneConfig {
    pub base_lat: f64,
    pub base_lng: f64,
    pub battery_level: f64,
    pub min_battery_level: f64,
    pub battery_drain_rate: f64,
    pub range: DroneRangeConfig,
    pub speed: f64,
    pub time_simulation_secs: u64,
    pub range_variation: f64,
    pub meters_per_degree: f64,
    pub minimum_incident_solvers: usize,
    pub time_simulation_iterations_for_solving: usize,
}
#[derive(Clone, Debug, PartialEq)]

pub struct TimeoutsConfig {
    pub read_timeout_secs: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub mqtt: MqttConfig,
    pub drone: DroneConfig,
    pub timeouts: TimeoutsConfig,
}

impl Config {
    pub fn from_file(file: &str) -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string(file)?;
        let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut current_section = String::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_string();
            } else {
                let mut parts = line.splitn(2, '=');
                let key = parts.next().unwrap().trim().to_string();
                let value = parts.next().unwrap().trim().to_string();
                sections
                    .entry(current_section.clone())
                    .or_default()
                    .insert(key, value);
            }
        }

        let mqtt_section = sections.get("mqtt").ok_or("Missing [mqtt] section")?;
        let drone_section = sections.get("drone").ok_or("Missing [drone] section")?;
        let timeouts_section = sections
            .get("timeouts")
            .ok_or("Missing [timeouts] section")?;

        let drone_range_section = HashMap::from([
            (
                "max_lat",
                drone_section
                    .get("range.max_lat")
                    .ok_or("Missing range.max_lat")?,
            ),
            (
                "max_lng",
                drone_section
                    .get("range.max_lng")
                    .ok_or("Missing range.max_lng")?,
            ),
            (
                "min_lat",
                drone_section
                    .get("range.min_lat")
                    .ok_or("Missing range.min_lat")?,
            ),
            (
                "min_lng",
                drone_section
                    .get("range.min_lng")
                    .ok_or("Missing range.min_lng")?,
            ),
        ]);

        Ok(Config {
            mqtt: MqttConfig {
                host: mqtt_section.get("host").ok_or("Missing host")?.to_string(),
                port: mqtt_section.get("port").ok_or("Missing port")?.to_string(),
                topic_incidents: mqtt_section
                    .get("topic_incidents")
                    .ok_or("Missing topic_incidents")?
                    .to_string(),
                topic_drones: mqtt_section
                    .get("topic_drones")
                    .ok_or("Missing topic_drones")?
                    .to_string(),
                number_of_drones: mqtt_section
                    .get("number_of_drones")
                    .ok_or("Missing number_of_drones")?
                    .parse()?,
                log_filename: mqtt_section
                    .get("log_filename")
                    .ok_or("Missing log filename")?
                    .to_string(),
                log_level: mqtt_section
                    .get("log_level")
                    .ok_or("Missing log level")?
                    .to_string(),
            },
            drone: DroneConfig {
                base_lat: drone_section
                    .get("base_lat")
                    .ok_or("Missing base_lat")?
                    .parse()?,
                base_lng: drone_section
                    .get("base_lng")
                    .ok_or("Missing base_lng")?
                    .parse()?,
                battery_level: drone_section
                    .get("battery_level")
                    .ok_or("Missing battery_level")?
                    .parse()?,
                min_battery_level: drone_section
                    .get("min_battery_level")
                    .ok_or("Missing min_battery_level")?
                    .parse()?,
                battery_drain_rate: drone_section
                    .get("battery_drain_rate")
                    .ok_or("Missing battery_drain_rate")?
                    .parse()?,
                range: DroneRangeConfig {
                    max_lat: drone_range_section.get("max_lat").unwrap().parse()?,
                    max_lng: drone_range_section.get("max_lng").unwrap().parse()?,
                    min_lat: drone_range_section.get("min_lat").unwrap().parse()?,
                    min_lng: drone_range_section.get("min_lng").unwrap().parse()?,
                },
                speed: drone_section.get("speed").ok_or("Missing speed")?.parse()?,
                time_simulation_secs: drone_section
                    .get("time_simulation_secs")
                    .ok_or("Missing time simulation secs")?
                    .parse()?,
                range_variation: drone_section
                    .get("range_variation")
                    .ok_or("Missing range_variation")?
                    .parse()?,
                meters_per_degree: drone_section
                    .get("meters_per_degree")
                    .ok_or("Missing meters_per_degree")?
                    .parse()?,
                minimum_incident_solvers: drone_section
                    .get("minimum_incident_solvers")
                    .ok_or("Missing minimum_incident_solvers")?
                    .parse()?,
                time_simulation_iterations_for_solving: drone_section
                    .get("time_simulation_iterations_for_solving")
                    .ok_or("Missing time_simulation_iterations_for_solving")?
                    .parse()?,
            },
            timeouts: TimeoutsConfig {
                read_timeout_secs: timeouts_section
                    .get("read_timeout_secs")
                    .ok_or("Missing read_timeout_secs")?
                    .parse()?,
            },
        })
    }
}
