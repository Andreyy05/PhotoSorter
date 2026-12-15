import { FolderOpen, Play, ShieldCheck, Square, AlertTriangle } from "lucide-react";
import type { ScanProgress, SortMode } from "../types/photosorter";

interface FolderPanelProps {
  sourceDir: string;
  outputDir: string;
  mode: SortMode;
  sortIntoCategoryFolders: boolean;
  scanning: boolean;
  progress: ScanProgress | null;
  onPickSource: () => void;
  onPickOutput: () => void;
  onSourceChange: (val: string) => void;
  onOutputChange: (val: string) => void;
  onModeChange: (mode: SortMode) => void;
  onToggleCategoryFolders: (val: boolean) => void;
  onScan: () => void;
  onCancel: () => void;
}

export function FolderPanel({
  sourceDir,
  outputDir,
  mode,
  sortIntoCategoryFolders,
  scanning,
  progress,
  onPickSource,
  onPickOutput,
  onSourceChange,
  onOutputChange,
  onModeChange,
  onToggleCategoryFolders,
  onScan,
  onCancel,
}: FolderPanelProps) {
  const pct =
    progress && progress.total > 0
      ? Math.round((progress.processed / progress.total) * 100)
      : 0;

  return (
    <div className="sidebar-section">
      <div className="section-title">
        <span>1. Folders &amp; Safety Mode</span>
      </div>

      <div className="field">
        <label>Source Folder</label>
        <div className="input-row">
          <input
            type="text"
            value={sourceDir}
            onChange={(e) => onSourceChange(e.target.value)}
            placeholder="C:\Users\...\MessyPhotos"
          />
          <button
            type="button"
            className="btn-icon"
            title="Browse source folder"
            onClick={onPickSource}
          >
            <FolderOpen size={15} />
          </button>
        </div>
      </div>

      <div className="field">
        <label>
          Output Folder{" "}
          {mode === "in_place" && <span className="muted">(unused in In-Place)</span>}
        </label>
        <div className="input-row">
          <input
            type="text"
            value={outputDir}
            disabled={mode === "in_place"}
            onChange={(e) => onOutputChange(e.target.value)}
            placeholder="C:\Users\...\SortedPhotos"
          />
          <button
            type="button"
            className="btn-icon"
            title="Browse output folder"
            disabled={mode === "in_place"}
            onClick={onPickOutput}
          >
            <FolderOpen size={15} />
          </button>
        </div>
      </div>

      <div className="segmented">
        <button
          type="button"
          className={mode === "copy_to_output" ? "seg-btn active-safe" : "seg-btn"}
          onClick={() => onModeChange("copy_to_output")}
        >
          <ShieldCheck size={14} /> Safe Copy
        </button>
        <button
          type="button"
          className={mode === "in_place" ? "seg-btn active-warn" : "seg-btn"}
          onClick={() => onModeChange("in_place")}
        >
          <AlertTriangle size={14} /> In-Place (Undo)
        </button>
      </div>

      {mode === "copy_to_output" && (
        <label className="switch-row">
          <input
            type="checkbox"
            checked={sortIntoCategoryFolders}
            onChange={(e) => onToggleCategoryFolders(e.target.checked)}
          />
          <span>Sort into category subfolders</span>
        </label>
      )}

      <div className="scan-cta">
        {!scanning ? (
          <button
            type="button"
            className="btn-primary btn-full"
            disabled={!sourceDir.trim() || (mode === "copy_to_output" && !outputDir.trim())}
            onClick={onScan}
          >
            <Play size={15} /> Scan &amp; Dry-Run Preview
          </button>
        ) : (
          <button type="button" className="btn-danger btn-full" onClick={onCancel}>
            <Square size={15} /> Cancel Scan
          </button>
        )}
      </div>

      {scanning && progress && (
        <div className="progress-wrap">
          <div className="progress-bar">
            <div className="progress-fill" style={{ width: `${pct}%` }} />
          </div>
          <span className="progress-text">
            {progress.processed} / {progress.total} ({pct}%)
          </span>
        </div>
      )}
    </div>
  );
}