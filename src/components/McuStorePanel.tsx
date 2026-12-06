import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "@/components/Badge";
import {
  BMW_ARCHITECTURES,
  type BmwArchitecture,
  type CompatibilityStatus,
  type KeyStatus,
  type MguStorePrecondition,
  type ToolExecutionResult,
} from "@/types";

const PRECONDITION_LABEL: Record<MguStorePrecondition, string> = {
  SshRootNotVerified: "Architecture not confirmed compatible yet — confirm it above (or on the SSH Root panel).",
  SshIdentityMissing: "No SSH key stored for this VIN yet — import it on the SSH Root panel first.",
  HeadUnitUnreachable: "Head unit not reachable on the given IP/port.",
  Ready: "Ready to install.",
};

/** Real as of Phase 5. Wraps the upstream mgu-store installer: real
 * precondition checks (confirmed compatibility, a provisioned SSH key,
 * a live TCP reachability check), then a real subprocess run of
 * `first-install` with the stored key written to a short-lived temp file
 * that's deleted immediately afterwards regardless of outcome. See
 * src-tauri/src/tool_integration/mgu_store.rs. */
export function McuStorePanel({ vin }: { vin: string }) {
  const [architecture, setArchitecture] = useState<BmwArchitecture | "">("");
  const [compatibilityStatus, setCompatibilityStatus] = useState<CompatibilityStatus | null>(null);

  const [keyStatus, setKeyStatus] = useState<KeyStatus | null>(null);
  const [headUnitIp, setHeadUnitIp] = useState("");
  const [headUnitPort, setHeadUnitPort] = useState(22);

  const [precondition, setPrecondition] = useState<MguStorePrecondition | null>(null);
  const [checking, setChecking] = useState(false);

  const [installing, setInstalling] = useState(false);
  const [installResult, setInstallResult] = useState<ToolExecutionResult | null>(null);
  const [installError, setInstallError] = useState<string | null>(null);

  useEffect(() => {
    invoke<KeyStatus>("ssh_key_status", { vin }).then(setKeyStatus);
  }, [vin]);

  const confirmArchitecture = async (arch: BmwArchitecture) => {
    setArchitecture(arch);
    const [generation, variant] =
      arch === "id7" ? ["id7", null] : arch === "id8-bdc3" ? ["id8", "bdc3"] : ["id8", "bcp"];
    const result = await invoke<{ status: CompatibilityStatus }>("bmw_check_compatibility", {
      infotainmentGeneration: generation,
      bdcVariant: variant,
    });
    setCompatibilityStatus(result.status);
  };

  const checkReadiness = async () => {
    setChecking(true);
    try {
      const result = await invoke<MguStorePrecondition>("mgu_store_check_preconditions", {
        vin,
        compatibilityStatus: compatibilityStatus ?? "not_verified",
        headUnitIp,
        headUnitPort,
      });
      setPrecondition(result);
    } finally {
      setChecking(false);
    }
  };

  const doInstall = async () => {
    setInstalling(true);
    setInstallError(null);
    try {
      const result = await invoke<ToolExecutionResult>("mgu_store_install", {
        vin,
        compatibilityStatus: compatibilityStatus ?? "not_verified",
        headUnitIp,
        headUnitPort,
      });
      setInstallResult(result);
    } catch (e) {
      setInstallError(String(e));
    } finally {
      setInstalling(false);
    }
  };

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>Install MGU Store — VIN {vin}</h3>

      <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
        Requires SSH root already confirmed working for this vehicle (see the SSH Root panel for
        architecture confirmation and key import). This runs the separate, open-source{" "}
        <code style={{ fontFamily: "var(--dk-font-mono)" }}>mgu-store</code> installer — DyNamik
        does not reimplement it.
      </p>

      <div className="form-row">
        <label>Confirm infotainment architecture</label>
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
        {compatibilityStatus && (
          <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)", marginTop: 6 }}>
            Compatibility: <strong>{compatibilityStatus}</strong>
          </p>
        )}
      </div>

      <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)", marginTop: 10 }}>
        SSH key for this VIN:{" "}
        {keyStatus && keyStatus !== "NotProvisioned" && "Provisioned" in keyStatus ? (
          <Badge variant="success">Stored — {keyStatus.Provisioned.fingerprint}</Badge>
        ) : (
          <Badge variant="muted">Not stored yet</Badge>
        )}
      </p>

      <div className="form-row" style={{ marginTop: 14 }}>
        <label>Head unit address (SSH route — hotspot default is 172.16.222.97 per upstream docs)</label>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            type="text"
            placeholder="e.g. 172.16.222.97"
            value={headUnitIp}
            onChange={(e) => setHeadUnitIp(e.target.value)}
            style={{ flex: 1 }}
          />
          <input
            type="number"
            value={headUnitPort}
            onChange={(e) => setHeadUnitPort(Number(e.target.value) || 22)}
            style={{ width: 90 }}
          />
          <button
            className="btn btn-secondary"
            onClick={checkReadiness}
            disabled={checking || !headUnitIp}
            type="button"
          >
            {checking ? "Checking…" : "Check readiness"}
          </button>
        </div>
      </div>

      {precondition && (
        <div className={precondition === "Ready" ? "warning-box" : "warning-box"} style={{ marginTop: 14 }}>
          <strong>{precondition === "Ready" ? "Ready." : "Not ready."}</strong>{" "}
          {PRECONDITION_LABEL[precondition]}
        </div>
      )}

      <button
        className="btn btn-primary"
        style={{ marginTop: 14 }}
        disabled={precondition !== "Ready" || installing}
        onClick={doInstall}
        type="button"
      >
        {installing ? "Installing…" : "Install MGU Store"}
      </button>

      <p style={{ fontSize: 12.5, color: "var(--dk-text-muted)", marginTop: 10 }}>
        DyNamik runs the installer non-interactively and passes{" "}
        <code style={{ fontFamily: "var(--dk-font-mono)" }}>--no-restart-prompt</code>, since there's
        no terminal for its own restart prompt — per the upstream docs, you'll still need to
        manually restart the head unit afterwards for the Store tile to appear (this is a known
        iDrive 8 behaviour, not a DyNamik limitation).
      </p>

      {installError && (
        <div className="warning-box" style={{ marginTop: 14 }}>
          {installError}
        </div>
      )}
      {installResult && (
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
          {installResult.stdout}
          {installResult.stderr && `\n--- stderr ---\n${installResult.stderr}`}
          {"\n"}
          {installResult.success ? "Installer reported success." : "Installer reported FAILURE."}
        </pre>
      )}
    </div>
  );
}
