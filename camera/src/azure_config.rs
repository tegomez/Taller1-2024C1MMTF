use std::collections::HashMap;
use std::error::Error;
use std::fs;

#[derive(Clone, Debug, PartialEq)]
pub struct AzureConfig {
    pub key: String,
    pub analyze_url: String,
    pub features: String,
    pub model_version: String,
    pub language: String,
    pub api_version: String,
    pub endpoint: String,
    pub keywords: Vec<String>,
    pub threshold: f64,
}

impl AzureConfig {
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

        let azure_section = sections.get("azure").ok_or("Missing [azure] section")?;

        let keywords = azure_section
            .get("keywords")
            .ok_or("Missing keywords")?
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        Ok(AzureConfig {
            key: azure_section.get("key").ok_or("Missing key")?.to_string(),
            analyze_url: azure_section
                .get("analyze_url")
                .ok_or("Missing analyze_url")?
                .to_string(),
            features: azure_section
                .get("features")
                .ok_or("Missing features")?
                .to_string(),
            model_version: azure_section
                .get("model-version")
                .ok_or("Missing model-version")?
                .to_string(),
            language: azure_section
                .get("language")
                .ok_or("Missing language")?
                .to_string(),
            api_version: azure_section
                .get("api-version")
                .ok_or("Missing api-version")?
                .to_string(),
            endpoint: azure_section
                .get("endpoint")
                .ok_or("Missing endpoint")?
                .to_string(),
            keywords,
            threshold: azure_section
                .get("threshold")
                .ok_or("Missing threshold")?
                .parse()?,
        })
    }
}
