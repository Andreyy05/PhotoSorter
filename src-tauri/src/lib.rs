pub mod classifier;
#[cfg(not(test))]
pub mod commands;
pub mod config;
pub mod date_resolver;
pub mod metadata;
pub mod renamer;
pub mod scanner;
pub mod undo;

#[cfg(not(test))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::ScanCancelState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_default_config,
            commands::load_config_file,
            commands::save_config_file,
            commands::preview_template_sample,
            commands::cancel_scan,
            commands::scan_and_preview,
            commands::apply_plan,
            commands::undo_last_operation,
            commands::export_csv,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod e2e_tests {
    use crate::classifier::FileCategory;
    use crate::config::RuleConfig;
    use crate::date_resolver::DateSource;
    use crate::renamer::{build_rename_plan, execute_rename_plan, export_plan_to_csv, SortMode};
    use crate::scanner::scan_directory;
    use crate::undo::apply_undo;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use tempfile::tempdir;

    #[test]
    fn e2e_fixture_dry_run_copy_csv_and_inplace_undo() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("tests")
            .join("fixtures");
        assert!(fixtures.exists(), "fixtures folder must exist");

        let cfg = RuleConfig::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let groups = scan_directory(&fixtures, &cfg, &cancel, |_| {}).expect("scan fixtures");

        // 6 groups: IMG_4521 (CR2+JPG+xmp), PXL_..., PXL_..._dup, Screenshot_..., Snapchat-..., random_messy_file
        assert_eq!(groups.len(), 6);

        let out = tempdir().expect("out");
        let plan = build_rename_plan(&groups, &cfg, SortMode::CopyToOutput, Some(out.path()), true)
            .expect("dry run plan");

        assert_eq!(plan.items.len(), 8);
        assert_eq!(plan.duplicates.len(), 1);
        assert_eq!(plan.low_confidence_count, 1);

        let img_4521_items: Vec<_> = plan
            .items
            .iter()
            .filter(|i| i.old_name.starts_with("IMG_4521."))
            .collect();
        assert_eq!(img_4521_items.len(), 3);
        for item in &img_4521_items {
            assert_eq!(item.date_source, DateSource::Exif);
            assert_eq!(item.category, FileCategory::CameraPhoto);
            assert!(!item.low_confidence);
            assert!(item.new_name.starts_with("2024-06-15_10-20-30_camera_IMG_4521."));
        }

        let random_item = plan
            .items
            .iter()
            .find(|i| i.old_name == "random_messy_file.jpg")
            .expect("random item");
        assert!(random_item.low_confidence);
        assert_eq!(random_item.category, FileCategory::Other);

        // Export CSV & Copy to output (originals untouched)
        let csv_path = out.path().join("plan.csv");
        export_plan_to_csv(&plan, &csv_path).expect("csv");
        assert!(csv_path.exists());

        let copy_res = execute_rename_plan(&plan, SortMode::CopyToOutput, None).expect("copy");
        assert_eq!(copy_res.processed_files, 8);
        assert!(fixtures.join("IMG_4521.CR2").exists());

        // Copy fixtures into temp dir to test InPlace + Undo
        let work = tempdir().expect("work");
        for entry in fs::read_dir(&fixtures).unwrap().flatten() {
            fs::copy(entry.path(), work.path().join(entry.file_name())).unwrap();
        }
        let work_groups = scan_directory(work.path(), &cfg, &cancel, |_| {}).unwrap();
        let in_place_plan =
            build_rename_plan(&work_groups, &cfg, SortMode::InPlace, None, false).unwrap();
        let in_place_res =
            execute_rename_plan(&in_place_plan, SortMode::InPlace, Some(work.path())).unwrap();
        let log_path = in_place_res.undo_log_path.expect("undo log");
        assert!(!work.path().join("IMG_4521.CR2").exists());

        let restored = apply_undo(&log_path).expect("undo");
        assert_eq!(restored, 8);
        assert!(work.path().join("IMG_4521.CR2").exists());
        assert!(work.path().join("IMG_4521.JPG").exists());
        assert!(work.path().join("IMG_4521.xmp").exists());
        assert!(work.path().join("random_messy_file.jpg").exists());
    }
}