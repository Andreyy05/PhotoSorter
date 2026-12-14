use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;
use std::process::Command;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileMetadata {
    pub exif_datetime: Option<String>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub modified_secs: Option<i64>,
    pub created_secs: Option<i64>,
    pub blake3_hash: String,
    pub size_bytes: u64,
}

#[derive(Debug, Deserialize)]
struct ExifToolRecord {
    #[serde(rename = "DateTimeOriginal")]
    date_time_original: Option<String>,
    #[serde(rename = "CreateDate")]
    create_date: Option<String>,
    #[serde(rename = "Make")]
    make: Option<String>,
    #[serde(rename = "Model")]
    model: Option<String>,
}

pub fn extract_metadata(path: &Path, is_raw_or_video: bool) -> FileMetadata {
    let mut meta = FileMetadata::default();

    if let Ok(fs_meta) = fs::metadata(path) {
        meta.size_bytes = fs_meta.len();
        meta.modified_secs = fs_meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);
        meta.created_secs = fs_meta
            .created()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);
    }

    if let Ok(dims) = imagesize::size(path) {
        if dims.width > 0 && dims.height > 0 {
            meta.width = Some(dims.width as u32);
            meta.height = Some(dims.height as u32);
        }
    }

    read_exif_with_kamadak(path, &mut meta);

    if meta.exif_datetime.is_none() && is_raw_or_video {
        read_exif_with_exiftool(path, &mut meta);
    }

    meta.blake3_hash = compute_blake3(path).unwrap_or_default();
    meta
}

fn clean_exif_value(val: &str) -> Option<String> {
    let trimmed = val.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn read_exif_with_kamadak(path: &Path, meta: &mut FileMetadata) {
    let Ok(file) = File::open(path) else {
        return;
    };
    let mut buf_reader = BufReader::new(file);
    let Ok(exif_data) = exif::Reader::new().read_from_container(&mut buf_reader) else {
        return;
    };

    if let Some(field) = exif_data.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY) {
        meta.exif_datetime = clean_exif_value(&field.display_value().to_string());
    }
    if let Some(field) = exif_data.get_field(exif::Tag::Make, exif::In::PRIMARY) {
        meta.camera_make = clean_exif_value(&field.display_value().to_string());
    }
    if let Some(field) = exif_data.get_field(exif::Tag::Model, exif::In::PRIMARY) {
        meta.camera_model = clean_exif_value(&field.display_value().to_string());
    }
}

fn read_exif_with_exiftool(path: &Path, meta: &mut FileMetadata) {
    let Ok(output) = Command::new("exiftool")
        .args([
            "-j",
            "-DateTimeOriginal",
            "-CreateDate",
            "-Make",
            "-Model",
        ])
        .arg(path)
        .output()
    else {
        return;
    };

    if !output.status.success() {
        return;
    }

    let Ok(records) = serde_json::from_slice::<Vec<ExifToolRecord>>(&output.stdout) else {
        return;
    };
    let Some(first) = records.into_iter().next() else {
        return;
    };

    if meta.exif_datetime.is_none() {
        meta.exif_datetime = first
            .date_time_original
            .or(first.create_date)
            .and_then(|s| clean_exif_value(&s));
    }
    if meta.camera_make.is_none() {
        meta.camera_make = first.make.and_then(|s| clean_exif_value(&s));
    }
    if meta.camera_model.is_none() {
        meta.camera_model = first.model.and_then(|s| clean_exif_value(&s));
    }
}

pub fn compute_blake3(path: &Path) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 65536];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn blake3_hash_is_deterministic_and_unique() {
        let mut f1 = NamedTempFile::new().expect("f1");
        let mut f2 = NamedTempFile::new().expect("f2");
        let mut f3 = NamedTempFile::new().expect("f3");

        f1.write_all(b"same-image-bytes").expect("w1");
        f2.write_all(b"same-image-bytes").expect("w2");
        f3.write_all(b"different-bytes").expect("w3");

        let h1 = compute_blake3(f1.path()).expect("h1");
        let h2 = compute_blake3(f2.path()).expect("h2");
        let h3 = compute_blake3(f3.path()).expect("h3");

        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }

    #[test]
    fn extract_metadata_handles_non_image_gracefully() {
        let mut f = NamedTempFile::new().expect("tmp");
        f.write_all(b"not an image").expect("write");

        let meta = extract_metadata(f.path(), false);
        assert!(meta.exif_datetime.is_none());
        assert!(meta.width.is_none());
        assert!(!meta.blake3_hash.is_empty());
        assert_eq!(meta.size_bytes, 12);
    }
}