use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DateRegexRule {
    pub name: String,
    pub pattern: String,
    /// Chrono format string matching the captured string (after joining capture groups with space if 2 groups)
    pub chrono_format: String,
    pub has_time: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolutionSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleConfig {
    pub naming_template: String,
    pub date_regexes: Vec<DateRegexRule>,
    pub screenshot_patterns: Vec<String>,
    pub screenshot_resolutions: Vec<ResolutionSize>,
    pub snapchat_patterns: Vec<String>,
    pub snapchat_resolutions: Vec<ResolutionSize>,
    pub raw_extensions: Vec<String>,
    pub video_extensions: Vec<String>,
    pub image_extensions: Vec<String>,
}

impl Default for RuleConfig {
    fn default() -> Self {
        Self {
            naming_template: "{date:%Y-%m-%d}_{time:%H-%M-%S}_{category}_{orig}".to_string(),
            date_regexes: vec![
                DateRegexRule {
                    name: "Screenshot_YYYYMMDD-HHMMSS".to_string(),
                    pattern: r"(?i)Screenshot_(\d{8})[-_](\d{6})".to_string(),
                    chrono_format: "%Y%m%d %H%M%S".to_string(),
                    has_time: true,
                },
                DateRegexRule {
                    name: "IMG_VID_PXL_YYYYMMDD_HHMMSS".to_string(),
                    pattern: r"(?i)(?:IMG|VID|MVIMG|PXL)[_-](\d{8})[_-](\d{6})".to_string(),
                    chrono_format: "%Y%m%d %H%M%S".to_string(),
                    has_time: true,
                },
                DateRegexRule {
                    name: "YYYYMMDD_HHMMSS".to_string(),
                    pattern: r"(?:^|[^0-9])(\d{8})[_-](\d{6})(?:[^0-9]|$)".to_string(),
                    chrono_format: "%Y%m%d %H%M%S".to_string(),
                    has_time: true,
                },
                DateRegexRule {
                    name: "YYYY-MM-DD_HH-MM-SS".to_string(),
                    pattern: r"(\d{4}-\d{2}-\d{2})[_ T-](\d{2}[.:-]\d{2}[.:-]\d{2})".to_string(),
                    chrono_format: "%Y-%m-%d %H.%M.%S".to_string(),
                    has_time: true,
                },
                DateRegexRule {
                    name: "YYYY-MM-DD".to_string(),
                    pattern: r"(\d{4}-\d{2}-\d{2})".to_string(),
                    chrono_format: "%Y-%m-%d".to_string(),
                    has_time: false,
                },
                DateRegexRule {
                    name: "YYYYMMDD".to_string(),
                    pattern: r"(?:^|[^0-9])(\d{8})(?:[^0-9]|$)".to_string(),
                    chrono_format: "%Y%m%d".to_string(),
                    has_time: false,
                },
            ],
            screenshot_patterns: vec![
                r"(?i)^screenshot".to_string(),
                r"(?i)screen.?shot".to_string(),
                r"(?i)^sn[ií]mek".to_string(),
            ],
            screenshot_resolutions: vec![
                ResolutionSize { width: 1080, height: 2400 },
                ResolutionSize { width: 1080, height: 2340 },
                ResolutionSize { width: 1170, height: 2532 },
                ResolutionSize { width: 1179, height: 2556 },
                ResolutionSize { width: 1290, height: 2796 },
                ResolutionSize { width: 1440, height: 3120 },
                ResolutionSize { width: 1920, height: 1080 },
                ResolutionSize { width: 2560, height: 1440 },
                ResolutionSize { width: 3840, height: 2160 },
                ResolutionSize { width: 1366, height: 768 },
                ResolutionSize { width: 1280, height: 720 },
            ],
            snapchat_patterns: vec![
                r"(?i)^snapchat[-_]".to_string(),
                r"(?i)^received_".to_string(),
                r"(?i)^fb_img_".to_string(),
                r"(?i)^img-\d{8}-wa\d+".to_string(),
                r"(?i)^vid-\d{8}-wa\d+".to_string(),
            ],
            snapchat_resolutions: vec![
                ResolutionSize { width: 1080, height: 1920 },
                ResolutionSize { width: 720, height: 1280 },
                ResolutionSize { width: 1080, height: 2160 },
            ],
            raw_extensions: vec![
                "cr2", "cr3", "nef", "arw", "dng", "orf", "rw2", "raf",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            video_extensions: vec![
                "mp4", "mov", "avi", "mkv", "mts", "m4v", "3gp", "webm",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            image_extensions: vec![
                "jpg", "jpeg", "png", "webp", "heic", "heif", "bmp", "tiff", "tif", "gif",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        }
    }
}

pub fn load_or_create_config(path: &Path) -> Result<RuleConfig, String> {
    if path.exists() {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config {}: {e}", path.display()))?;
        parse_config_str(&raw, path)
    } else {
        let cfg = RuleConfig::default();
        save_config(path, &cfg)?;
        Ok(cfg)
    }
}

pub fn parse_config_str(raw: &str, path_hint: &Path) -> Result<RuleConfig, String> {
    let ext = path_hint
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "toml".to_string());

    if ext == "json" {
        serde_json::from_str::<RuleConfig>(raw)
            .map_err(|e| format!("Invalid JSON config: {e}"))
    } else {
        toml::from_str::<RuleConfig>(raw)
            .map_err(|e| format!("Invalid TOML config: {e}"))
    }
}

pub fn save_config(path: &Path, config: &RuleConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "toml".to_string());

    let serialized = if ext == "json" {
        serde_json::to_string_pretty(config)
            .map_err(|e| format!("Failed to serialize JSON config: {e}"))?
    } else {
        toml::to_string_pretty(config)
            .map_err(|e| format!("Failed to serialize TOML config: {e}"))?
    };

    fs::write(path, serialized)
        .map_err(|e| format!("Failed to write config {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_toml_and_json_config() {
        let dir = tempdir().expect("tempdir");
        let toml_path = dir.path().join("rules.toml");
        let json_path = dir.path().join("rules.json");

        let cfg = RuleConfig::default();
        save_config(&toml_path, &cfg).expect("save toml");
        save_config(&json_path, &cfg).expect("save json");

        let loaded_toml = load_or_create_config(&toml_path).expect("load toml");
        let loaded_json = load_or_create_config(&json_path).expect("load json");

        assert_eq!(cfg, loaded_toml);
        assert_eq!(cfg, loaded_json);
    }
}