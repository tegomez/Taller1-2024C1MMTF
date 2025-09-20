use std::collections::HashMap;
use std::error::Error;
use std::fs;

#[derive(Clone, Debug, PartialEq)]
pub struct MqttConfig {
    pub host: String,
    pub port: String,
    pub topic_incidents: String,
    pub topic_drone: String,
    pub topic_camera: String,
    pub username: String,
    pub password: String,
    pub default_new_camera_status: String,
    pub disconnected_camera_status: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub mqtt: MqttConfig,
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

        Ok(Config {
            mqtt: MqttConfig {
                host: mqtt_section.get("host").ok_or("Missing host")?.to_string(),
                port: mqtt_section.get("port").ok_or("Missing port")?.to_string(),
                topic_incidents: mqtt_section
                    .get("topic_incidents")
                    .ok_or("Missing topic_incidents")?
                    .to_string(),
                topic_drone: mqtt_section
                    .get("topic_drone")
                    .ok_or("Missing topic_drones")?
                    .to_string(),
                topic_camera: mqtt_section
                    .get("topic_camera")
                    .ok_or("Missing topic_cameras")?
                    .to_string(),
                username: mqtt_section
                    .get("username")
                    .ok_or("Missing username")?
                    .to_string(),
                password: mqtt_section
                    .get("password")
                    .ok_or("Missing password")?
                    .to_string(),
                default_new_camera_status: mqtt_section
                    .get("default_new_camera_status")
                    .ok_or("Missing default_new_camera_status")?
                    .to_string(),
                disconnected_camera_status: mqtt_section
                    .get("disconnected_camera_status")
                    .ok_or("Missing disconnected_camera_status")?
                    .to_string(),
            },
        })
    }
}
