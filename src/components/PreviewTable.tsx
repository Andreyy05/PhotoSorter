import { useMemo, useState } from "react";
import { AlertTriangle, CheckCircle2, Layers, Search } from "lucide-react";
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
      <section className="panel empty-state">
        <p>Select a source folder and click <strong>Scan &amp; Dry-Run Preview</strong>. Nothing is written until you click Apply.</p>
      </section>
    );
  }

  return (
    <section className="panel">
      <div className="panel-header">
        <div className="summary-pills">
          <h2>3. Dry-Run Preview</h2>
          <span className="pill">{plan.total_groups} groups ({plan.items.length} files)</span>
          {plan.collision_count > 0 && (
            <span className="pill pill-warn">{plan.collision_count} collisions resolved</span>
          )}
          {plan.low_confidence_count > 0 && (
            <span className="pill pill-amber">{plan.low_confidence_count} low-confidence dates</span>
          )}
          {plan.duplicates.length > 0 && (
            <span className="pill pill-info">{plan.duplicates.length} duplicate groups</span>
          )}
        </div>
      </div>

      <div className="filters-row">
        <div className="search-box">
          <Search size={14} />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter by old or new filename..."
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

        <label className="checkbox-inline">
          <input
            type="checkbox"
            checked={onlyLowConfidence}
            onChange={(e) => setOnlyLowConfidence(e.target.checked)}
          />
          <span>Low-confidence only</span>
        </label>

        <label className="checkbox-inline">
          <input
            type="checkbox"
            checked={onlyCollisions}
            onChange={(e) => setOnlyCollisions(e.target.checked)}
          />
          <span>Collisions only</span>
        </label>
      </div>

      <div className="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Old Name</th>
              <th>New Name</th>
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
                  {item.is_companion && <span className="tag-pair">sidecar/pair</span>}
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
                    <span className="muted">OK</span>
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
    </section>
  );
}