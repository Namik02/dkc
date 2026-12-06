import { useNavigate } from "react-router-dom";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import { useAppState } from "@/state/AppStateContext";

const APP_VERSION = "0.1.0-dev";

export function Dashboard() {
  const navigate = useNavigate();
  const { settings } = useAppState();

  return (
    <>
      <PageHeader
        title="Dashboard"
        subtitle="Vehicle infotainment coding, software modification and feature activation."
      />

      <div className="grid-2">
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Scan My Vehicle</h3>
          <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
            Identify your vehicle's manufacturer, head unit and software version to see which
            DyNamik modifications apply. Scanning only runs when you start it.
          </p>
          <button className="btn btn-primary" onClick={() => navigate("/scan")}>
            SCAN MY VEHICLE
          </button>
        </div>

        <div className="card">
          <h3 style={{ marginTop: 0 }}>Connection status</h3>
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <Badge variant="muted">No vehicle connected</Badge>
          </div>
          <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, marginBottom: 0 }}>
            {settings.simulationMode
              ? "Simulation Mode is on — connection checks will return synthetic results."
              : "Connect an ENET cable and run a scan to detect your vehicle."}
          </p>
        </div>
      </div>

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Recently connected vehicles</h3>
        <div className="empty-state">No vehicles connected yet.</div>
      </div>

      <div className="grid-2">
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Available modifications</h3>
          <div style={{ display: "flex", justifyContent: "space-between", padding: "8px 0" }}>
            <span>BMW — Unlock MGU Store</span>
            <Badge variant="warning">In development</Badge>
          </div>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              padding: "8px 0",
              color: "var(--dk-text-muted)",
            }}
          >
            <span>Audi, Mercedes-Benz, Volkswagen modifications</span>
            <Badge variant="muted">Coming soon</Badge>
          </div>
        </div>

        <div className="card">
          <h3 style={{ marginTop: 0 }}>Installation history</h3>
          <div className="empty-state">No installations recorded yet.</div>
        </div>
      </div>

      <div className="card" style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <div>
          <strong>Notifications</strong>
          <p style={{ margin: "4px 0 0", color: "var(--dk-text-secondary)", fontSize: 13 }}>
            No warnings. BMW MGU SSH-root and MGU Store installation is still under active
            development — see Settings → About DyNamik → Licence Information for current status.
          </p>
        </div>
        <span style={{ color: "var(--dk-text-muted)", fontSize: 12 }}>DyNamik v{APP_VERSION}</span>
      </div>
    </>
  );
}
