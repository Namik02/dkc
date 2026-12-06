import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "@/components/Badge";
import type { BmwArchitecture, CompatibilityStatus, KeyStatus } from "@/types";

/** Stage 7 — Completion. A real report assembled from what DyNamik
 * itself tracked this session (vin, the architecture the user confirmed,
 * the backup directory/verification summary, SSH key provisioning
 * status) — no invented BMW-side data (head unit software version,
 * Digital Key status, etc. are not something DyNamik has a real source
 * for yet). */
export function CompletionPanel({
  vin,
  architecture,
  compatibilityStatus,
  onReset,
}: {
  vin: string;
  architecture: BmwArchitecture | "";
  compatibilityStatus: CompatibilityStatus | null;
  onReset: () => void;
}) {
  const [backupSummary, setBackupSummary] = useState("");
  const [keyStatus, setKeyStatus] = useState<KeyStatus | null>(null);
  const [failed, setFailed] = useState(false);
  const [generatedAt] = useState(() => new Date().toLocaleString());

  useEffect(() => {
    invoke<string>("backup_get_summary", { vin }).then(setBackupSummary);
    invoke<KeyStatus>("ssh_key_status", { vin }).then(setKeyStatus);
    invoke<boolean>("workflow_is_failed").then(setFailed);
  }, [vin]);

  const resetWorkflow = async () => {
    await invoke("workflow_reset");
    onReset();
  };

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>Installation report — VIN {vin}</h3>
      {failed ? (
        <Badge variant="danger">Session ended in failure</Badge>
      ) : (
        <Badge variant="success">Guided workflow completed</Badge>
      )}
      <p style={{ color: "var(--dk-text-muted)", fontSize: 12, marginTop: 10 }}>
        Generated {generatedAt}
      </p>

      <h4 style={{ marginBottom: 6 }}>Vehicle</h4>
      <p style={{ fontSize: 13, color: "var(--dk-text-secondary)" }}>
        VIN {vin}
        {architecture && ` — confirmed architecture: ${architecture}`}
        {compatibilityStatus && ` (${compatibilityStatus})`}
      </p>

      <h4 style={{ marginBottom: 6 }}>SSH root</h4>
      <p style={{ fontSize: 13, color: "var(--dk-text-secondary)" }}>
        {keyStatus && keyStatus !== "NotProvisioned" && "Provisioned" in keyStatus
          ? `Key stored — ${keyStatus.Provisioned.fingerprint}`
          : "No key stored for this VIN"}
      </p>

      <h4 style={{ marginBottom: 6 }}>Backup</h4>
      <pre
        style={{
          background: "var(--dk-bg-inset, #11151c)",
          padding: 12,
          borderRadius: 6,
          fontSize: 12,
          whiteSpace: "pre-wrap",
        }}
      >
        {backupSummary}
      </pre>

      <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)" }}>
        Full diagnostic log: see the per-session log file written by the backend's logging
        module (Settings → Diagnostic logs).
      </p>

      <button className="btn btn-secondary" style={{ marginTop: 14 }} onClick={resetWorkflow} type="button">
        Start a new guided session
      </button>
    </div>
  );
}
