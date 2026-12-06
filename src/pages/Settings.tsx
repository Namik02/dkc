import { useAppState } from "@/state/AppStateContext";
import { PageHeader } from "@/components/PageHeader";

const APP_VERSION = "0.1.0-dev";

export function SettingsPage() {
  const { settings, updateSettings } = useAppState();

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
            onChange={(e) => updateSettings({ simulationMode: e.target.checked })}
          />
        </div>
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Tool locations</h3>
        <div className="form-row">
          <label>E-Sys installation path</label>
          <input
            type="text"
            placeholder="Not set — E-Sys detection is not implemented yet"
            value={settings.esysInstallPath ?? ""}
            onChange={(e) => updateSettings({ esysInstallPath: e.target.value || null })}
          />
        </div>
        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, margin: 0 }}>
          This stores a path only — DyNamik does not yet validate that E-Sys exists there or
          launch it. See docs/PROJECT_STATUS.md.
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
          proprietary software (E-Sys). See <code>docs/THIRD_PARTY_NOTICES.md</code> in the
          project repository for the full register, and{" "}
          <code>docs/THIRD_PARTY_SOURCES.md</code> for the upstream research behind it.
        </p>
      </div>
    </>
  );
}
