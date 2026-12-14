import { FolderOpen, Play, Square } from "lucide-react";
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
    <section className="panel">
      <div className="panel-header">
        <h2>1. Folders &amp; Mode</h2>
        <span className="hint">100% offline • Originals untouched by default</span>
      </div>

      <div className="grid-two">
        <div className="field">
          <label>Source Folder</label>
          <div className="input-row">
            <input
              type="text"
              value={sourceDir}
              onChange={(e) => onSourceChange(e.target.value)}
              placeholder="C:\Users\...\MessyPhotos"
            />
            <button type="button" className="btn-secondary" onClick={onPickSource}>
              <FolderOpen size={15} /> Browse
            </button>
          </div>
        </div>

        <div className="field">
          <label>
            Output Folder{" "}
            {mode === "in_place" && <span className="muted">(not used in In-Place)</span>}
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
              className="btn-secondary"
              disabled={mode === "in_place"}
              onClick={onPickOutput}
            >
              <FolderOpen size={15} /> Browse
            </button>
          </div>
        </div>
      </div>

      <div className="controls-row">
        <div className="radio-group">
          <label className="radio-pill">
            <input
              type="radio"
              name="sort-mode"
              checked={mode === "copy_to_output"}
              onChange={() => onModeChange("copy_to_output")}
            />
            <span>Copy to output folder (Safe default)</span>
          </label>
          <label className="radio-pill warn-border">
            <input
              type="radio"
              name="sort-mode"
              checked={mode === "in_place"}
              onChange={() => onModeChange("in_place")}
            />
            <span>In-place rename (Opt-in, writes JSON undo log)</span>
          </label>
        </div>

        {mode === "copy_to_output" && (
          <label className="checkbox-inline">
            <input
              type="checkbox"
              checked={sortIntoCategoryFolders}
              onChange={(e) => onToggleCategoryFolders(e.target.checked)}
            />
            <span>Sort into category subfolders</span>
          </label>
        )}

        <div className="scan-actions">
          {!scanning ? (
            <button
              type="button"
              className="btn-primary"
              disabled={!sourceDir.trim() || (mode === "copy_to_output" && !outputDir.trim())}
              onClick={onScan}
            >
              <Play size={15} /> Scan &amp; Dry-Run Preview
            </button>
          ) : (
            <button type="button" className="btn-danger" onClick={onCancel}>
              <Square size={15} /> Cancel Scan
            </button>
          )}
        </div>
      </div>

      {scanning && progress && (
        <div className="progress-wrap">
          <div className="progress-bar">
            <div className="progress-fill" style={{ width: `${pct}%` }} />
          </div>
          <span className="progress-text">
            Scanning {progress.processed} / {progress.total} groups ({pct}%)
          </span>
        </div>
      )}
    </section>
  );
}