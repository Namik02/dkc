import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Badge } from "@/components/Badge";
import { BACKUP_ARTEFACT_KINDS, type BackupArtefactKind, type BackupManifest, type WorkflowStageId } from "@/types";

/** Real as of Phase 3. Registers exported E-Sys files into a protected,
 * per-vehicle backup directory and shows file-level verification status.
 * See src-tauri/src/backup/mod.rs for exactly what "verified" means here
 * (integrity, not semantic correctness of the BMW data). */
export function BackupPanel({
  vin,
  currentStage,
  onAdvance,
}: {
  vin: string;
  currentStage: WorkflowStageId;
  onAdvance: () => void;
}) {
  const [manifest, setManifest] = useState<BackupManifest | null>(null);
  const [busyKind, setBusyKind] = useState<BackupArtefactKind | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    const result = await invoke<BackupManifest>("backup_get_manifest", { vin });
    setManifest(result);
  }, [vin]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const registerFile = async (kind: BackupArtefactKind) => {
    setError(null);
    const picked = await open({ multiple: false, directory: false, title: "Select exported file" });
    if (typeof picked !== "string") return;

    setBusyKind(kind);
    try {
      await invoke("backup_register_artefact", { vin, kind, sourcePath: picked });
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusyKind(null);
    }
  };

  const isVerified = (kind: BackupArtefactKind) => {
    const label = BACKUP_ARTEFACT_KINDS.find((k) => k.kind === kind)?.label;
    return manifest?.artefacts.find((a) => a.kindName === label);
  };

  const overallReady = manifest
    ? manifest.hasUntouchedCopy && BACKUP_ARTEFACT_KINDS.every((k) => isVerified(k.kind)?.verified)
    : false;

  const [advancing, setAdvancing] = useState(false);
  const confirmBackup = async () => {
    setAdvancing(true);
    try {
      await invoke("workflow_advance");
      onAdvance();
    } finally {
      setAdvancing(false);
    }
  };

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>Backup — VIN {vin}</h3>
      <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
        Export your Vehicle Order (FA), ECU configuration (SVT) and coding data (NCD/CAFD) from
        E-Sys yourself, then point DyNamik at each exported file below. DyNamik copies the file
        into a protected backup folder, keeps an independent read-only second copy, and verifies
        the two match — it cannot verify that the file is semantically correct BMW coding data,
        only that it was copied and preserved intact.
      </p>

      {BACKUP_ARTEFACT_KINDS.map(({ kind, label }) => {
        const status = isVerified(kind);
        return (
          <div key={kind} className="toggle-row">
            <div className="toggle-row-text">
              <strong>{label}</strong>
              <span>
                {status?.present
                  ? status.verified
                    ? `Verified — ${status.sizeBytes ?? 0} bytes`
                    : "Present but not verified"
                  : "Not backed up yet"}
              </span>
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              {status?.verified && <Badge variant="success">Verified</Badge>}
              {status?.present && !status.verified && <Badge variant="warning">Unverified</Badge>}
              <button
                className="btn btn-secondary"
                disabled={busyKind === kind || status?.present}
                onClick={() => registerFile(kind)}
                type="button"
              >
                {status?.present ? "Backed up" : busyKind === kind ? "Copying…" : "Select file…"}
              </button>
            </div>
          </div>
        );
      })}

      {error && (
        <div className="warning-box" style={{ marginTop: 14 }}>
          {error}
        </div>
      )}

      <div className="warning-box" style={{ marginTop: 16 }}>
        <strong>{overallReady ? "Backup ready." : "Backup not ready."}</strong>{" "}
        {overallReady
          ? "All three artefacts are present with a verified, protected second copy."
          : "Flashing must not proceed until all three artefacts above show Verified."}
      </div>

      <button
        className="btn btn-primary"
        style={{ marginTop: 14 }}
        disabled={!overallReady || currentStage !== "backup" || advancing}
        onClick={confirmBackup}
        type="button"
      >
        {advancing ? "Confirming…" : "Confirm backup — continue"}
      </button>
    </div>
  );
}
