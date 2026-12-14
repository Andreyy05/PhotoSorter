use crate::config::RuleConfig;
use crate::metadata::FileMetadata;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FileCategory {
    Screenshot,
    Snapchat,
    CameraPhoto,
    Video,
    Raw,
    Other,
}

impl FileCategory {
    pub fn as_token(&self) -> &'static str {
        match self {
            Self::Screenshot => "screenshot",
            Self::Snapchat => "snapchat",
            Self::CameraPhoto => "camera",
            Self::Video => "video",
            Self::Raw => "raw",
            Self::Other => "other",
        }
    }
}

pub struct CompiledClassifier {
    screenshot_regexes: Vec<Regex>,
    snapchat_regexes: Vec<Regex>,
    screenshot_resolutions: HashSet<(u32, u32)>,
    snapchat_resolutions: HashSet<(u32, u32)>,
    raw_exts: HashSet<String>,
    video_exts: HashSet<String>,
}

impl CompiledClassifier {
    pub fn from_config(config: &RuleConfig) -> Result<Self, String> {
        let screenshot_regexes = config
            .screenshot_patterns
            .iter()
            .map(|p| Regex::new(p).map_err(|e| format!("Invalid screenshot regex '{p}': {e}")))
            .collect::<Result<Vec<_>, _>>()?;

        let snapchat_regexes = config
            .snapchat_patterns
            .iter()
            .map(|p| Regex::new(p).map_err(|e| format!("Invalid snapchat regex '{p}': {e}")))
            .collect::<Result<Vec<_>, _>>()?;

        let mut screenshot_resolutions = HashSet::new();
        for r in &config.screenshot_resolutions {
            screenshot_resolutions.insert((r.width, r.height));
        }

        let mut snapchat_resolutions = HashSet::new();
        for r in &config.snapchat_resolutions {
            snapchat_resolutions.insert((r.width, r.height));
        }

        let raw_exts = config
            .raw_extensions
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();
        let video_exts = config
            .video_extensions
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();

        Ok(Self {
            screenshot_regexes,
            snapchat_regexes,
            screenshot_resolutions,
            snapchat_resolutions,
            raw_exts,
            video_exts,
        })
    }

    pub fn classify(&self, path: &Path, meta: &FileMetadata) -> FileCategory {
        let ext_lower = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        if self.raw_exts.contains(&ext_lower) {
            return FileCategory::Raw;
        }
        if self.video_exts.contains(&ext_lower) {
            return FileCategory::Video;
        }

        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();

        // 1. Screenshot: filename pattern OR resolution matches common screen sizes
        if self.screenshot_regexes.iter().any(|re| re.is_match(filename)) {
            return FileCategory::Screenshot;
        }
        if let (Some(w), Some(h)) = (meta.width, meta.height) {
            if meta.camera_make.is_none()
                && meta.camera_model.is_none()
                && self.screenshot_resolutions.contains(&(w, h))
            {
                return FileCategory::Screenshot;
            }
        }

        // 2. Snapchat / social: filename patterns OR missing EXIF + typical size
        if self.snapchat_regexes.iter().any(|re| re.is_match(filename)) {
            return FileCategory::Snapchat;
        }
        if let (Some(w), Some(h)) = (meta.width, meta.height) {
            if meta.exif_datetime.is_none()
                && meta.camera_make.is_none()
                && meta.camera_model.is_none()
                && self.snapchat_resolutions.contains(&(w, h))
            {
                return FileCategory::Snapchat;
            }
        }

        // 3. Camera photo: has EXIF Make or Model
        if meta.camera_make.is_some() || meta.camera_model.is_some() {
            return FileCategory::CameraPhoto;
        }

        FileCategory::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_categories_correctly() {
        let cfg = RuleConfig::default();
        let clf = CompiledClassifier::from_config(&cfg).expect("classifier");

        // Screenshot by name
        assert_eq!(
            clf.classify(
                Path::new("Screenshot_20240501-143207.png"),
                &FileMetadata::default()
            ),
            FileCategory::Screenshot
        );

        // Screenshot by resolution (no camera EXIF)
        assert_eq!(
            clf.classify(
                Path::new("random.png"),
                &FileMetadata {
                    width: Some(1179),
                    height: Some(2556),
                    ..Default::default()
                }
            ),
            FileCategory::Screenshot
        );

        // Snapchat by name & by typical size without EXIF
        assert_eq!(
            clf.classify(
                Path::new("Snapchat-123456789.jpg"),
                &FileMetadata::default()
            ),
            FileCategory::Snapchat
        );
        assert_eq!(
            clf.classify(
                Path::new("saved_social.jpg"),
                &FileMetadata {
                    width: Some(1080),
                    height: Some(1920),
                    ..Default::default()
                }
            ),
            FileCategory::Snapchat
        );

        // Camera photo (Canon EOS 550D)
        assert_eq!(
            clf.classify(
                Path::new("IMG_4521.JPG"),
                &FileMetadata {
                    camera_make: Some("Canon".to_string()),
                    camera_model: Some("Canon EOS 550D".to_string()),
                    ..Default::default()
                }
            ),
            FileCategory::CameraPhoto
        );

        // RAW & Video & Other
        assert_eq!(
            clf.classify(Path::new("IMG_4521.CR2"), &FileMetadata::default()),
            FileCategory::Raw
        );
        assert_eq!(
            clf.classify(Path::new("MVI_0012.MOV"), &FileMetadata::default()),
            FileCategory::Video
        );
        assert_eq!(
            clf.classify(Path::new("unknown_file.jpg"), &FileMetadata::default()),
            FileCategory::Other
        );
    }
}