use std::collections::HashMap;
use std::error::Error;
use std::fs;

#[derive(Clone, Debug, PartialEq)]
pub struct MqttConfig {
    pub host: String,
    pub port: String,
    pub topic_incidents: String,
    pub topic_camera: String,
    pub log_filename: String,
    pub log_level: String,
    pub read_timeout: u64,
    pub dynamic_camera_user: String,
    pub dynamic_camera_password: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraRangeConfig {
    pub max_lat: f64,
    pub max_lng: f64,
    pub min_lat: f64,
    pub min_lng: f64,
    pub range_variation: f64,
    pub meters_per_degree: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraInitialConfig {
    pub lat_1: f64,
    pub lng_1: f64,
    pub lat_2: f64,
    pub lng_2: f64,
    pub lat_3: f64,
    pub lng_3: f64,
    pub lat_4: f64,
    pub lng_4: f64,
    pub lat_5: f64,
    pub lng_5: f64,
    pub lat_6: f64,
    pub lng_6: f64,
    pub lat_7: f64,
    pub lng_7: f64,
    pub lat_8: f64,
    pub lng_8: f64,
    pub lat_9: f64,
    pub lng_9: f64,
    pub time_per_sleep: u64,
    pub number_of_default_cameras: usize,
    pub path_string: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub mqtt: MqttConfig,
    pub camera_range: CameraRangeConfig,
    pub camera_initial: CameraInitialConfig,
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
        let camera_range_section = sections.get("camara").ok_or("Missing [camara] section")?;
        let camera_initial_section = sections.get("camara").ok_or("Missing [camara] section")?;

        Ok(Config {
            mqtt: MqttConfig {
                host: mqtt_section.get("host").ok_or("Missing host")?.to_string(),
                port: mqtt_section.get("port").ok_or("Missing port")?.to_string(),
                topic_incidents: mqtt_section
                    .get("topic_incidents")
                    .ok_or("Missing topic_incidents")?
                    .to_string(),
                topic_camera: mqtt_section
                    .get("topic_camera")
                    .ok_or("Missing topic_camera")?
                    .to_string(),
                log_filename: mqtt_section
                    .get("log_filename")
                    .ok_or("Missing log filename")?
                    .to_string(),
                log_level: mqtt_section
                    .get("log_level")
                    .ok_or("Missing log level")?
                    .to_string(),
                read_timeout: mqtt_section
                    .get("read_timeout")
                    .ok_or("Missing read_timeout")?
                    .parse()?,
                dynamic_camera_user: mqtt_section
                    .get("dynamic_camera_user")
                    .ok_or("Missing log filename")?
                    .to_string(),
                dynamic_camera_password: mqtt_section
                    .get("dynamic_camera_password")
                    .ok_or("Missing log filename")?
                    .to_string(),
            },
            camera_range: CameraRangeConfig {
                max_lat: camera_range_section
                    .get("range.max_lat")
                    .ok_or("Missing range.max_lat")?
                    .parse()?,
                max_lng: camera_range_section
                    .get("range.max_lng")
                    .ok_or("Missing range.max_lng")?
                    .parse()?,
                min_lat: camera_range_section
                    .get("range.min_lat")
                    .ok_or("Missing range.min_lat")?
                    .parse()?,
                min_lng: camera_range_section
                    .get("range.min_lng")
                    .ok_or("Missing range.min_lng")?
                    .parse()?,
                range_variation: camera_range_section
                    .get("range_variation")
                    .ok_or("Missing range_variation")?
                    .parse()?,
                meters_per_degree: camera_range_section
                    .get("meters_per_degree")
                    .ok_or("Missing range_variation")?
                    .parse()?,
            },
            camera_initial: CameraInitialConfig {
                lat_1: camera_initial_section
                    .get("lat_1")
                    .ok_or("Missing lat_1")?
                    .parse()?,
                lng_1: camera_initial_section
                    .get("lng_1")
                    .ok_or("Missing lng_1")?
                    .parse()?,
                lat_2: camera_initial_section
                    .get("lat_2")
                    .ok_or("Missing lat_2")?
                    .parse()?,
                lng_2: camera_initial_section
                    .get("lng_2")
                    .ok_or("Missing lng_2")?
                    .parse()?,
                lat_3: camera_initial_section
                    .get("lat_3")
                    .ok_or("Missing lat_3")?
                    .parse()?,
                lng_3: camera_initial_section
                    .get("lng_3")
                    .ok_or("Missing lng_3")?
                    .parse()?,
                lat_4: camera_initial_section
                    .get("lat_4")
                    .ok_or("Missing lat_4")?
                    .parse()?,
                lng_4: camera_initial_section
                    .get("lng_4")
                    .ok_or("Missing lng_4")?
                    .parse()?,
                lat_5: camera_initial_section
                    .get("lat_5")
                    .ok_or("Missing lat_5")?
                    .parse()?,
                lng_5: camera_initial_section
                    .get("lng_5")
                    .ok_or("Missing lng_5")?
                    .parse()?,
                lat_6: camera_initial_section
                    .get("lat_6")
                    .ok_or("Missing lat_6")?
                    .parse()?,
                lng_6: camera_initial_section
                    .get("lng_6")
                    .ok_or("Missing lng_6")?
                    .parse()?,
                lat_7: camera_initial_section
                    .get("lat_7")
                    .ok_or("Missing lat_7")?
                    .parse()?,
                lng_7: camera_initial_section
                    .get("lng_7")
                    .ok_or("Missing lng_7")?
                    .parse()?,
                lat_8: camera_initial_section
                    .get("lat_8")
                    .ok_or("Missing lat_8")?
                    .parse()?,
                lng_8: camera_initial_section
                    .get("lng_8")
                    .ok_or("Missing lng_8")?
                    .parse()?,
                lat_9: camera_initial_section
                    .get("lat_9")
                    .ok_or("Missing lat_9")?
                    .parse()?,
                lng_9: camera_initial_section
                    .get("lng_9")
                    .ok_or("Missing lng_9")?
                    .parse()?,
                time_per_sleep: camera_initial_section
                    .get("time_per_sleep")
                    .ok_or("Missing time_per_sleep")?
                    .parse()?,
                number_of_default_cameras: camera_initial_section
                    .get("number_of_default_cameras")
                    .ok_or("Missing number_of_default_cameras")?
                    .parse()?,
                path_string: camera_initial_section
                    .get("path_string")
                    .ok_or("Missing path_string")?
                    .parse()?,
            },
        })
    }
}
