import { useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";

type ScanState = "idle" | "scanning" | "done";

// PLACEHOLDER: no real scanning backend exists yet (Phase 2 for BMW; other
// manufacturers later still). This page implements the interface and UI
// flow section 3 asks for, wired to a fake delay instead of a real
// Tauri command, so the eventual backend integration is a drop-in swap.
export function ScanVehicle() {
  const [state, setState] = useState<ScanState>("idle");

  const runScan = () => {
    setState("scanning");
    // Placeholder timer standing in for invoke("scan_vehicle").
    setTimeout(() => setState("done"), 1500);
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
          vehicle's manufacturer, model, production year, head unit, infotainment generation,
          hardware and firmware version. Nothing is scanned until you press the button below.
        </p>

        <button className="btn btn-primary" onClick={runScan} disabled={state === "scanning"}>
          {state === "scanning" ? "SCANNING…" : "SCAN MY VEHICLE"}
        </button>

        {state === "done" && (
          <div style={{ marginTop: 20 }}>
            <div className="warning-box">
              <strong>Vehicle identification is not yet implemented.</strong> This is placeholder
              output — no real diagnostic interface was queried. BMW identification is the first
              manufacturer planned (Phase 2); other manufacturers remain architecture-only.
            </div>
            <div style={{ marginTop: 16, display: "flex", gap: 10 }}>
              <Badge variant="muted">Manufacturer: not detected</Badge>
              <Badge variant="muted">Head unit: not detected</Badge>
              <Badge variant="muted">Compatibility: not verified</Badge>
            </div>
          </div>
        )}
      </div>
    </>
  );
}
