import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import type { EnetDiagnosticResult } from "@/types";

type UiState = "idle" | "scanning" | "done" | "error";

function hex(bytes: number[]): string {
  return bytes.map((b) => b.toString(16).padStart(2, "0")).join(":");
}

export function EnetDiagnosticPage() {
  const [uiState, setUiState] = useState<UiState>("idle");
  const [result, setResult] = useState<EnetDiagnosticResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const runDiagnostic = async () => {
    setUiState("scanning");
    setError(null);
    try {
      const diagnostic = await invoke<EnetDiagnosticResult>("enet_diagnostic_scan");
      setResult(diagnostic);
      setUiState("done");
    } catch (e) {
      setError(String(e));
      setUiState("error");
    }
  };

  return (
    <>
      <PageHeader
        title="ENET Cable Test"
        subtitle="For testing against your real car: plug in the ENET cable, turn the ignition on, and run this."
      />

      <div className="card">
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          This always runs DyNamik's real adapter enumeration and DoIP (ISO 13400-2) broadcast —
          it ignores Simulation Mode and Testing Mode entirely, so it's safe to use with either
          toggle in any position. It shows every step DyNamik's own detection code takes, not just
          the final pass/fail <code>bmw_detect_connection</code> returns on the Dashboard.
        </p>

        <button
          className="btn btn-primary"
          onClick={runDiagnostic}
          disabled={uiState === "scanning"}
          type="button"
        >
          {uiState === "scanning" ? "RUNNING…" : "RUN DIAGNOSTIC SCAN"}
        </button>

        {uiState === "error" && (
          <div className="warning-box" style={{ marginTop: 20 }}>
            <strong>Diagnostic failed to run.</strong> {error}
          </div>
        )}

        {uiState === "done" && result && (
          <div style={{ marginTop: 20, display: "flex", flexDirection: "column", gap: 16 }}>
            <div>
              <strong>Step 1 — network adapter enumeration</strong>
              <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, margin: "4px 0" }}>
                Every adapter found carrying a 169.254.x.x link-local address (the range ENET
                comes up on once Windows grants it, per the upstream tool's README).
              </p>
              {result.linkLocalAdapters.length === 0 ? (
                <Badge variant="warning">No link-local (169.254.x.x) adapter found</Badge>
              ) : (
                <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
                  {result.linkLocalAdapters.map((name) => (
                    <Badge key={name} variant="success">
                      {name}
                    </Badge>
                  ))}
                </div>
              )}
            </div>

            <div>
              <strong>Step 2 — DoIP Vehicle Identification broadcast</strong>
              <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, margin: "4px 0" }}>
                Whether the broadcast itself could be sent, independent of whether anything
                answered.
              </p>
              <Badge variant={result.doipRequestSent ? "success" : "danger"}>
                {result.doipRequestSent ? "Broadcast sent" : "Broadcast failed to send"}
              </Badge>
              {result.error && (
                <p style={{ color: "var(--dk-warning)", fontSize: 13, marginTop: 6 }}>
                  {result.error}
                </p>
              )}
            </div>

            <div>
              <strong>Step 3 — Vehicle Announcement responses</strong>
              <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, margin: "4px 0" }}>
                Normally zero (no car responding) or one (your car). More than one usually means
                something else on the network also answered DoIP broadcasts.
              </p>
              {result.announcementsReceived.length === 0 ? (
                <Badge variant="warning">
                  No response — check ignition is on and the car is awake
                </Badge>
              ) : (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  {result.announcementsReceived.map((a, i) => (
                    <div key={i} className="card" style={{ padding: 12 }}>
                      <div>
                        VIN: <strong>{a.vin}</strong>
                      </div>
                      <div style={{ fontSize: 13, color: "var(--dk-text-secondary)" }}>
                        Logical address: 0x{a.logicalAddress.toString(16).padStart(4, "0")}
                        {" · "}EID: {hex(a.eid)}
                        {" · "}GID: {hex(a.gid)}
                        {" · "}Further action required: {a.furtherActionRequired}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}
      </div>
    </>
  );
}
