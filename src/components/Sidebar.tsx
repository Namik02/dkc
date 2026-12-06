import { NavLink } from "react-router-dom";
import { useAppState } from "@/state/AppStateContext";

const APP_VERSION = "0.1.0-dev";

export function Sidebar() {
  const { settings } = useAppState();

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark" />
        <span className="brand-name">DyNamik</span>
      </div>

      <nav className="nav-group">
        <div className="nav-group-label">Overview</div>
        <NavLink to="/" end className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}>
          Dashboard
        </NavLink>
        <NavLink to="/scan" className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}>
          Scan My Vehicle
        </NavLink>
        <NavLink
          to="/enet-diagnostic"
          className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}
        >
          ENET Cable Test
        </NavLink>
      </nav>

      <nav className="nav-group">
        <div className="nav-group-label">Manufacturers</div>
        <NavLink
          to="/manufacturers/bmw"
          className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}
        >
          BMW
        </NavLink>
        <NavLink
          to="/manufacturers/audi"
          className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}
        >
          Audi
        </NavLink>
        <NavLink
          to="/manufacturers/mercedes-benz"
          className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}
        >
          Mercedes-Benz
        </NavLink>
        <NavLink
          to="/manufacturers/volkswagen"
          className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}
        >
          Volkswagen Group
        </NavLink>
      </nav>

      <nav className="nav-group">
        <div className="nav-group-label">System</div>
        <NavLink to="/settings" className={({ isActive }) => `nav-link${isActive ? " active" : ""}`}>
          Settings
        </NavLink>
      </nav>

      {settings.simulationMode && <div className="sim-badge">SIMULATION MODE</div>}
      {settings.testingMode && <div className="sim-badge testing-badge">TESTING MODE</div>}

      <div style={{ padding: "12px 16px 0", color: "var(--dk-text-muted)", fontSize: 11 }}>
        DyNamik v{APP_VERSION}
      </div>
    </aside>
  );
}
