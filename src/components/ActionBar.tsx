import { Check, Copy, Download, Undo2 } from "lucide-react";
import type { PreviewPlan, SortMode } from "../types/photosorter";

interface ActionBarProps {
  plan: PreviewPlan | null;
  mode: SortMode;
  applying: boolean;
  lastUndoLogPath: string | null;
  onApply: () => void;
  onExportCsv: () => void;
  onShowDuplicates: () => void;
  onUndo: () => void;
}

export function ActionBar({
  plan,
  mode,
  applying,
  lastUndoLogPath,
  onApply,
  onExportCsv,
  onShowDuplicates,
  onUndo,
}: ActionBarProps) {
  return (
    <footer className="action-bar">
      <div className="action-left">
        <button
          type="button"
          className="btn-secondary"
          disabled={!plan}
          onClick={onExportCsv}
        >
          <Download size={14} /> Export CSV
        </button>

        <button
          type="button"
          className="btn-secondary"
          disabled={!plan}
          onClick={onShowDuplicates}
        >
          <Copy size={14} /> Duplicates ({plan?.duplicates.length ?? 0})
        </button>

        {lastUndoLogPath && (
          <button
            type="button"
            className="btn-warn"
            disabled={applying}
            onClick={onUndo}
            title={lastUndoLogPath}
          >
            <Undo2 size={14} /> Undo Last In-Place
          </button>
        )}
      </div>

      <button
        type="button"
        className="btn-apply"
        disabled={!plan || plan.items.length === 0 || applying}
        onClick={onApply}
      >
        <Check size={15} />
        {applying
          ? "Applying..."
          : mode === "copy_to_output"
          ? `Apply • Copy ${plan?.items.length ?? 0} files`
          : `Apply • In-Place Rename ${plan?.items.length ?? 0} files`}
      </button>
    </footer>
  );
}