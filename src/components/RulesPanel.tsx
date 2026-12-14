import { useState } from "react";
import { FileCode, FolderOpen, RotateCcw, Save } from "lucide-react";
import type { RuleConfig } from "../types/photosorter";

interface RulesPanelProps {
  config: RuleConfig;
  liveSample: string;
  onTemplateChange: (template: string) => void;
  onConfigChange: (next: RuleConfig) => void;
  onLoadConfig: () => void;
  onSaveConfig: () => void;
  onResetConfig: () => void;
}

const TOKENS = [
  "{date:%Y-%m-%d}",
  "{time:%H-%M-%S}",
  "{category}",
  "{camera}",
  "{index:04}",
  "{orig}",
];

export function RulesPanel({
  config,
  liveSample,
  onTemplateChange,
  onConfigChange,
  onLoadConfig,
  onSaveConfig,
  onResetConfig,
}: RulesPanelProps) {
  const [showJson, setShowJson] = useState(false);
  const [jsonError, setJsonError] = useState<string | null>(null);
  const [jsonDraft, setJsonDraft] = useState("");

  function toggleJsonEditor() {
    if (!showJson) {
      setJsonDraft(JSON.stringify(config, null, 2));
      setJsonError(null);
    }
    setShowJson(!showJson);
  }

  function applyJsonDraft() {
    try {
      const parsed = JSON.parse(jsonDraft) as RuleConfig;
      onConfigChange(parsed);
      setJsonError(null);
      setShowJson(false);
    } catch (err) {
      setJsonError(err instanceof Error ? err.message : "Invalid JSON");
    }
  }

  return (
    <section className="panel">
      <div className="panel-header">
        <h2>2. Naming Template &amp; Rules</h2>
        <div className="header-actions">
          <button type="button" className="btn-secondary" onClick={toggleJsonEditor}>
            <FileCode size={14} /> {showJson ? "Hide Rules JSON" : "Edit Rules JSON"}
          </button>
          <button type="button" className="btn-secondary" onClick={onLoadConfig}>
            <FolderOpen size={14} /> Load Config
          </button>
          <button type="button" className="btn-secondary" onClick={onSaveConfig}>
            <Save size={14} /> Save Config
          </button>
          <button type="button" className="btn-secondary" onClick={onResetConfig}>
            <RotateCcw size={14} /> Reset
          </button>
        </div>
      </div>

      <div className="template-row">
        <div className="field flex-1">
          <label>Naming Template</label>
          <input
            type="text"
            value={config.naming_template}
            onChange={(e) => onTemplateChange(e.target.value)}
            placeholder="{date:%Y-%m-%d}_{time:%H-%M-%S}_{category}_{orig}"
          />
          <div className="token-chips">
            {TOKENS.map((tok) => (
              <button
                key={tok}
                type="button"
                className="chip"
                onClick={() => onTemplateChange(config.naming_template + "_" + tok)}
              >
                + {tok}
              </button>
            ))}
          </div>
        </div>

        <div className="preview-box">
          <span className="muted">Live Preview</span>
          <code>{liveSample}</code>
        </div>
      </div>

      {showJson && (
        <div className="json-editor">
          <textarea
            rows={12}
            value={jsonDraft}
            onChange={(e) => setJsonDraft(e.target.value)}
          />
          {jsonError && <div className="error-text">{jsonError}</div>}
          <div className="json-actions">
            <button type="button" className="btn-primary" onClick={applyJsonDraft}>
              Apply Rules JSON
            </button>
          </div>
        </div>
      )}
    </section>
  );
}