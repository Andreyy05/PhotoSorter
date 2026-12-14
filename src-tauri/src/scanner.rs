use crate::config::RuleConfig;
use crate::metadata::{extract_metadata, FileMetadata};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedGroup {
    pub primary_path: PathBuf,
    pub all_paths: Vec<PathBuf>,
    pub metadata: FileMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub processed: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub blake3_hash: String,
    pub paths: Vec<PathBuf>,
    pub size_bytes: u64,
}

pub fn scan_directory<F>(
    root: &Path,
    config: &RuleConfig,
    cancel_flag: &Arc<AtomicBool>,
    on_progress: F,
) -> Result<Vec<ScannedGroup>, String>
where
    F: Fn(ScanProgress) + Send + Sync,
{
    if !root.exists() || !root.is_dir() {
        return Err(format!("Source folder does not exist: {}", root.display()));
    }

    let raw_exts: HashSet<String> = config
        .raw_extensions
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let video_exts: HashSet<String> = config
        .video_extensions
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let image_exts: HashSet<String> = config
        .image_extensions
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    // Group files by (parent_dir, lowercase_stem)
    let mut grouped: BTreeMap<(PathBuf, String), Vec<PathBuf>> = BTreeMap::new();

    for entry in WalkDir::new(root).follow_links(false).into_iter().flatten() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Scan cancelled by user.".to_string());
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext_lower = ext.to_ascii_lowercase();
        let is_supported = image_exts.contains(&ext_lower)
            || raw_exts.contains(&ext_lower)
            || video_exts.contains(&ext_lower)
            || ext_lower == "xmp";

        if !is_supported {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let parent = path.parent().unwrap_or(root).to_path_buf();
        grouped
            .entry((parent, stem.to_ascii_lowercase()))
            .or_default()
            .push(path.to_path_buf());
    }

    // Keep only groups that contain at least one primary media file (ignore orphan .xmp)
    let groups: Vec<Vec<PathBuf>> = grouped
        .into_values()
        .filter(|paths| {
            paths.iter().any(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| !e.eq_ignore_ascii_case("xmp"))
                    .unwrap_or(false)
            })
        })
        .map(|mut paths| {
            paths.sort();
            paths
        })
        .collect();

    let total = groups.len();
    let processed = Arc::new(AtomicUsize::new(0));
    on_progress(ScanProgress { processed: 0, total });

    let results: Result<Vec<ScannedGroup>, String> = groups
        .into_par_iter()
        .map(|all_paths| {
            if cancel_flag.load(Ordering::Relaxed) {
                return Err("Scan cancelled by user.".to_string());
            }

            let primary_path = select_primary_path(&all_paths, &image_exts);
            let ext_lower = primary_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            let is_raw_or_video =
                raw_exts.contains(&ext_lower) || video_exts.contains(&ext_lower);

            let metadata = extract_metadata(&primary_path, is_raw_or_video);

            let count = processed.fetch_add(1, Ordering::Relaxed) + 1;
            if count.is_multiple_of(25) || count == total {
                on_progress(ScanProgress {
                    processed: count,
                    total,
                });
            }

            Ok(ScannedGroup {
                primary_path,
                all_paths,
                metadata,
            })
        })
        .collect();

    let mut items = results?;
    items.sort_by(|a, b| a.primary_path.cmp(&b.primary_path));
    Ok(items)
}

fn select_primary_path(paths: &[PathBuf], image_exts: &HashSet<String>) -> PathBuf {
    if let Some(img) = paths.iter().find(|p| {
        p.extension()
            .and_then(|e| e.to_str())
            .map(|e| image_exts.contains(&e.to_ascii_lowercase()))
            .unwrap_or(false)
    }) {
        return img.clone();
    }

    paths
        .iter()
        .find(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| !e.eq_ignore_ascii_case("xmp"))
                .unwrap_or(false)
        })
        .cloned()
        .unwrap_or_else(|| paths[0].clone())
}

pub fn find_duplicates(groups: &[ScannedGroup]) -> Vec<DuplicateGroup> {
    let mut by_hash: BTreeMap<String, Vec<(PathBuf, u64)>> = BTreeMap::new();
    for g in groups {
        if g.metadata.blake3_hash.is_empty() {
            continue;
        }
        by_hash
            .entry(g.metadata.blake3_hash.clone())
            .or_default()
            .push((g.primary_path.clone(), g.metadata.size_bytes));
    }

    by_hash
        .into_iter()
        .filter(|(_, items)| items.len() > 1)
        .map(|(blake3_hash, items)| {
            let size_bytes = items[0].1;
            let paths = items.into_iter().map(|(p, _)| p).collect();
            DuplicateGroup {
                blake3_hash,
                paths,
                size_bytes,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn pairs_raw_jpg_and_xmp_sidecar_and_ignores_orphan_xmp() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("IMG_0001.CR2"), b"raw-bytes").expect("cr2");
        fs::write(dir.path().join("IMG_0001.JPG"), b"jpg-bytes").expect("jpg");
        fs::write(dir.path().join("IMG_0001.xmp"), b"xmp-bytes").expect("xmp");
        fs::write(dir.path().join("ORPHAN.xmp"), b"orphan").expect("orphan");

        let cfg = RuleConfig::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let groups = scan_directory(dir.path(), &cfg, &cancel, |_| {}).expect("scan");

        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].all_paths.len(), 3);
        assert!(groups[0]
            .primary_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .eq_ignore_ascii_case("IMG_0001.JPG"));
    }

    #[test]
    fn detects_duplicate_files_by_blake3() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("a.jpg"), b"identical-content").expect("a");
        fs::write(dir.path().join("b.jpg"), b"identical-content").expect("b");
        fs::write(dir.path().join("c.jpg"), b"unique-content").expect("c");

        let cfg = RuleConfig::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let groups = scan_directory(dir.path(), &cfg, &cancel, |_| {}).expect("scan");
        let dups = find_duplicates(&groups);

        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].paths.len(), 2);
    }
}