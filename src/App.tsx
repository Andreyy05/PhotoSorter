import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { Shield } from "lucide-react";
import { BrandLogo } from "./components/BrandLogo";
import { FolderPanel } from "./components/FolderPanel";
import { RulesPanel } from "./components/RulesPanel";
import { PreviewTable } from "./components/PreviewTable";
import { DuplicatesModal } from "./components/DuplicatesModal";
import { ActionBar } from "./components/ActionBar";
import type {
  ApplyResult,
  PreviewPlan,
  RuleConfig,
  ScanProgress,
  SortMode,
} from "./types/photosorter";

export default function App() {
  const [sourceDir, setSourceDir] = useState("");
  const [outputDir, setOutputDir] = useState("");
  const [mode, setMode] = useState<SortMode>("copy_to_output");
  const [sortIntoCategoryFolders, setSortIntoCategoryFolders] = useState(true);

  const [config, setConfig] = useState<RuleConfig | null>(null);
  const [liveSample, setLiveSample] = useState("2024-05-01_14-32-07_camera_IMG_4521.JPG");

  const [scanning, setScanning] = useState(false);
  const [applying, setApplying] = useState(false);
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [plan, setPlan] = useState<PreviewPlan | null>(null);
  const [lastUndoLogPath, setLastUndoLogPath] = useState<string | null>(null);
  const [showDuplicates, setShowDuplicates] = useState(false);

  const [statusBanner, setStatusBanner] = useState<string | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  useEffect(() => {
    invoke<RuleConfig>("get_default_config")
      .then(setConfig)
      .catch((err) => setErrorBanner(String(err)));

    const unlistenPromise = listen<ScanProgress>("scan-progress", (event) => {
      setProgress(event.payload);
    });

    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    if (!config) return;
    invoke<string>("preview_template_sample", { template: config.naming_template })
      .then(setLiveSample)
      .catch(() => {});
  }, [config]);

  async function pickFolder(setter: (val: string) => void) {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setter(selected);
    }
  }

  async function handleScan() {
    if (!config) return;
    setErrorBanner(null);
    setStatusBanner(null);
    setScanning(true);
    setProgress({ processed: 0, total: 0 });
    try {
      const result = await invoke<PreviewPlan>("scan_and_preview", {
        sourceDir,
        outputDir: mode === "copy_to_output" ? outputDir : null,
        mode,
        sortIntoCategoryFolders,
        config,
      });
      setPlan(result);
      setStatusBanner(
        `Dry-run ready: ${result.total_groups} groups (${result.items.length} files). Review before clicking Apply.`
      );
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setScanning(false);
    }
  }

  async function handleCancel() {
    try {
      await invoke("cancel_scan");
    } catch (err) {
      setErrorBanner(String(err));
    }
  }

  async function handleApply() {
    if (!plan) return;
    setErrorBanner(null);
    setStatusBanner(null);
    setApplying(true);
    try {
      const res = await invoke<ApplyResult>("apply_plan", {
        plan,
        mode,
        undoLogDir: mode === "in_place" ? sourceDir : null,
      });
      if (res.undo_log_path) {
        setLastUndoLogPath(res.undo_log_path);
      }
      setStatusBanner(
        res.mode === "copy_to_output"
          ? `Copied ${res.processed_files} files to output folder. Originals untouched.`
          : `Renamed ${res.processed_files} files in-place. Undo log saved at ${res.undo_log_path}.`
      );
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setApplying(false);
    }
  }

  async function handleUndo() {
    if (!lastUndoLogPath) return;
    setErrorBanner(null);
    setApplying(true);
    try {
      const count = await invoke<number>("undo_last_operation", {
        logPath: lastUndoLogPath,
      });
      setStatusBanner(`Undo complete: restored ${count} files to original names.`);
      setLastUndoLogPath(null);
      setPlan(null);
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setApplying(false);
    }
  }

  async function handleExportCsv() {
    if (!plan) return;
    const csvPath = await save({
      defaultPath: "photosorter_preview.csv",
      filters: [{ name: "CSV", extensions: ["csv"] }],
    });
    if (!csvPath) return;
    try {
      await invoke("export_csv", { plan, csvPath });
      setStatusBanner(`Exported CSV to ${csvPath}`);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }

  async function handleLoadConfig() {
    const path = await open({
      multiple: false,
      filters: [{ name: "Config", extensions: ["toml", "json"] }],
    });
    if (typeof path !== "string") return;
    try {
      const loaded = await invoke<RuleConfig>("load_config_file", { path });
      setConfig(loaded);
      setStatusBanner(`Loaded rules config from ${path}`);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }

  async function handleSaveConfig() {
    if (!config) return;
    const path = await save({
      defaultPath: "photosorter.toml",
      filters: [{ name: "Config", extensions: ["toml", "json"] }],
    });
    if (!path) return;
    try {
      await invoke("save_config_file", { path, config });
      setStatusBanner(`Saved rules config to ${path}`);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }

  async function handleResetConfig() {
    const def = await invoke<RuleConfig>("get_default_config");
    setConfig(def);
    setStatusBanner("Rules reset to defaults.");
  }

  return (
    <div className="studio-shell">
      <aside className="studio-sidebar">
        <div className="brand-header">
          <BrandLogo size={36} />
          <div className="brand-text">
            <h1>PhotoSorter</h1>
            <span className="badge-offline">
              <Shield size={11} /> Offline • Zero Telemetry
            </span>
          </div>
        </div>

        <div className="sidebar-scroll">
          <FolderPanel
            sourceDir={sourceDir}
            outputDir={outputDir}
            mode={mode}
            sortIntoCategoryFolders={sortIntoCategoryFolders}
            scanning={scanning}
            progress={progress}
            onPickSource={() => pickFolder(setSourceDir)}
            onPickOutput={() => pickFolder(setOutputDir)}
            onSourceChange={setSourceDir}
            onOutputChange={setOutputDir}
            onModeChange={setMode}
            onToggleCategoryFolders={setSortIntoCategoryFolders}
            onScan={handleScan}
            onCancel={handleCancel}
          />

          {config && (
            <RulesPanel
              config={config}
              liveSample={liveSample}
              onTemplateChange={(naming_template) =>
                setConfig({ ...config, naming_template })
              }
              onConfigChange={setConfig}
              onLoadConfig={handleLoadConfig}
              onSaveConfig={handleSaveConfig}
              onResetConfig={handleResetConfig}
            />
          )}
        </div>
      </aside>

      <div className="studio-main">
        {errorBanner && <div className="banner banner-error">{errorBanner}</div>}
        {statusBanner && <div className="banner banner-ok">{statusBanner}</div>}

        <PreviewTable plan={plan} />

        <ActionBar
          plan={plan}
          mode={mode}
          applying={applying}
          lastUndoLogPath={lastUndoLogPath}
          onApply={handleApply}
          onExportCsv={handleExportCsv}
          onShowDuplicates={() => setShowDuplicates(true)}
          onUndo={handleUndo}
        />
      </div>

      {showDuplicates && plan && (
        <DuplicatesModal
          duplicates={plan.duplicates}
          onClose={() => setShowDuplicates(false)}
        />
      )}
    </div>
  );
}