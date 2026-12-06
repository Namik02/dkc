import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import { WorkflowStepper } from "@/components/WorkflowStepper";
import { BackupPanel } from "@/components/BackupPanel";
import { SshRootPanel } from "@/components/SshRootPanel";
import { McuStorePanel } from "@/components/McuStorePanel";
import { useAppState } from "@/state/AppStateContext";
import type { BmwModelReferenceEntry, WorkflowStage } from "@/types";

// The 7 stages from section 5 of the project brief. Only stage 1's
// *display* exists right now — none of the backend calls behind any stage
// are implemented. See docs/PROJECT_STATUS.md.
const stages: WorkflowStage[] = [
  {
    id: "vehicle_identification",
    title: "Vehicle identification",
    description: "Detect ENET connection, identify the vehicle and MGU, check compatibility.",
    state: "available",
  },
  {
    id: "preparation",
    title: "Preparation",
    description: "Confirm parked, stable power, network connection, required software and E-Sys.",
    state: "locked",
  },
  {
    id: "backup",
    title: "Backup",
    description: "Guide E-Sys backup, validate required files, create a protected backup folder.",
    state: "locked",
  },
  {
    id: "ssh_root",
    title: "SSH Root",
    description: "Re-confirm compatibility, obtain explicit consent, execute the SSH-root procedure.",
    state: "locked",
  },
  {
    id: "restore_coding",
    title: "Restore coding",
    description: "Guide E-Sys restoration, validate coding data, require additional confirmation.",
    state: "locked",
  },
  {
    id: "install_mgu_store",
    title: "Install MGU Store",
    description: "Verify SSH access and run the original MGU Store installer.",
    state: "locked",
  },
  {
    id: "completion",
    title: "Completion",
    description: "Installation report: vehicle info, MGU version, SSH status, backup location, log.",
    state: "locked",
  },
];

export function BmwPage() {
  const [modelReference, setModelReference] = useState<BmwModelReferenceEntry[]>([]);
  const { lastScannedVin } = useAppState();

  useEffect(() => {
    invoke<BmwModelReferenceEntry[]>("bmw_model_reference")
      .then(setModelReference)
      .catch(() => setModelReference([]));
  }, []);

  return (
    <>
      <PageHeader title="BMW" />

      <div className="card">
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start" }}>
          <div>
            <h2 style={{ margin: "0 0 4px" }}>Unlock MGU Store</h2>
            <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, maxWidth: 560 }}>
              Enable compatible BMW MGU infotainment systems to use SSH root access and install
              the MGU Store, through one guided workflow. This is not a universal CarPlay or
              feature-entitlement unlocker — it is specifically an MGU SSH-root and MGU Store
              installation workflow for the three architectures the underlying tooling supports.
            </p>
          </div>
          <Badge variant="warning">In development</Badge>
        </div>

        <div className="warning-box" style={{ marginTop: 16, marginBottom: 20 }}>
          <strong>Before this module is usable:</strong> a verified, confirmed-complete backup is
          required before any flash. Flashing can erase coding information, CAFD definitions, and
          may affect Digital Key pairings. DyNamik will never flash automatically, and will never
          repeat a flash as a troubleshooting step — these are hard constraints in the Installation
          Manager, not UI suggestions. See{" "}
          <code style={{ fontFamily: "var(--dk-font-mono)" }}>docs/PROJECT_STATUS.md</code> for
          exactly what is and isn't implemented today.
        </div>

        <h3 style={{ marginBottom: 12 }}>Supported systems</h3>
        <ul style={{ color: "var(--dk-text-secondary)", fontSize: 13, marginTop: 0 }}>
          <li>BMW iDrive 7 MGU</li>
          <li>BMW iDrive 8 MGU with BDC3</li>
          <li>BMW iDrive 8 MGU with BCP</li>
        </ul>
        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5 }}>
          Not every vehicle with iDrive 7 or iDrive 8 is assumed compatible — compatibility is
          checked per vehicle and, if it cannot be confirmed, the workflow displays{" "}
          <strong>COMPATIBILITY NOT VERIFIED</strong> and will not proceed.
        </p>

        <h3 style={{ marginTop: 24, marginBottom: 12 }}>UNLOCK MGU STORE — workflow</h3>
        <WorkflowStepper stages={stages} />

        <button className="btn btn-primary" disabled style={{ marginTop: 20 }}>
          Begin Workflow (requires vehicle connection)
        </button>
      </div>

      {lastScannedVin ? (
        <>
          <BackupPanel vin={lastScannedVin} />
          <SshRootPanel vin={lastScannedVin} />
          <McuStorePanel vin={lastScannedVin} />
        </>
      ) : (
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Backup</h3>
          <p className="empty-state">
            Scan your vehicle first (Scan My Vehicle) — the backup folder is keyed to its VIN.
          </p>
        </div>
      )}

      <div className="card">
        <h3 style={{ marginTop: 0 }}>Known model reference (informational only)</h3>
        <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
          This is a deliberately small, hand-verified reference list — not an automatic
          compatibility grant. Every BMW model not listed here is simply not catalogued yet; that
          is not the same as "incompatible". A real compatibility check still requires confirming
          the actual infotainment generation on your specific vehicle.
        </p>
        {modelReference.length === 0 && (
          <p className="empty-state">Loading reference data…</p>
        )}
        {modelReference.map((entry) => (
          <div
            key={entry.modelName}
            style={{ borderTop: "1px solid var(--dk-border)", paddingTop: 14, marginTop: 14 }}
          >
            <div style={{ display: "flex", gap: 8, alignItems: "baseline" }}>
              <strong>{entry.modelName}</strong>
              <span style={{ color: "var(--dk-text-muted)", fontSize: 12 }}>
                ({entry.chassisCodes.join(" / ")})
              </span>
            </div>
            <p style={{ color: "var(--dk-text-secondary)", fontSize: 13, margin: "6px 0" }}>
              {entry.notes}
            </p>
            <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, margin: 0 }}>
              {entry.infotainmentNote}
            </p>
          </div>
        ))}
        <p style={{ color: "var(--dk-text-muted)", fontSize: 12, marginTop: 14 }}>
          5 Series, X3, X5, 7 Series and other BMW models: not catalogued yet.
        </p>
      </div>
    </>
  );
}
