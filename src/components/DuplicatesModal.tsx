import { X } from "lucide-react";
import type { DuplicateGroup } from "../types/photosorter";

interface DuplicatesModalProps {
  duplicates: DuplicateGroup[];
  onClose: () => void;
}

export function DuplicatesModal({ duplicates, onClose }: DuplicatesModalProps) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-card" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div>
            <h3>Duplicate Files (BLAKE3 Content Hash)</h3>
            <p className="muted">Listed for manual review only — PhotoSorter never deletes files automatically.</p>
          </div>
          <button type="button" className="btn-secondary" onClick={onClose}>
            <X size={15} /> Close
          </button>
        </div>

        <div className="modal-body">
          {duplicates.length === 0 ? (
            <p className="muted">No duplicate files detected.</p>
          ) : (
            duplicates.map((dup) => (
              <div key={dup.blake3_hash} className="dup-group">
                <div className="dup-meta">
                  <code>{dup.blake3_hash.slice(0, 16)}...</code>
                  <span>{(dup.size_bytes / 1024).toFixed(1)} KB • {dup.paths.length} copies</span>
                </div>
                <ul>
                  {dup.paths.map((p) => (
                    <li key={p}><code>{p}</code></li>
                  ))}
                </ul>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}