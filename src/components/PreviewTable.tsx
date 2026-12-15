import { useMemo, useState } from "react";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Copy,
  FileCheck2,
  FolderSearch,
  Layers,
  Search,
  Sparkles,
} from "lucide-react";
import type { FileCategory, PreviewPlan } from "../types/photosorter";

interface PreviewTableProps {
  plan: PreviewPlan | null;
}

const CATEGORIES: { value: "all" | FileCategory; label: string }[] = [
  { value: "all", label: "All categories" },
  { value: "camera_photo", label: "Camera Photo" },
  { value: "raw", label: "RAW" },
  { value: "video", label: "Video" },
  { value: "screenshot", label: "Screenshot" },
  { value: "snapchat", label: "Snapchat / Social" },
  { value: "other", label: "Other" },
];

export function PreviewTable({ plan }: PreviewTableProps) {
  const [search, setSearch] = useState("");
  const [categoryFilter, setCategoryFilter] = useState<"all" | FileCategory>("all");
  const [onlyLowConfidence, setOnlyLowConfidence] = useState(false);
  const [onlyCollisions, setOnlyCollisions] = useState(false);

  const filtered = useMemo(() => {
    if (!plan) return [];
    const q = search.trim().toLowerCase();
    return plan.items.filter((item) => {
      if (categoryFilter !== "all" && item.category !== categoryFilter) return false;
      if (onlyLowConfidence && !item.low_confidence) return false;
      if (onlyCollisions && !item.collision) return false;
      if (
        q &&
        !item.old_name.toLowerCase().includes(q) &&
        !item.new_name.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [plan, search, categoryFilter, onlyLowConfidence, onlyCollisions]);

  if (!plan) {
    return (
      <div className="empty-hero">
        <div className="empty-card">
          <div className="empty-icon">
            <Sparkles size={26} />
          </div>
          <h2>Ready for Dry-Run Preview</h2>
          <p>
            Pick a messy folder in the left sidebar and run a non-destructive scan.
            Nothing is copied or renamed until you click <strong>Apply</strong>.
          </p>
          <div className="feature-grid">
            <div className="feature-item">
              <FolderSearch size={16} />
              <div>
                <strong>5,000+ Files</strong>
                <span>Parallel scan with cancel</span>
              </div>
            </div>
            <div className="feature-item">
              <FileCheck2 size={16} />
              <div>
                <strong>RAW + JPG + XMP</strong>
                <span>Pairs renamed together</span>
              </div>
            </div>
            <div className="feature-item">
              <Copy size={16} />
              <div>
                <strong>BLAKE3 Duplicates</strong>
                <span>Inspect without auto-delete</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="workspace-content">
      <div className="kpi-grid">
        <div className="kpi-card">
          <span className="kpi-label">Media Groups</span>
          <strong className="kpi-value">{plan.total_groups}</strong>
          <span className="kpi-sub">{plan.items.length} total files</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Collisions Resolved</span>
          <strong className={plan.collision_count > 0 ? "kpi-value text-red" : "kpi-value"}>
            {plan.collision_count}
          </strong>
          <span className="kpi-sub">Deterministic _001, _002</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Low-Confidence Dates</span>
          <strong
            className={plan.low_confidence_count > 0 ? "kpi-value text-amber" : "kpi-value"}
          >
            {plan.low_confidence_count}
          </strong>
          <span className="kpi-sub">Modified / Created fallback</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Duplicate Groups</span>
          <strong className={plan.duplicates.length > 0 ? "kpi-value text-blue" : "kpi-value"}>
            {plan.duplicates.length}
          </strong>
          <span className="kpi-sub">Verified via BLAKE3</span>
        </div>
      </div>

      <div className="toolbar">
        <div className="search-box">
          <Search size={14} />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter old or new filename..."
          />
        </div>

        <select
          value={categoryFilter}
          onChange={(e) => setCategoryFilter(e.target.value as "all" | FileCategory)}
        >
          {CATEGORIES.map((c) => (
            <option key={c.value} value={c.value}>
              {c.label}
            </option>
          ))}
        </select>

        <button
          type="button"
          className={onlyLowConfidence ? "filter-pill active-amber" : "filter-pill"}
          onClick={() => setOnlyLowConfidence(!onlyLowConfidence)}
        >
          <AlertTriangle size={13} /> Low-Confidence
        </button>

        <button
          type="button"
          className={onlyCollisions ? "filter-pill active-red" : "filter-pill"}
          onClick={() => setOnlyCollisions(!onlyCollisions)}
        >
          <Layers size={13} /> Collisions
        </button>
      </div>

      <div className="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Original File</th>
              <th></th>
              <th>Target Name</th>
              <th>Date Source</th>
              <th>Category</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {filtered.slice(0, 1000).map((item, idx) => (
              <tr
                key={`${item.old_path}-${idx}`}
                className={item.collision ? "row-collision" : undefined}
              >
                <td title={item.old_path}>
                  <code>{item.old_name}</code>
                  {item.is_companion && <span className="tag-pair">pair/xmp</span>}
                </td>
                <td className="arrow-cell">
                  <ArrowRight size={13} />
                </td>
                <td title={item.new_path}>
                  <code className="new-name">{item.new_name}</code>
                </td>
                <td>
                  <span className={item.low_confidence ? "badge-warn" : "badge-ok"}>
                    {item.low_confidence ? (
                      <AlertTriangle size={12} />
                    ) : (
                      <CheckCircle2 size={12} />
                    )}
                    {item.date_source_label}
                  </span>
                </td>
                <td>
                  <span className="badge-cat">{item.category}</span>
                </td>
                <td>
                  {item.collision ? (
                    <span className="badge-collision">
                      <Layers size={12} /> {item.collision_suffix}
                    </span>
                  ) : (
                    <span className="muted">Clean</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {filtered.length > 1000 && (
          <div className="table-note">
            Showing first 1,000 of {filtered.length} matching files (all {plan.items.length} files are included in Apply and CSV export).
          </div>
        )}
      </div>
    </div>
  );
}