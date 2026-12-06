import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { BACKUP_ARTEFACT_KINDS, type BackupManifest, type WorkflowStageId } from "@/types";

/** Stage 5 — Restore coding. The actual write happens inside E-Sys,
 * performed by the customer — DyNamik's real contribution is the guard:
 * it won't let the user mark this stage complete without a verified
 * backup matching this vehicle's VIN and an explicit confirmation. See
 * src-tauri/src/tool_integration/esys.rs::guard_restore. */
export function RestoreCodingPanel({
  vin,
  currentStage,
  onAdvance,
}: {
  vin: string;
  currentStage: WorkflowStageId;
  onAdvance: () => void;
}) {
  const [guidance, setGuidance] = useState("");
  const [manifest, setManifest] = useState<BackupManifest | null>(null);
  const [confirmed, setConfirmed] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<string>("esys_restore_guidance").then(setGuidance);
    invoke<BackupManifest>("backup_get_manifest", { vin }).then(setManifest);
  }, [vin]);

  const backupVerified = manifest
    ? manifest.hasUntouchedCopy &&
      BACKUP_ARTEFACT_KINDS.every(
        (k) => manifest.artefacts.find((a) => a.kindName === k.label)?.verified,
      )
    : false;

  const canConfirm = currentStage === "restore_coding" && backupVerified && confirmed;

  const confirmRestore = async () => {
    setConfirming(true);
    setError(null);
    try {
      await invoke("esys_guard_restore", {
        backupVerified,
        backupVin: vin,
        connectedVin: vin,
        userConfirmed: confirmed,
      });
      await invoke("workflow_advance");
      onAdvance();
    } catch (e) {
      setError(String(e));
    } finally {
      setConfirming(false);
    }
  };

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>Restore coding — VIN {vin}</h3>
      <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>{guidance}</p>

      <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)" }}>
        Backup status: <strong>{backupVerified ? "verified" : "not verified yet"}</strong>
        {!backupVerified && " — go back to the Backup panel and verify all three artefacts first."}
      </p>

      <div className="warning-box" style={{ marginTop: 10 }}>
        <label style={{ display: "flex", gap: 8, alignItems: "flex-start", cursor: "pointer" }}>
          <input
            type="checkbox"
            checked={confirmed}
            onChange={(e) => setConfirmed(e.target.checked)}
            style={{ marginTop: 3 }}
          />
          <span>I have restored the coding data inside E-Sys from the verified backup above.</span>
        </label>
      </div>

      <button
        className="btn btn-primary"
        style={{ marginTop: 14 }}
        disabled={!canConfirm || confirming}
        onClick={confirmRestore}
        type="button"
      >
        {confirming ? "Confirming…" : "Confirm restore complete"}
      </button>

      {error && (
        <div className="warning-box" style={{ marginTop: 14 }}>
          {error}
        </div>
      )}
    </div>
  );
}
