use std::collections::HashMap;
use std::error::Error;
use std::fs;

#[derive(Clone, Debug, PartialEq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub keep_alive: u16,
    pub log_filename: String,
    pub log_level: String,
    pub topic_names: Vec<String>,
    pub read_timeout: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DroneConfig {
    pub max_distance: u32,
    pub battery_duration: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraConfig {
    pub locations: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub server: ServerConfig,
    pub drone: DroneConfig,
    pub cameras: CameraConfig,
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
                let key = parts
                    .next()
                    .ok_or("No key found in line")?
                    .trim()
                    .to_string();
                let value = parts
                    .next()
                    .ok_or("No value found in line")?
                    .trim()
                    .to_string();
                sections
                    .entry(current_section.clone())
                    .or_default()
                    .insert(key, value);
            }
        }

        let server_section = sections.get("server").ok_or("Missing [server] section")?;
        let drone_section = sections.get("drone").ok_or("Missing [drone] section")?;
        let cameras_section = sections.get("cameras").ok_or("Missing [cameras] section")?;

        Ok(Config {
            server: ServerConfig {
                host: server_section
                    .get("host")
                    .ok_or("Missing host")?
                    .to_string(),
                port: server_section.get("port").ok_or("Missing port")?.parse()?,
                keep_alive: server_section
                    .get("keep_alive")
                    .ok_or("Missing keep_alive")?
                    .parse()?,
                log_filename: server_section
                    .get("log_filename")
                    .ok_or("Missing log filename")?
                    .to_string(),
                log_level: server_section
                    .get("log_level")
                    .ok_or("Missing log level")?
                    .to_string(),
                topic_names: server_section
                    .get("topic_names")
                    .ok_or("Missing topic names")?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect(),
                read_timeout: server_section
                    .get("read_timeout")
                    .ok_or("Missing log level")?
                    .parse()?,
            },
            drone: DroneConfig {
                max_distance: drone_section
                    .get("max_distance")
                    .ok_or("Missing max_distance")?
                    .parse()?,
                battery_duration: drone_section
                    .get("battery_duration")
                    .ok_or("Missing battery_duration")?
                    .parse()?,
            },
            cameras: CameraConfig {
                locations: cameras_section
                    .get("locations")
                    .ok_or("Missing locations")?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect(),
            },
        })
    }
}
