import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Badge } from "@/components/Badge";
import {
  BACKUP_ARTEFACT_KINDS,
  BMW_ARCHITECTURES,
  type BackupManifest,
  type BmwArchitecture,
  type CompatibilityResult,
  type KeyStatus,
  type SshRootExecutionResult,
  type WorkflowStageId,
} from "@/types";

/** Real as of Phase 4 (wrapper) and Phase 6 (stage gating). Wraps the
 * upstream idrive7-8-ssh-root tool: read-only `status` (raw output shown
 * as-is, never parsed), manual architecture confirmation feeding the
 * real compatibility engine, key import into the OS credential store, a
 * plain TCP reachability check, and the guarded `flash` path. See
 * src-tauri/src/tool_integration/ssh_root.rs for the safety gating.
 * Architecture/compatibility are lifted to the BMW page so the
 * Completion report and the mgu-store panel can read the same
 * confirmed value rather than each re-deriving their own. */
export function SshRootPanel({
  vin,
  currentStage,
  onAdvance,
  compatibility,
  onCompatibilityConfirmed,
}: {
  vin: string;
  currentStage: WorkflowStageId;
  onAdvance: () => void;
  compatibility: CompatibilityResult | null;
  onCompatibilityConfirmed: (result: CompatibilityResult) => void;
}) {
  const architecture: BmwArchitecture | "" = compatibility?.architecture ?? "";

  const [statusResult, setStatusResult] = useState<SshRootExecutionResult | null>(null);
  const [runningStatus, setRunningStatus] = useState(false);

  const [keyStatus, setKeyStatus] = useState<KeyStatus | null>(null);
  const [importingKey, setImportingKey] = useState(false);

  const [headUnitIp, setHeadUnitIp] = useState("");
  const [connectivity, setConnectivity] = useState<string | null>(null);
  const [checkingConnectivity, setCheckingConnectivity] = useState(false);

  const [manifest, setManifest] = useState<BackupManifest | null>(null);
  const [confirmFlash, setConfirmFlash] = useState(false);
  const [flashing, setFlashing] = useState(false);
  const [flashResult, setFlashResult] = useState<SshRootExecutionResult | null>(null);
  const [flashError, setFlashError] = useState<string | null>(null);

  const refreshKeyStatus = useCallback(async () => {
    const result = await invoke<KeyStatus>("ssh_key_status", { vin });
    setKeyStatus(result);
  }, [vin]);

  useEffect(() => {
    refreshKeyStatus();
    invoke<BackupManifest>("backup_get_manifest", { vin }).then(setManifest);
  }, [refreshKeyStatus, vin]);

  const backupVerified = manifest
    ? manifest.hasUntouchedCopy &&
      BACKUP_ARTEFACT_KINDS.every((k) => {
        const label = BACKUP_ARTEFACT_KINDS.find((x) => x.kind === k.kind)?.label;
        return manifest.artefacts.find((a) => a.kindName === label)?.verified;
      })
    : false;

  const runStatus = async () => {
    setRunningStatus(true);
    try {
      const result = await invoke<SshRootExecutionResult>("ssh_root_status");
      setStatusResult(result);
    } catch (e) {
      setStatusResult({ stdout: "", stderr: String(e), exitCode: null, success: false });
    } finally {
      setRunningStatus(false);
    }
  };

  const confirmArchitecture = async (arch: BmwArchitecture) => {
    const [generation, variant] =
      arch === "id7" ? ["id7", null] : arch === "id8-bdc3" ? ["id8", "bdc3"] : ["id8", "bcp"];
    const result = await invoke<CompatibilityResult>("bmw_check_compatibility", {
      infotainmentGeneration: generation,
      bdcVariant: variant,
    });
    onCompatibilityConfirmed(result);
  };

  const importKey = async () => {
    const picked = await open({ multiple: false, directory: false, title: "Select the generated id_rsa key" });
    if (typeof picked !== "string") return;
    setImportingKey(true);
    try {
      await invoke("ssh_key_import", { vin, keyPath: picked });
      await refreshKeyStatus();
    } finally {
      setImportingKey(false);
    }
  };

  const checkConnectivity = async () => {
    setCheckingConnectivity(true);
    setConnectivity(null);
    try {
      await invoke("ssh_validate_connectivity", { targetIp: headUnitIp, port: 22 });
      setConnectivity("Port 22 is reachable.");
    } catch (e) {
      setConnectivity(`Not reachable: ${e}`);
    } finally {
      setCheckingConnectivity(false);
    }
  };

  const doFlash = async () => {
    setFlashing(true);
    setFlashError(null);
    try {
      const result = await invoke<SshRootExecutionResult>("ssh_root_flash", {
        vin,
        architecture,
        compatibilityStatus: compatibility?.status,
        backupVerified,
      });
      setFlashResult(result);
      if (result.success) {
        await invoke("workflow_advance");
      } else {
        // Flash is single-attempt by design (SshRootSession never allows
        // a second one) — a reported failure here is a genuine dead end
        // for this guided session, not something to silently retry.
        await invoke("workflow_mark_failed");
      }
      onAdvance();
    } catch (e) {
      setFlashError(String(e));
      await invoke("workflow_mark_failed");
      onAdvance();
    } finally {
      setFlashing(false);
    }
  };

  const canFlash =
    currentStage === "ssh_root" &&
    architecture !== "" &&
    compatibility?.status === "compatible" &&
    backupVerified &&
    confirmFlash;

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>SSH Root — VIN {vin}</h3>

      <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
        1. Run <code style={{ fontFamily: "var(--dk-font-mono)" }}>status</code> and read the raw
        output yourself — DyNamik does not parse it, since the upstream tool doesn't document a
        stable format. 2. Confirm which architecture it shows. 3. Only then does Flash become
        available, and only once your backup is verified.
      </p>

      <button className="btn btn-secondary" onClick={runStatus} disabled={runningStatus} type="button">
        {runningStatus ? "Running status…" : "Run status"}
      </button>
      {statusResult && (
        <pre
          style={{
            background: "var(--dk-bg-inset, #11151c)",
            padding: 12,
            borderRadius: 6,
            fontSize: 12,
            marginTop: 12,
            whiteSpace: "pre-wrap",
            maxHeight: 220,
            overflow: "auto",
          }}
        >
          {statusResult.stdout || "(no stdout)"}
          {statusResult.stderr && `\n--- stderr ---\n${statusResult.stderr}`}
          {!statusResult.success && "\n(tool reported failure — see output above)"}
        </pre>
      )}

      <div className="form-row" style={{ marginTop: 18 }}>
        <label>Confirm infotainment architecture (from the output above)</label>
        <div style={{ display: "flex", gap: 8 }}>
          {BMW_ARCHITECTURES.map(({ value, label }) => (
            <button
              key={value}
              type="button"
              className={architecture === value ? "btn btn-primary" : "btn btn-secondary"}
              onClick={() => confirmArchitecture(value)}
            >
              {label}
            </button>
          ))}
        </div>
      </div>
      {compatibility && (
        <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)", marginTop: 6 }}>
          Compatibility: <strong>{compatibility.status}</strong> — {compatibility.reason}
        </p>
      )}

      <div className="form-row" style={{ marginTop: 18 }}>
        <label>SSH key (imported into the OS credential store, never shown here)</label>
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          {keyStatus && keyStatus !== "NotProvisioned" && "Provisioned" in keyStatus ? (
            <Badge variant="success">Stored — {keyStatus.Provisioned.fingerprint}</Badge>
          ) : (
            <Badge variant="muted">No key stored for this VIN</Badge>
          )}
          <button className="btn btn-secondary" onClick={importKey} disabled={importingKey} type="button">
            {importingKey ? "Importing…" : "Import id_rsa…"}
          </button>
        </div>
      </div>

      <div className="form-row" style={{ marginTop: 18 }}>
        <label>Head unit IP (as shown by the tool / your connection)</label>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            type="text"
            placeholder="e.g. 169.254.x.x"
            value={headUnitIp}
            onChange={(e) => setHeadUnitIp(e.target.value)}
            style={{ flex: 1 }}
          />
          <button
            className="btn btn-secondary"
            onClick={checkConnectivity}
            disabled={checkingConnectivity || !headUnitIp}
            type="button"
          >
            {checkingConnectivity ? "Checking…" : "Check port 22"}
          </button>
        </div>
        {connectivity && (
          <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)", marginTop: 6 }}>{connectivity}</p>
        )}
      </div>

      <div className="warning-box" style={{ marginTop: 18 }}>
        <label style={{ display: "flex", gap: 8, alignItems: "flex-start", cursor: "pointer" }}>
          <input
            type="checkbox"
            checked={confirmFlash}
            onChange={(e) => setConfirmFlash(e.target.checked)}
            style={{ marginTop: 3 }}
          />
          <span>
            I have a verified backup, I've confirmed the architecture above matches my vehicle, and
            I understand <strong>flash</strong> can only run once per session and may erase coding
            and CAFD definitions.
          </span>
        </label>
      </div>

      <button
        className="btn btn-primary"
        style={{ marginTop: 14 }}
        disabled={!canFlash || flashing}
        onClick={doFlash}
        type="button"
      >
        {flashing ? "Flashing…" : "Flash + Enable SSH Root"}
      </button>

      {flashError && (
        <div className="warning-box" style={{ marginTop: 14 }}>
          {flashError}
        </div>
      )}
      {flashResult && (
        <pre
          style={{
            background: "var(--dk-bg-inset, #11151c)",
            padding: 12,
            borderRadius: 6,
            fontSize: 12,
            marginTop: 14,
            whiteSpace: "pre-wrap",
          }}
        >
          {flashResult.stdout}
          {flashResult.stderr && `\n--- stderr ---\n${flashResult.stderr}`}
          {"\n"}
          {flashResult.success ? "Tool reported success." : "Tool reported FAILURE — do not retry blindly."}
        </pre>
      )}
    </div>
  );
}
