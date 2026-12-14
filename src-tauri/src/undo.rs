use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UndoEntry {
    pub original_path: PathBuf,
    pub new_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UndoLog {
    pub created_at: String,
    pub mode: String,
    pub entries: Vec<UndoEntry>,
}

pub fn write_undo_log(target_dir: &Path, entries: Vec<UndoEntry>, mode: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed to create directory for undo log: {e}"))?;

    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
    let log_path = target_dir.join(format!(".photosorter_undo_{stamp}.json"));
    let log = UndoLog {
        created_at: Local::now().to_rfc3339(),
        mode: mode.to_string(),
        entries,
    };

    let json = serde_json::to_string_pretty(&log)
        .map_err(|e| format!("Failed to serialize undo log: {e}"))?;
    fs::write(&log_path, json)
        .map_err(|e| format!("Failed to write undo log {}: {e}", log_path.display()))?;

    Ok(log_path)
}

pub fn apply_undo(log_path: &Path) -> Result<usize, String> {
    let raw = fs::read_to_string(log_path)
        .map_err(|e| format!("Failed to read undo log {}: {e}", log_path.display()))?;
    let log: UndoLog = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid undo log {}: {e}", log_path.display()))?;

    let mut restored = 0usize;
    for entry in log.entries.iter().rev() {
        if !entry.new_path.exists() {
            return Err(format!(
                "Cannot undo: file '{}' no longer exists.",
                entry.new_path.display()
            ));
        }
        if entry.original_path.exists() && entry.original_path != entry.new_path {
            return Err(format!(
                "Cannot undo: target '{}' already exists.",
                entry.original_path.display()
            ));
        }
        if let Some(parent) = entry.original_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to restore parent dir: {e}"))?;
        }
        if entry.original_path != entry.new_path {
            fs::rename(&entry.new_path, &entry.original_path).map_err(|e| {
                format!(
                    "Failed to rename '{}' back to '{}': {e}",
                    entry.new_path.display(),
                    entry.original_path.display()
                )
            })?;
        }
        restored += 1;
    }

    Ok(restored)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn undo_restores_original_filenames_exactly() {
        let dir = tempdir().expect("tempdir");
        let orig_a = dir.path().join("IMG_001.jpg");
        let orig_b = dir.path().join("IMG_002.jpg");
        fs::write(&orig_a, b"aaa").expect("write a");
        fs::write(&orig_b, b"bbb").expect("write b");

        let new_a = dir.path().join("2024-05-01_IMG_001.jpg");
        let new_b = dir.path().join("2024-05-01_IMG_002.jpg");

        let log_path = write_undo_log(
            dir.path(),
            vec![
                UndoEntry {
                    original_path: orig_a.clone(),
                    new_path: new_a.clone(),
                },
                UndoEntry {
                    original_path: orig_b.clone(),
                    new_path: new_b.clone(),
                },
            ],
            "in_place",
        )
        .expect("write undo log");

        fs::rename(&orig_a, &new_a).expect("rename a");
        fs::rename(&orig_b, &new_b).expect("rename b");

        assert!(!orig_a.exists() && new_a.exists());
        let count = apply_undo(&log_path).expect("apply undo");
        assert_eq!(count, 2);
        assert!(orig_a.exists() && !new_a.exists());
        assert!(orig_b.exists() && !new_b.exists());
        assert_eq!(fs::read(&orig_a).unwrap(), b"aaa");
        assert_eq!(fs::read(&orig_b).unwrap(), b"bbb");
    }
}