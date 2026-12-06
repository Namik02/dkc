import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppSettings } from "@/types";

// PLACEHOLDER persistence: Phase 1 keeps settings in localStorage only.
// A real implementation should read/write via a Tauri command backed by
// the Rust `core` module so settings survive reinstalls and aren't
// tamperable from the webview alone. Tracked in docs/PROJECT_STATUS.md.

const STORAGE_KEY = "dynamik.settings.v1";

const defaultSettings: AppSettings = {
  simulationMode: true, // ships ON by default — never default to a real-vehicle-capable state
  testingMode: false,
  testingTargetIp: null,
  esysInstallPath: null,
  sshRootToolPath: null,
  mguStoreInstallerPath: null,
  theme: "dark",
};

interface AppStateValue {
  settings: AppSettings;
  updateSettings: (patch: Partial<AppSettings>) => void;
  /** VIN from the most recent successful scan, in-memory only (not
   * persisted) — used to key the Backup panel to a vehicle without
   * requiring a standing "current vehicle" concept yet. */
  lastScannedVin: string | null;
  setLastScannedVin: (vin: string | null) => void;
}

const AppStateContext = createContext<AppStateValue | null>(null);

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return defaultSettings;
    return { ...defaultSettings, ...JSON.parse(raw) };
  } catch {
    return defaultSettings;
  }
}

export function AppStateProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<AppSettings>(loadSettings);
  const [lastScannedVin, setLastScannedVin] = useState<string | null>(null);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);

  // The backend's AppState (Rust) is a *separate* copy of
  // simulationMode/testingMode from the one persisted here in
  // localStorage, and it always starts fresh (simulation mode on,
  // testing mode off) on every app launch — see core::AppState::new.
  // Every command that behaves differently in Simulation/Testing Mode
  // reads the backend's copy, not this one, so it has to be pushed
  // across on every app start, not just when the user flips a toggle.
  useEffect(() => {
    invoke("set_simulation_mode", { enabled: settings.simulationMode }).catch(() => {});
    if (settings.testingMode) {
      invoke("set_testing_target_ip", { ip: settings.testingTargetIp }).catch(() => {});
      invoke("set_testing_mode", { enabled: true }).catch(() => {});
    }
    // Intentionally once on mount only — per-toggle changes are synced
    // by updateSettings below instead of by watching `settings` here,
    // so a page re-render doesn't re-send these on every patch.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const updateSettings = (patch: Partial<AppSettings>) => {
    setSettings((prev) => ({ ...prev, ...patch }));

    if ("simulationMode" in patch) {
      invoke("set_simulation_mode", { enabled: patch.simulationMode }).catch(() => {});
    }
    if ("testingMode" in patch) {
      invoke("set_testing_mode", { enabled: patch.testingMode }).catch(() => {});
    }
    if ("testingTargetIp" in patch) {
      invoke("set_testing_target_ip", { ip: patch.testingTargetIp }).catch(() => {});
    }
  };

  return (
    <AppStateContext.Provider
      value={{ settings, updateSettings, lastScannedVin, setLastScannedVin }}
    >
      {children}
    </AppStateContext.Provider>
  );
}

export function useAppState() {
  const ctx = useContext(AppStateContext);
  if (!ctx) throw new Error("useAppState must be used within AppStateProvider");
  return ctx;
}
