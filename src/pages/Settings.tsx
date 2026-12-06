import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useAppState } from "@/state/AppStateContext";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import type {
  EsysDetectionResult,
  MguStoreDetectionResult,
  SshRootDetectionResult,
  SimVehicleStatus,
} from "@/types";

const APP_VERSION = "0.1.0-dev";

export function SettingsPage() {
  const { settings, updateSettings } = useAppState();
  const [esysResult, setEsysResult] = useState<EsysDetectionResult | null>(null);
  const [detecting, setDetecting] = useState(false);
  const [sshRootResult, setSshRootResult] = useState<SshRootDetectionResult | null>(null);
  const [detectingSshRoot, setDetectingSshRoot] = useState(false);
  const [mguStoreResult, setMguStoreResult] = useState<MguStoreDetectionResult | null>(null);
  const [detectingMguStore, setDetectingMguStore] = useState(false);
  const [simVehicle, setSimVehicle] = useState<SimVehicleStatus | null>(null);
  const [simVehicleBusy, setSimVehicleBusy] = useState(false);
  const [simVehicleVin, setSimVehicleVin] = useState("SIMDYNAMIK0000001");
  const [simVehicleSshPort, setSimVehicleSshPort] = useState(22);

  useEffect(() => {
    invoke<SimVehicleStatus>("testing_sim_vehicle_status").then(setSimVehicle);
  }, []);

  const startSimVehicle = async () => {
    setSimVehicleBusy(true);
    try {
      const status = await invoke<SimVehicleStatus>("testing_start_sim_vehicle", {
        vin: simVehicleVin,
        sshPort: simVehicleSshPort,
      });
      setSimVehicle(status);
    } catch (e) {
      setSimVehicle({ running: false, config: null, doipPort: null, error: String(e) });
    } finally {
      setSimVehicleBusy(false);
    }
  };

  const stopSimVehicle = async () => {
    setSimVehicleBusy(true);
    try {
      setSimVehicle(await invoke<SimVehicleStatus>("testing_stop_sim_vehicle"));
    } finally {
      setSimVehicleBusy(false);
    }
  };

  const pickEsysPath = async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      title: "Select your E-Sys installation (E-Sys.exe)",
    });
    if (typeof picked === "string") {
      updateSettings({ esysInstallPath: picked });
    }
  };

  const detectEsys = async () => {
    setDetecting(true);
    try {
      // Sync the configured path to the backend before asking it to
      // detect — the backend is the source of truth for what it will
      // actually try to launch later, not the Settings form alone.
      await invoke("set_esys_install_path", { path: settings.esysInstallPath });
      const result = await invoke<EsysDetectionResult>("esys_detect");
      setEsysResult(result);
    } finally {
      setDetecting(false);
    }
  };

  const pickSshRootPath = async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      title: "Select the SSH-root tool (MGU-SSH.exe or ssh_enable.py)",
    });
    if (typeof picked === "string") {
      updateSettings({ sshRootToolPath: picked });
    }
  };

  const detectSshRoot = async () => {
    setDetectingSshRoot(true);
    try {
      await invoke("set_ssh_root_tool_path", { path: settings.sshRootToolPath });
      const result = await invoke<SshRootDetectionResult>("ssh_root_detect");
      setSshRootResult(result);
    } finally {
      setDetectingSshRoot(false);
    }
  };

  const pickMguStorePath = async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      title: "Select the mgu-store installer (install.ps1 or mgu-install.js)",
    });
    if (typeof picked === "string") {
      updateSettings({ mguStoreInstallerPath: picked });
    }
  };

  const detectMguStore = async () => {
    setDetectingMguStore(true);
    try {
      await invoke("set_mgu_store_installer_path", { path: settings.mguStoreInstallerPath });
      const result = await invoke<MguStoreDetectionResult>("mgu_store_detect");
      setMguStoreResult(result);
    } finally {
      setDetectingMguStore(false);
    }
  };

  return (
    <>
      <PageHeader title="Settings" />

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Connection settings</h3>
        <div className="toggle-row">
          <div className="toggle-row-text">
            <strong>Simulation Mode</strong>
            <span>
              When on, vehicle-facing operations return synthetic data and no real ENET/SSH/E-Sys
              commands are issued. Ships on by default.
            </span>
          </div>
          <input
            type="checkbox"
            checked={settings.simulationMode}
            onChange={(e) =>
              updateSettings({
                simulationMode: e.target.checked,
                // Mutually exclusive with Testing Mode — see that
                // toggle's own description.
                testingMode: e.target.checked ? false : settings.testingMode,
              })
            }
          />
        </div>
        <div className="toggle-row">
          <div className="toggle-row-text">
            <strong>Testing Mode</strong>
            <span>
              Different from Simulation Mode: this keeps DyNamik's <em>real</em> detection code
              running, but points it at a local simulated vehicle (below) instead of requiring a
              real ENET cable and BMW. Does not make the real ssh-root/mgu-store tools succeed —
              only DyNamik's own detection/precondition/workflow logic is genuinely exercised this
              way. Mutually exclusive with Simulation Mode.
            </span>
          </div>
          <input
            type="checkbox"
            checked={settings.testingMode}
            onChange={(e) =>
              updateSettings({
                testingMode: e.target.checked,
                simulationMode: e.target.checked ? false : settings.simulationMode,
              })
            }
          />
        </div>
        {settings.testingMode && (
          <div className="form-row">
            <label>Testing Mode target address</label>
            <input
              type="text"
              placeholder="127.0.0.1 (the simulated vehicle's default)"
              value={settings.testingTargetIp ?? ""}
              onChange={(e) => updateSettings({ testingTargetIp: e.target.value || null })}
            />
          </div>
        )}
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Simulated vehicle</h3>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          Runs locally inside DyNamik itself: a real DoIP (ISO 13400-2) responder plus a plain TCP
          listener standing in for a head unit's SSH port — enough for Testing Mode's real
          detection and connectivity checks to succeed against something. It is <strong>not</strong>{" "}
          a BMW head unit and will not make the real ssh-root/mgu-store tools' own commands
          succeed, since their actual internals aren't public. See <code>docs/PROJECT_STATUS.md</code>{" "}
          for exactly what this does and doesn't prove.
        </p>
        <div className="form-row">
          <label>Simulated VIN (must be 17 characters)</label>
          <input
            type="text"
            value={simVehicleVin}
            maxLength={17}
            disabled={!!simVehicle?.running}
            onChange={(e) => setSimVehicleVin(e.target.value.toUpperCase())}
          />
        </div>
        <div className="form-row">
          <label>Simulated SSH port</label>
          <input
            type="number"
            value={simVehicleSshPort}
            disabled={!!simVehicle?.running}
            onChange={(e) => setSimVehicleSshPort(Number(e.target.value))}
          />
        </div>
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          {simVehicle?.running ? (
            <button
              className="btn btn-secondary"
              onClick={stopSimVehicle}
              disabled={simVehicleBusy}
              type="button"
            >
              Stop simulated vehicle
            </button>
          ) : (
            <button
              className="btn btn-primary"
              onClick={startSimVehicle}
              disabled={simVehicleBusy}
              type="button"
            >
              Start simulated vehicle
            </button>
          )}
          {simVehicle?.running ? (
            <Badge variant="success">
              Running — VIN {simVehicle.config?.vin}, DoIP port {simVehicle.doipPort}, SSH port{" "}
              {simVehicle.config?.sshPort}
            </Badge>
          ) : (
            <Badge variant="muted">Not running</Badge>
          )}
        </div>
        {simVehicle?.error && (
          <p style={{ color: "var(--dk-danger, #e05555)", fontSize: 13 }}>{simVehicle.error}</p>
        )}
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Tool locations</h3>
        <div className="form-row">
          <label>E-Sys installation path</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="text"
              placeholder="Not set — browse to E-Sys.exe or its folder"
              value={settings.esysInstallPath ?? ""}
              onChange={(e) => updateSettings({ esysInstallPath: e.target.value || null })}
              style={{ flex: 1 }}
            />
            <button className="btn btn-secondary" onClick={pickEsysPath} type="button">
              Browse…
            </button>
            <button
              className="btn btn-secondary"
              onClick={detectEsys}
              disabled={detecting}
              type="button"
            >
              {detecting ? "Checking…" : "Detect"}
            </button>
          </div>
        </div>

        {esysResult && <EsysResultBadge result={esysResult} />}

        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, margin: "10px 0 0" }}>
          Detection only checks that a file exists at this path (or a folder containing
          <code style={{ fontFamily: "var(--dk-font-mono)" }}> E-Sys.exe</code>) — it does not
          validate the installation's version or that it's a genuine, legitimately obtained
          copy. DyNamik never bundles or redistributes E-Sys itself.
        </p>

        <div className="form-row" style={{ marginTop: 18 }}>
          <label>SSH-root tool path (idrive7-8-ssh-root)</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="text"
              placeholder="Not set — browse to MGU-SSH.exe, ssh_enable.py, or their folder"
              value={settings.sshRootToolPath ?? ""}
              onChange={(e) => updateSettings({ sshRootToolPath: e.target.value || null })}
              style={{ flex: 1 }}
            />
            <button className="btn btn-secondary" onClick={pickSshRootPath} type="button">
              Browse…
            </button>
            <button
              className="btn btn-secondary"
              onClick={detectSshRoot}
              disabled={detectingSshRoot}
              type="button"
            >
              {detectingSshRoot ? "Checking…" : "Detect"}
            </button>
          </div>
        </div>

        {sshRootResult && <SshRootResultBadge result={sshRootResult} />}

        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, margin: "10px 0 0" }}>
          A separate, open-source tool (not bundled with DyNamik) from{" "}
          <code style={{ fontFamily: "var(--dk-font-mono)" }}>
            github.com/cauliflowermossgrape/idrive7-8-ssh-root
          </code>
          . Either the prebuilt Windows executable or the Python script works — if you point at
          the script, DyNamik looks for a Python interpreter on PATH to run it with.
        </p>

        <div className="form-row" style={{ marginTop: 18 }}>
          <label>mgu-store installer path</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="text"
              placeholder="Not set — browse to install.ps1, mgu-install.js, or their folder"
              value={settings.mguStoreInstallerPath ?? ""}
              onChange={(e) => updateSettings({ mguStoreInstallerPath: e.target.value || null })}
              style={{ flex: 1 }}
            />
            <button className="btn btn-secondary" onClick={pickMguStorePath} type="button">
              Browse…
            </button>
            <button
              className="btn btn-secondary"
              onClick={detectMguStore}
              disabled={detectingMguStore}
              type="button"
            >
              {detectingMguStore ? "Checking…" : "Detect"}
            </button>
          </div>
        </div>

        {mguStoreResult && <MguStoreResultBadge result={mguStoreResult} />}

        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, margin: "10px 0 0" }}>
          A separate, open-source tool (not bundled with DyNamik) from{" "}
          <code style={{ fontFamily: "var(--dk-font-mono)" }}>
            github.com/robertnisipeanu/mgu-store
          </code>{" "}
          (GPL-3.0-or-later). Either the PowerShell installer or the Node.js alternative works —
          DyNamik looks for a matching interpreter (PowerShell/Node) on PATH.
        </p>
      </div>

      <div className="grid-2">
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Installation preferences</h3>
          <p className="empty-state">No configurable preferences yet.</p>
        </div>
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Software updates</h3>
          <p className="empty-state">Update architecture not implemented — placeholder only.</p>
        </div>
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Diagnostic logs</h3>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          Logs are written per-session by the backend's logging module. Private key paths are
          redacted before anything is written.
        </p>
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>About DyNamik</h3>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>Version {APP_VERSION}</p>
        <h4 style={{ marginBottom: 6 }}>Licence information</h4>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          DyNamik integrates with, or plans to integrate with, third-party open-source projects
          under their own licences (the Unlicense, GPL-3.0-or-later) and with separately-licensed
          proprietary software (E-Sys). DyNamik never bundles or redistributes any of these —
          each is detected on, and invoked against, a copy the user separately obtained. See{" "}
          <code>docs/THIRD_PARTY_NOTICES.md</code> in the project repository for the full
          register, <code>docs/THIRD_PARTY_SOURCES.md</code> for the upstream research behind
          it, and <code>docs/licenses/</code> for the generated dependency-license reports.
        </p>
        <h4 style={{ marginBottom: 6 }}>End User Licence Agreement</h4>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          See <code>docs/EULA.md</code> in the project repository.{" "}
          <strong>This is a drafting placeholder, not a reviewed legal document</strong> — it has
          not been reviewed by a lawyer and must not be relied on for a paying customer.
        </p>
      </div>
    </>
  );
}

function EsysResultBadge({ result }: { result: EsysDetectionResult }) {
  if (result === "NotConfigured") {
    return (
      <Badge variant="muted">No path configured</Badge>
    );
  }
  if ("Detected" in result) {
    return <Badge variant="success">Found at {result.Detected.installPath}</Badge>;
  }
  return <Badge variant="warning">Not found at {result.NotFound.checkedPath}</Badge>;
}

function SshRootResultBadge({ result }: { result: SshRootDetectionResult }) {
  if (result === "NotConfigured") {
    return <Badge variant="muted">No path configured</Badge>;
  }
  if ("Detected" in result) {
    const { toolPath, kind, pythonInterpreter } = result.Detected;
    return (
      <Badge variant="success">
        Found ({kind === "PythonScript" ? `script, via ${pythonInterpreter}` : "executable"}) at{" "}
        {toolPath}
      </Badge>
    );
  }
  if ("PythonNotFound" in result) {
    return (
      <Badge variant="warning">
        Script found at {result.PythonNotFound.toolPath}, but no Python interpreter on PATH
      </Badge>
    );
  }
  return <Badge variant="warning">Not found at {result.NotFound.checkedPath}</Badge>;
}

function MguStoreResultBadge({ result }: { result: MguStoreDetectionResult }) {
  if (result === "NotConfigured") {
    return <Badge variant="muted">No path configured</Badge>;
  }
  if ("Detected" in result) {
    const { toolPath, kind, interpreter } = result.Detected;
    return (
      <Badge variant="success">
        Found ({kind === "NodeScript" ? "Node" : "PowerShell"}, via {interpreter}) at {toolPath}
      </Badge>
    );
  }
  if ("InterpreterNotFound" in result) {
    return (
      <Badge variant="warning">
        Script found at {result.InterpreterNotFound.toolPath}, but no matching interpreter on PATH
      </Badge>
    );
  }
  return <Badge variant="warning">Not found at {result.NotFound.checkedPath}</Badge>;
}
