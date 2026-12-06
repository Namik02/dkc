import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import type { AppSettings } from "@/types";

// PLACEHOLDER persistence: Phase 1 keeps settings in localStorage only.
// A real implementation should read/write via a Tauri command backed by
// the Rust `core` module so settings survive reinstalls and aren't
// tamperable from the webview alone. Tracked in docs/PROJECT_STATUS.md.

const STORAGE_KEY = "dynamik.settings.v1";

const defaultSettings: AppSettings = {
  simulationMode: true, // ships ON by default — never default to a real-vehicle-capable state
  esysInstallPath: null,
  theme: "dark",
};

interface AppStateValue {
  settings: AppSettings;
  updateSettings: (patch: Partial<AppSettings>) => void;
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

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);

  const updateSettings = (patch: Partial<AppSettings>) => {
    setSettings((prev) => ({ ...prev, ...patch }));
  };

  return (
    <AppStateContext.Provider value={{ settings, updateSettings }}>
      {children}
    </AppStateContext.Provider>
  );
}

export function useAppState() {
  const ctx = useContext(AppStateContext);
  if (!ctx) throw new Error("useAppState must be used within AppStateProvider");
  return ctx;
}
