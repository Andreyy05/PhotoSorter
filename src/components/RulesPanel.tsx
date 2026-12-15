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
    <div className="sidebar-section">
      <div className="section-title">
        <span>2. Naming Template &amp; Rules</span>
        <div className="mini-actions">
          <button
            type="button"
            className="btn-ghost"
            title="Edit Rules JSON"
            onClick={toggleJsonEditor}
          >
            <FileCode size={14} />
          </button>
          <button
            type="button"
            className="btn-ghost"
            title="Load Config (TOML/JSON)"
            onClick={onLoadConfig}
          >
            <FolderOpen size={14} />
          </button>
          <button
            type="button"
            className="btn-ghost"
            title="Save Config"
            onClick={onSaveConfig}
          >
            <Save size={14} />
          </button>
          <button
            type="button"
            className="btn-ghost"
            title="Reset to Defaults"
            onClick={onResetConfig}
          >
            <RotateCcw size={14} />
          </button>
        </div>
      </div>

      <div className="field">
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
              +{tok}
            </button>
          ))}
        </div>
      </div>

      <div className="preview-box">
        <span className="preview-label">Live Output Sample</span>
        <code>{liveSample}</code>
      </div>

      {showJson && (
        <div className="json-editor">
          <textarea
            rows={10}
            value={jsonDraft}
            onChange={(e) => setJsonDraft(e.target.value)}
          />
          {jsonError && <div className="error-text">{jsonError}</div>}
          <button type="button" className="btn-primary btn-full" onClick={applyJsonDraft}>
            Apply Rules JSON
          </button>
        </div>
      )}
    </div>
  );
}