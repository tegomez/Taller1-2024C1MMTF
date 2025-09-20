use reqwest::blocking::{Client, Response};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use crate::azure_config::AzureConfig;

fn contains_keywords(text: &str, keywords: &[String]) -> bool {
    for keyword in keywords {
        if text.to_lowercase().contains(keyword) {
            return true;
        }
    }
    false
}

pub struct AnalyzeResult {
    confidence: f64,
    text: String,
}

pub fn parse_result(response: Response) -> Option<AnalyzeResult> {
    let analysis: HashMap<String, Value> = response.json().ok()?;
    let caption_result = analysis.get("captionResult")?;
    let text = caption_result.get("text")?.as_str()?;
    let confidence = caption_result.get("confidence")?.as_f64()?;

    Some(AnalyzeResult {
        confidence,
        text: text.to_string(),
    })
}

pub fn read_image(path: PathBuf, buffer: &mut Vec<u8>) {
    // Abre la imagen en modo binario
    if let Ok(mut file) = File::open(path) {
        if file.read_to_end(buffer).is_ok() {}
    }
}
pub fn analyze(path: PathBuf, config: AzureConfig) -> bool {
    let analyze_url = format!("{}{}", &config.endpoint, &config.analyze_url);
    let mut buffer = Vec::new();
    read_image(path, &mut buffer);

    // Los parámetros de la solicitud
    let params = [
        ("features", &config.features),
        ("model-version", &config.model_version),
        ("language", &config.language),
        ("api-version", &config.api_version),
    ];

    // Crear un cliente HTTP
    let client = Client::new();

    match client
        .post(analyze_url)
        .query(&params)
        .header("Ocp-Apim-Subscription-Key", &config.key)
        .header("Content-Type", "application/octet-stream")
        .body(buffer)
        .send()
    {
        Ok(response) => {
            if response.status().is_success() {
                match parse_result(response) {
                    Some(analyze_result) => {
                        contains_keywords(analyze_result.text.as_str(), &config.keywords)
                            && confidence_is_above_threshold(
                                analyze_result.confidence,
                                config.threshold,
                            )
                    }
                    _ => false,
                }
            } else {
                eprintln!("Error: {}", response.status());
                if let Ok(text) = response.text() {
                    eprintln!("{:#?}", text);
                }
                false
            }
        }
        Err(_) => false,
    }
}

pub fn confidence_is_above_threshold(confidence: f64, threshold: f64) -> bool {
    confidence > threshold
}
