import { HashRouter, Routes, Route } from "react-router-dom";
import { AppStateProvider } from "@/state/AppStateContext";
import { Sidebar } from "@/components/Sidebar";
import { Dashboard } from "@/pages/Dashboard";
import { ScanVehicle } from "@/pages/ScanVehicle";
import { EnetDiagnosticPage } from "@/pages/EnetDiagnostic";
import { BmwPage } from "@/pages/manufacturers/Bmw";
import { ComingSoonPage } from "@/pages/manufacturers/ComingSoon";
import { SettingsPage } from "@/pages/Settings";

export default function App() {
  return (
    <AppStateProvider>
      <HashRouter>
        <div className="app-shell">
          <Sidebar />
          <main className="main">
            <Routes>
              <Route path="/" element={<Dashboard />} />
              <Route path="/scan" element={<ScanVehicle />} />
              <Route path="/enet-diagnostic" element={<EnetDiagnosticPage />} />
              <Route path="/manufacturers/bmw" element={<BmwPage />} />
              <Route
                path="/manufacturers/audi"
                element={
                  <ComingSoonPage
                    manufacturer="Audi"
                    teaser="Waze on Virtual Cockpit, CarPlay enhancements, MIB2 modifications"
                  />
                }
              />
              <Route
                path="/manufacturers/mercedes-benz"
                element={
                  <ComingSoonPage
                    manufacturer="Mercedes-Benz"
                    teaser="MBUX Smartphone Integration, CarPlay configuration"
                  />
                }
              />
              <Route
                path="/manufacturers/volkswagen"
                element={
                  <ComingSoonPage
                    manufacturer="Volkswagen Group"
                    teaser="App-Connect activation research, MIB2 modifications"
                  />
                }
              />
              <Route path="/settings" element={<SettingsPage />} />
            </Routes>
          </main>
        </div>
      </HashRouter>
    </AppStateProvider>
  );
}
