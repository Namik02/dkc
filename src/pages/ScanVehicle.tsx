import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import { useAppState } from "@/state/AppStateContext";
import type { ScanResult } from "@/types";

type UiState = "idle" | "scanning" | "done" | "error";

export function ScanVehicle() {
  const { settings, setLastScannedVin } = useAppState();
  const [uiState, setUiState] = useState<UiState>("idle");
  const [result, setResult] = useState<ScanResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const runScan = async () => {
    setUiState("scanning");
    setError(null);
    try {
      // Real backend call as of Phase 2 — BMW only. Other manufacturers'
      // scanners exist but always resolve to NotSupported (see
      // src-tauri/src/vehicle_detection/mod.rs).
      const scanResult = await invoke<ScanResult>("bmw_scan_vehicle");
      setResult(scanResult);
      setUiState("done");
      if ("Identified" in scanResult && scanResult.Identified.vin) {
        setLastScannedVin(scanResult.Identified.vin);
      }
    } catch (e) {
      setError(String(e));
      setUiState("error");
    }
  };

  return (
    <>
      <PageHeader
        title="Scan My Vehicle"
        subtitle="Identify your vehicle to see which DyNamik modifications are compatible."
      />

      <div className="card">
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          Scanning looks for a connected diagnostic interface and attempts to identify your
          vehicle over a standard DoIP (ISO 13400-2) discovery broadcast. Nothing is scanned
          until you press the button below. Currently only BMW is implemented — other
          manufacturers will report "not supported yet."
        </p>

        <button className="btn btn-primary" onClick={runScan} disabled={uiState === "scanning"}>
          {uiState === "scanning" ? "SCANNING…" : "SCAN MY VEHICLE"}
        </button>

        {settings.simulationMode && (
          <p style={{ color: "var(--dk-sim)", fontSize: 12, marginTop: 10 }}>
            Simulation Mode is on — this will return a synthetic result, not a real scan.
          </p>
        )}

        {uiState === "error" && (
          <div className="warning-box" style={{ marginTop: 20 }}>
            <strong>Scan failed to run.</strong> {error}
          </div>
        )}

        {uiState === "done" && result && <ScanResultView result={result} />}
      </div>
    </>
  );
}

function ScanResultView({ result }: { result: ScanResult }) {
  if ("Identified" in result) {
    const v = result.Identified;
    return (
      <div style={{ marginTop: 20 }}>
        <div style={{ display: "flex", gap: 10, flexWrap: "wrap", marginBottom: 12 }}>
          <Badge variant="success">Manufacturer: {v.manufacturer}</Badge>
          <Badge variant="muted">VIN: {v.vin ?? "unknown"}</Badge>
          <Badge variant="warning">Infotainment generation: not yet confirmed</Badge>
        </div>
        <div className="warning-box">
          <strong>Head unit identification is partial.</strong> DyNamik confirmed a vehicle is
          connected and read its VIN over DoIP (a standard diagnostic discovery protocol), but
          confirming the exact MGU/infotainment generation requires the SSH-root tool's
          read-only <code style={{ fontFamily: "var(--dk-font-mono)" }}>status</code> check,
          which is not implemented yet (Phase 4). Compatibility will show{" "}
          <strong>COMPATIBILITY NOT VERIFIED</strong> until then.
        </div>
      </div>
    );
  }

  if ("NotSupported" in result) {
    return (
      <div className="warning-box" style={{ marginTop: 20 }}>
        <strong>{result.NotSupported.manufacturer} is not supported yet.</strong> Only BMW
        scanning is implemented so far.
      </div>
    );
  }

  return (
    <div className="warning-box" style={{ marginTop: 20 }}>
      <strong>No vehicle found.</strong> {result.Failed.reason}
    </div>
  );
}
