use crate::config::{DateRegexRule, RuleConfig};
use crate::metadata::FileMetadata;
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DateSource {
    Exif,
    Filename,
    ModifiedTime,
    CreatedTime,
    Unknown,
}

impl DateSource {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Exif => "EXIF",
            Self::Filename => "Filename",
            Self::ModifiedTime => "Modified time",
            Self::CreatedTime => "Created time",
            Self::Unknown => "Unknown",
        }
    }

    pub fn is_low_confidence(&self) -> bool {
        matches!(self, Self::ModifiedTime | Self::CreatedTime | Self::Unknown)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedDate {
    pub datetime: Option<NaiveDateTime>,
    pub source: DateSource,
    pub low_confidence: bool,
    pub matched_rule: Option<String>,
}

pub struct CompiledDateRule {
    pub rule: DateRegexRule,
    pub regex: Regex,
}

pub fn compile_date_rules(config: &RuleConfig) -> Result<Vec<CompiledDateRule>, String> {
    config
        .date_regexes
        .iter()
        .map(|r| {
            let regex = Regex::new(&r.pattern)
                .map_err(|e| format!("Invalid date regex '{}': {e}", r.name))?;
            Ok(CompiledDateRule {
                rule: r.clone(),
                regex,
            })
        })
        .collect()
}

pub fn resolve_date(
    path: &Path,
    meta: &FileMetadata,
    compiled_rules: &[CompiledDateRule],
) -> ResolvedDate {
    // 1. EXIF DateTimeOriginal
    if let Some(raw_exif) = meta.exif_datetime.as_deref() {
        if let Some(dt) = parse_exif_datetime(raw_exif) {
            return ResolvedDate {
                datetime: Some(dt),
                source: DateSource::Exif,
                low_confidence: false,
                matched_rule: None,
            };
        }
    }

    // 2. Date parsed from filename via configurable regexes
    if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
        for compiled in compiled_rules {
            if let Some(dt) = parse_filename_with_rule(filename, compiled) {
                return ResolvedDate {
                    datetime: Some(dt),
                    source: DateSource::Filename,
                    low_confidence: false,
                    matched_rule: Some(compiled.rule.name.clone()),
                };
            }
        }
    }

    // 3. File modified time
    if let Some(secs) = meta.modified_secs {
        if let Some(dt) = unix_secs_to_local_naive(secs) {
            return ResolvedDate {
                datetime: Some(dt),
                source: DateSource::ModifiedTime,
                low_confidence: true,
                matched_rule: None,
            };
        }
    }

    // 4. File created time
    if let Some(secs) = meta.created_secs {
        if let Some(dt) = unix_secs_to_local_naive(secs) {
            return ResolvedDate {
                datetime: Some(dt),
                source: DateSource::CreatedTime,
                low_confidence: true,
                matched_rule: None,
            };
        }
    }

    ResolvedDate {
        datetime: None,
        source: DateSource::Unknown,
        low_confidence: true,
        matched_rule: None,
    }
}

pub fn parse_exif_datetime(raw: &str) -> Option<NaiveDateTime> {
    let trimmed = raw.trim();
    // Strip optional timezone suffix like +02:00 or Z from exiftool
    let core = trimmed
        .split('+')
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches('Z')
        .trim();

    let formats = [
        "%Y:%m:%d %H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y:%m:%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
    ];
    for fmt in formats {
        if let Ok(dt) = NaiveDateTime::parse_from_str(core, fmt) {
            return Some(dt);
        }
    }
    None
}

fn parse_filename_with_rule(filename: &str, compiled: &CompiledDateRule) -> Option<NaiveDateTime> {
    let caps = compiled.regex.captures(filename)?;
    let groups: Vec<&str> = caps
        .iter()
        .skip(1)
        .flatten()
        .map(|m| m.as_str())
        .collect();

    if groups.is_empty() {
        return None;
    }

    let joined = groups.join(" ").replace([':', '-'], ".");
    if compiled.rule.has_time {
        if let Ok(dt) = NaiveDateTime::parse_from_str(&groups.join(" "), &compiled.rule.chrono_format)
        {
            return Some(dt);
        }
        // Fallback for separator variations like HH:MM:SS or HH-MM-SS
        NaiveDateTime::parse_from_str(&joined, &compiled.rule.chrono_format.replace([':', '-'], "."))
            .ok()
    } else {
        let date = NaiveDate::parse_from_str(groups[0], &compiled.rule.chrono_format).ok()?;
        Some(date.and_time(NaiveTime::from_hms_opt(0, 0, 0)?))
    }
}

fn unix_secs_to_local_naive(secs: i64) -> Option<NaiveDateTime> {
    let utc = DateTime::from_timestamp(secs, 0)?;
    Some(utc.with_timezone(&Local).naive_local())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_exif_over_filename_and_timestamps() {
        let cfg = RuleConfig::default();
        let rules = compile_date_rules(&cfg).expect("compile");
        let meta = FileMetadata {
            exif_datetime: Some("2023:08:15 11:22:33".to_string()),
            modified_secs: Some(1_700_000_000),
            created_secs: Some(1_600_000_000),
            ..Default::default()
        };
        let path = Path::new("Screenshot_20240501-143207.png");
        let resolved = resolve_date(path, &meta, &rules);

        assert_eq!(resolved.source, DateSource::Exif);
        assert!(!resolved.low_confidence);
        assert_eq!(
            resolved.datetime.unwrap().format("%Y-%m-%d %H:%M:%S").to_string(),
            "2023-08-15 11:22:33"
        );
    }

    #[test]
    fn parses_screenshot_and_pxl_and_img_filenames() {
        let cfg = RuleConfig::default();
        let rules = compile_date_rules(&cfg).expect("compile");
        let meta = FileMetadata {
            modified_secs: Some(1_700_000_000),
            ..Default::default()
        };

        let cases = [
            ("Screenshot_20240501-143207.png", "2024-05-01 14:32:07"),
            ("IMG_20240501_143207.jpg", "2024-05-01 14:32:07"),
            ("PXL_20240501_143207.jpg", "2024-05-01 14:32:07"),
            ("Snapchat-20240501_143207.jpg", "2024-05-01 14:32:07"),
        ];

        for (name, expected) in cases {
            let res = resolve_date(Path::new(name), &meta, &rules);
            assert_eq!(res.source, DateSource::Filename, "failed for {name}");
            assert!(!res.low_confidence);
            assert_eq!(
                res.datetime.unwrap().format("%Y-%m-%d %H:%M:%S").to_string(),
                expected
            );
        }
    }

    #[test]
    fn falls_back_to_modified_then_created_with_low_confidence() {
        let cfg = RuleConfig::default();
        let rules = compile_date_rules(&cfg).expect("compile");

        let meta_mod = FileMetadata {
            modified_secs: Some(1_700_000_000),
            created_secs: Some(1_600_000_000),
            ..Default::default()
        };
        let res_mod = resolve_date(Path::new("random_photo.jpg"), &meta_mod, &rules);
        assert_eq!(res_mod.source, DateSource::ModifiedTime);
        assert!(res_mod.low_confidence);

        let meta_created = FileMetadata {
            created_secs: Some(1_600_000_000),
            ..Default::default()
        };
        let res_created = resolve_date(Path::new("random_photo.jpg"), &meta_created, &rules);
        assert_eq!(res_created.source, DateSource::CreatedTime);
        assert!(res_created.low_confidence);
    }
}