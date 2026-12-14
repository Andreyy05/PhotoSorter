use crate::classifier::{CompiledClassifier, FileCategory};
use crate::config::RuleConfig;
use crate::date_resolver::{compile_date_rules, resolve_date, DateSource};
use crate::scanner::{find_duplicates, DuplicateGroup, ScannedGroup};
use crate::undo::{write_undo_log, UndoEntry};
use chrono::NaiveDateTime;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortMode {
    CopyToOutput,
    InPlace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedFileChange {
    pub group_id: usize,
    pub old_path: PathBuf,
    pub new_path: PathBuf,
    pub old_name: String,
    pub new_name: String,
    pub date_source: DateSource,
    pub date_source_label: String,
    pub low_confidence: bool,
    pub category: FileCategory,
    pub collision: bool,
    pub collision_suffix: Option<String>,
    pub blake3_hash: String,
    pub is_companion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewPlan {
    pub items: Vec<PlannedFileChange>,
    pub duplicates: Vec<DuplicateGroup>,
    pub total_groups: usize,
    pub collision_count: usize,
    pub low_confidence_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyResult {
    pub processed_files: usize,
    pub undo_log_path: Option<PathBuf>,
    pub mode: SortMode,
}

pub fn sanitize_filename_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let illegal = matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            || ch.is_control();
        if illegal {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim().trim_end_matches(['.', ' ']).to_string();
    let final_name = if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed
    };

    let upper = final_name.to_ascii_uppercase();
    let is_reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_reserved {
        format!("_{final_name}")
    } else {
        final_name
    }
}

pub fn format_camera_token(make: Option<&str>, model: Option<&str>) -> String {
    match (make, model) {
        (Some(mk), Some(md)) => {
            let mk_trim = mk.trim();
            let md_trim = md.trim();
            if md_trim
                .to_ascii_lowercase()
                .starts_with(&mk_trim.to_ascii_lowercase())
            {
                sanitize_filename_component(md_trim).replace(' ', "_")
            } else {
                sanitize_filename_component(&format!("{mk_trim}_{md_trim}")).replace(' ', "_")
            }
        }
        (Some(mk), None) => sanitize_filename_component(mk).replace(' ', "_"),
        (None, Some(md)) => sanitize_filename_component(md).replace(' ', "_"),
        (None, None) => "unknown-camera".to_string(),
    }
}

pub fn render_template(
    template: &str,
    dt: Option<NaiveDateTime>,
    category: FileCategory,
    camera: &str,
    index: usize,
    orig_stem: &str,
) -> String {
    let token_re = Regex::new(r"\{([^}]+)\}").expect("valid token regex");
    let rendered = token_re.replace_all(template, |caps: &regex::Captures| {
        let expr = &caps[1];
        if let Some(fmt) = expr.strip_prefix("date:") {
            match dt {
                Some(d) => d.format(fmt).to_string(),
                None => "unknown-date".to_string(),
            }
        } else if let Some(fmt) = expr.strip_prefix("time:") {
            match dt {
                Some(d) => d.format(fmt).to_string(),
                None => "00-00-00".to_string(),
            }
        } else if expr == "category" {
            category.as_token().to_string()
        } else if expr == "camera" {
            camera.to_string()
        } else if expr == "orig" {
            orig_stem.to_string()
        } else if let Some(width_str) = expr.strip_prefix("index:") {
            let width = width_str.parse::<usize>().unwrap_or(4);
            format!("{index:0width$}")
        } else if expr == "index" {
            index.to_string()
        } else {
            caps[0].to_string()
        }
    });

    sanitize_filename_component(&rendered)
}

pub fn build_rename_plan(
    groups: &[ScannedGroup],
    config: &RuleConfig,
    mode: SortMode,
    output_dir: Option<&Path>,
    sort_into_category_folders: bool,
) -> Result<PreviewPlan, String> {
    let date_rules = compile_date_rules(config)?;
    let classifier = CompiledClassifier::from_config(config)?;

    let mut used_targets: HashSet<String> = HashSet::new();
    let mut planned_items: Vec<PlannedFileChange> = Vec::new();
    let mut collision_count = 0usize;
    let mut low_confidence_count = 0usize;

    for (idx, group) in groups.iter().enumerate() {
        let resolved = resolve_date(&group.primary_path, &group.metadata, &date_rules);
        let category = classifier.classify(&group.primary_path, &group.metadata);
        let camera = format_camera_token(
            group.metadata.camera_make.as_deref(),
            group.metadata.camera_model.as_deref(),
        );
        let orig_stem = group
            .primary_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("file");

        let base_stem = render_template(
            &config.naming_template,
            resolved.datetime,
            category,
            &camera,
            idx + 1,
            orig_stem,
        );

        let target_dir = match mode {
            SortMode::CopyToOutput => {
                let root_out = output_dir
                    .ok_or_else(|| "Output folder is required for Copy to Output mode.".to_string())?;
                if sort_into_category_folders {
                    root_out.join(category.as_token())
                } else {
                    root_out.to_path_buf()
                }
            }
            SortMode::InPlace => group
                .primary_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf(),
        };

        // Resolve deterministic collision suffix across all paths in the group (e.g. CR2 + JPG + XMP)
        let mut suffix_idx: usize = 0;
        let (final_stem, collision_suffix) = loop {
            let candidate_stem = if suffix_idx == 0 {
                base_stem.clone()
            } else {
                format!("{base_stem}_{suffix_idx:03}")
            };

            let any_conflict = group.all_paths.iter().any(|src_path| {
                let ext = src_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or_default();
                let candidate_name = if ext.is_empty() {
                    candidate_stem.clone()
                } else {
                    format!("{candidate_stem}.{ext}")
                };
                let candidate_path = target_dir.join(candidate_name);

                let already_claimed = used_targets.contains(&candidate_path.to_string_lossy().to_ascii_lowercase());
                let exists_on_disk = match mode {
                    SortMode::CopyToOutput => candidate_path.exists(),
                    SortMode::InPlace => {
                        candidate_path.exists() && !group.all_paths.contains(&candidate_path)
                    }
                };
                already_claimed || exists_on_disk
            });

            if !any_conflict {
                let suffix = if suffix_idx == 0 {
                    None
                } else {
                    Some(format!("_{suffix_idx:03}"))
                };
                break (candidate_stem, suffix);
            }
            suffix_idx += 1;
        };

        let has_collision = collision_suffix.is_some();
        if has_collision {
            collision_count += 1;
        }
        if resolved.low_confidence {
            low_confidence_count += 1;
        }

        for src_path in &group.all_paths {
            let ext = src_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default();
            let new_name = if ext.is_empty() {
                final_stem.clone()
            } else {
                format!("{final_stem}.{ext}")
            };
            let new_path = target_dir.join(&new_name);
            used_targets.insert(new_path.to_string_lossy().to_ascii_lowercase());

            let old_name = src_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();

            planned_items.push(PlannedFileChange {
                group_id: idx,
                old_path: src_path.clone(),
                new_path,
                old_name,
                new_name,
                date_source: resolved.source,
                date_source_label: resolved.source.label().to_string(),
                low_confidence: resolved.low_confidence,
                category,
                collision: has_collision,
                collision_suffix: collision_suffix.clone(),
                blake3_hash: group.metadata.blake3_hash.clone(),
                is_companion: src_path != &group.primary_path,
            });
        }
    }

    let duplicates = find_duplicates(groups);

    Ok(PreviewPlan {
        items: planned_items,
        duplicates,
        total_groups: groups.len(),
        collision_count,
        low_confidence_count,
    })
}

pub fn execute_rename_plan(
    plan: &PreviewPlan,
    mode: SortMode,
    undo_log_dir: Option<&Path>,
) -> Result<ApplyResult, String> {
    if plan.items.is_empty() {
        return Ok(ApplyResult {
            processed_files: 0,
            undo_log_path: None,
            mode,
        });
    }

    match mode {
        SortMode::CopyToOutput => {
            let mut count = 0usize;
            for item in &plan.items {
                if let Some(parent) = item.new_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed to create output directory: {e}"))?;
                }
                fs::copy(&item.old_path, &item.new_path).map_err(|e| {
                    format!(
                        "Failed to copy '{}' to '{}': {e}",
                        item.old_path.display(),
                        item.new_path.display()
                    )
                })?;
                count += 1;
            }
            Ok(ApplyResult {
                processed_files: count,
                undo_log_path: None,
                mode,
            })
        }
        SortMode::InPlace => {
            let log_dir = undo_log_dir
                .or_else(|| plan.items[0].old_path.parent())
                .ok_or_else(|| "Cannot determine directory for undo log.".to_string())?;

            let entries: Vec<UndoEntry> = plan
                .items
                .iter()
                .filter(|item| item.old_path != item.new_path)
                .map(|item| UndoEntry {
                    original_path: item.old_path.clone(),
                    new_path: item.new_path.clone(),
                })
                .collect();

            // Write undo log BEFORE modifying any file on disk
            let undo_log_path = write_undo_log(log_dir, entries, "in_place")?;

            let mut count = 0usize;
            for item in &plan.items {
                if item.old_path == item.new_path {
                    continue;
                }
                if let Some(parent) = item.new_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed to create target directory: {e}"))?;
                }
                fs::rename(&item.old_path, &item.new_path).map_err(|e| {
                    format!(
                        "Failed to rename '{}' to '{}': {e}",
                        item.old_path.display(),
                        item.new_path.display()
                    )
                })?;
                count += 1;
            }

            Ok(ApplyResult {
                processed_files: count,
                undo_log_path: Some(undo_log_path),
                mode,
            })
        }
    }
}

pub fn export_plan_to_csv(plan: &PreviewPlan, csv_path: &Path) -> Result<(), String> {
    let mut writer = csv::Writer::from_path(csv_path)
        .map_err(|e| format!("Failed to create CSV file {}: {e}", csv_path.display()))?;

    writer
        .write_record([
            "old_path",
            "new_path",
            "old_name",
            "new_name",
            "date_source",
            "low_confidence",
            "category",
            "collision",
            "blake3_hash",
        ])
        .map_err(|e| format!("Failed to write CSV header: {e}"))?;

    for item in &plan.items {
        writer
            .write_record([
                item.old_path.to_string_lossy().as_ref(),
                item.new_path.to_string_lossy().as_ref(),
                &item.old_name,
                &item.new_name,
                &item.date_source_label,
                if item.low_confidence { "true" } else { "false" },
                item.category.as_token(),
                if item.collision { "true" } else { "false" },
                &item.blake3_hash,
            ])
            .map_err(|e| format!("Failed to write CSV row: {e}"))?;
    }

    writer
        .flush()
        .map_err(|e| format!("Failed to flush CSV file: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::scan_directory;
    use crate::undo::apply_undo;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use tempfile::tempdir;

    #[test]
    fn sanitizes_illegal_windows_chars_and_reserved_names() {
        assert_eq!(sanitize_filename_component("a<b>c:d/e\\f|g?h*i"), "a_b_c_d_e_f_g_h_i");
        assert_eq!(sanitize_filename_component("CON"), "_CON");
        assert_eq!(sanitize_filename_component("  photo. "), "photo");
    }

    #[test]
    fn handles_collisions_deterministically_and_renames_raw_jpg_xmp_together() {
        let src = tempdir().expect("src");
        let out = tempdir().expect("out");

        // Two groups that resolve to the exact same date & template when template omits {orig}
        fs::write(src.path().join("IMG_20240501_143207.CR2"), b"raw1").unwrap();
        fs::write(src.path().join("IMG_20240501_143207.JPG"), b"jpg1").unwrap();
        fs::write(src.path().join("IMG_20240501_143207.xmp"), b"xmp1").unwrap();
        fs::write(src.path().join("PXL_20240501_143207.jpg"), b"jpg2").unwrap();

        let cfg = RuleConfig {
            naming_template: "{date:%Y-%m-%d}_{time:%H-%M-%S}".to_string(),
            ..Default::default()
        };

        let cancel = Arc::new(AtomicBool::new(false));
        let groups = scan_directory(src.path(), &cfg, &cancel, |_| {}).unwrap();
        let plan = build_rename_plan(&groups, &cfg, SortMode::CopyToOutput, Some(out.path()), false)
            .expect("plan");

        assert_eq!(plan.total_groups, 2);
        assert_eq!(plan.collision_count, 1);

        let group0_names: Vec<&str> = plan
            .items
            .iter()
            .filter(|i| i.group_id == 0)
            .map(|i| i.new_name.as_str())
            .collect();
        assert_eq!(
            group0_names,
            vec![
                "2024-05-01_14-32-07.CR2",
                "2024-05-01_14-32-07.JPG",
                "2024-05-01_14-32-07.xmp",
            ]
        );

        let group1_names: Vec<&str> = plan
            .items
            .iter()
            .filter(|i| i.group_id == 1)
            .map(|i| i.new_name.as_str())
            .collect();
        assert_eq!(group1_names, vec!["2024-05-01_14-32-07_001.jpg"]);

        let res = execute_rename_plan(&plan, SortMode::CopyToOutput, None).unwrap();
        assert_eq!(res.processed_files, 4);
        // Originals remain untouched
        assert!(src.path().join("IMG_20240501_143207.CR2").exists());
        assert!(out.path().join("2024-05-01_14-32-07_001.jpg").exists());
    }

    #[test]
    fn in_place_writes_undo_log_and_undo_restores_exact_state() {
        let dir = tempdir().expect("dir");
        fs::write(dir.path().join("Screenshot_20240501-143207.png"), b"png").unwrap();

        let cfg = RuleConfig::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let groups = scan_directory(dir.path(), &cfg, &cancel, |_| {}).unwrap();
        let plan = build_rename_plan(&groups, &cfg, SortMode::InPlace, None, false).unwrap();

        let res = execute_rename_plan(&plan, SortMode::InPlace, Some(dir.path())).unwrap();
        let log_path = res.undo_log_path.expect("undo log path");
        assert!(log_path.exists());
        assert!(!dir.path().join("Screenshot_20240501-143207.png").exists());

        let restored = apply_undo(&log_path).unwrap();
        assert_eq!(restored, 1);
        assert!(dir.path().join("Screenshot_20240501-143207.png").exists());
    }
}