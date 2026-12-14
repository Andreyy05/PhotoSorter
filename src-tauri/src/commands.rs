use crate::classifier::FileCategory;
use crate::config::{load_or_create_config, save_config, RuleConfig};
use crate::renamer::{
    build_rename_plan, execute_rename_plan, export_plan_to_csv, format_camera_token,
    render_template, ApplyResult, PreviewPlan, SortMode,
};
use crate::scanner::scan_directory;
use crate::undo::apply_undo;
use chrono::NaiveDateTime;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

pub struct ScanCancelState {
    pub cancel_flag: Arc<AtomicBool>,
}

impl Default for ScanCancelState {
    fn default() -> Self {
        Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[tauri::command]
pub fn get_default_config() -> RuleConfig {
    RuleConfig::default()
}

#[tauri::command]
pub fn load_config_file(path: String) -> Result<RuleConfig, String> {
    load_or_create_config(&PathBuf::from(path))
}

#[tauri::command]
pub fn save_config_file(path: String, config: RuleConfig) -> Result<(), String> {
    save_config(&PathBuf::from(path), &config)
}

#[tauri::command]
pub fn preview_template_sample(template: String) -> String {
    let sample_dt = NaiveDateTime::parse_from_str("2024-05-01 14:32:07", "%Y-%m-%d %H:%M:%S").ok();
    let camera = format_camera_token(Some("Canon"), Some("Canon EOS 550D"));
    let stem = render_template(
        &template,
        sample_dt,
        FileCategory::CameraPhoto,
        &camera,
        1,
        "IMG_4521",
    );
    format!("{stem}.JPG")
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, ScanCancelState>) {
    state.cancel_flag.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn scan_and_preview(
    app: AppHandle,
    state: State<'_, ScanCancelState>,
    source_dir: String,
    output_dir: Option<String>,
    mode: SortMode,
    sort_into_category_folders: bool,
    config: RuleConfig,
) -> Result<PreviewPlan, String> {
    state.cancel_flag.store(false, Ordering::Relaxed);
    let cancel_flag = Arc::clone(&state.cancel_flag);
    let src_path = PathBuf::from(source_dir);
    let out_path = output_dir.filter(|s| !s.trim().is_empty()).map(PathBuf::from);

    tauri::async_runtime::spawn_blocking(move || {
        let groups = scan_directory(&src_path, &config, &cancel_flag, |progress| {
            let _ = app.emit("scan-progress", progress);
        })?;
        build_rename_plan(
            &groups,
            &config,
            mode,
            out_path.as_deref(),
            sort_into_category_folders,
        )
    })
    .await
    .map_err(|e| format!("Background scan task failed: {e}"))?
}

#[tauri::command]
pub async fn apply_plan(
    plan: PreviewPlan,
    mode: SortMode,
    undo_log_dir: Option<String>,
) -> Result<ApplyResult, String> {
    let undo_dir = undo_log_dir
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    tauri::async_runtime::spawn_blocking(move || {
        execute_rename_plan(&plan, mode, undo_dir.as_deref())
    })
    .await
    .map_err(|e| format!("Apply task failed: {e}"))?
}

#[tauri::command]
pub async fn undo_last_operation(log_path: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || apply_undo(&PathBuf::from(log_path)))
        .await
        .map_err(|e| format!("Undo task failed: {e}"))?
}

#[tauri::command]
pub async fn export_csv(plan: PreviewPlan, csv_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        export_plan_to_csv(&plan, &PathBuf::from(csv_path))
    })
    .await
    .map_err(|e| format!("CSV export task failed: {e}"))?
}