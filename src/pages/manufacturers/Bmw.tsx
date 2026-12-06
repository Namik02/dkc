import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/Badge";
import { WorkflowStepper } from "@/components/WorkflowStepper";
import { BackupPanel } from "@/components/BackupPanel";
import { PreparationPanel } from "@/components/PreparationPanel";
import { SshRootPanel } from "@/components/SshRootPanel";
import { RestoreCodingPanel } from "@/components/RestoreCodingPanel";
import { McuStorePanel } from "@/components/McuStorePanel";
import { CompletionPanel } from "@/components/CompletionPanel";
import { useAppState } from "@/state/AppStateContext";
import {
  WORKFLOW_STAGE_ORDER,
  type BmwModelReferenceEntry,
  type CompatibilityResult,
  type WorkflowStage,
  type WorkflowStageId,
} from "@/types";

// The 7 stages from section 5 of the project brief. Real as of Phase 6:
// `state` below is computed from the backend's own WorkflowSession
// (src-tauri/src/installation/mod.rs) rather than hardcoded — the stepper
// shows where the guided session actually is, not a fixed mockup.
const STAGE_INFO: Record<WorkflowStageId, { title: string; description: string }> = {
  vehicle_identification: {
    title: "Vehicle identification",
    description: "Detect ENET connection, identify the vehicle and MGU, check compatibility.",
  },
  preparation: {
    title: "Preparation",
    description: "Confirm parked, stable power, network connection, required software and E-Sys.",
  },
  backup: {
    title: "Backup",
    description: "Guide E-Sys backup, validate required files, create a protected backup folder.",
  },
  ssh_root: {
    title: "SSH Root",
    description: "Re-confirm compatibility, obtain explicit consent, execute the SSH-root procedure.",
  },
  restore_coding: {
    title: "Restore coding",
    description: "Guide E-Sys restoration, validate coding data, require additional confirmation.",
  },
  install_mgu_store: {
    title: "Install MGU Store",
    description: "Verify SSH access and run the original MGU Store installer.",
  },
  completion: {
    title: "Completion",
    description: "Installation report: vehicle info, MGU version, SSH status, backup location, log.",
  },
};

export function BmwPage() {
  const [modelReference, setModelReference] = useState<BmwModelReferenceEntry[]>([]);
  const { lastScannedVin, setLastScannedVin } = useAppState();

  const [currentStage, setCurrentStage] = useState<WorkflowStageId>("vehicle_identification");
  const [failed, setFailed] = useState(false);
  const [compatibility, setCompatibility] = useState<CompatibilityResult | null>(null);
  const autoAdvancedRef = useRef(false);

  const refreshWorkflow = useCallback(async () => {
    const [stage, isFailed] = await Promise.all([
      invoke<WorkflowStageId>("workflow_current_stage"),
      invoke<boolean>("workflow_is_failed"),
    ]);
    setCurrentStage(stage);
    setFailed(isFailed);
  }, []);

  useEffect(() => {
    invoke<BmwModelReferenceEntry[]>("bmw_model_reference")
      .then(setModelReference)
      .catch(() => setModelReference([]));
    refreshWorkflow();
  }, [refreshWorkflow]);

  // Stage 1 completes as soon as a vehicle is identified — the real
  // signal already produced by the Scan page. Guarded so it only fires
  // once per scan rather than on every re-render.
  useEffect(() => {
    if (lastScannedVin && currentStage === "vehicle_identification" && !failed && !autoAdvancedRef.current) {
      autoAdvancedRef.current = true;
      invoke("workflow_advance").then(refreshWorkflow);
    }
    if (!lastScannedVin) {
      autoAdvancedRef.current = false;
    }
  }, [lastScannedVin, currentStage, failed, refreshWorkflow]);

  const currentIndex = WORKFLOW_STAGE_ORDER.indexOf(currentStage);

  const stages: WorkflowStage[] = WORKFLOW_STAGE_ORDER.map((id, i) => ({
    id,
    ...STAGE_INFO[id],
    state: failed && i === currentIndex ? "failed" : i < currentIndex ? "complete" : i === currentIndex ? "available" : "locked",
  }));

  const resetSession = async () => {
    await invoke("workflow_reset");
    setCompatibility(null);
    setLastScannedVin(null);
    autoAdvancedRef.current = false;
    await refreshWorkflow();
  };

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

        {failed && (
          <div className="warning-box" style={{ marginTop: 16 }}>
            <strong>This guided session ended in failure</strong> at {STAGE_INFO[currentStage].title}.
            Per section 4.5/4.7, DyNamik does not silently retry — start a new session from the
            Completion panel once you've addressed the cause, or re-scan the vehicle.
          </div>
        )}
      </div>

      {lastScannedVin ? (
        <>
          {currentIndex >= WORKFLOW_STAGE_ORDER.indexOf("preparation") && (
            <PreparationPanel currentStage={currentStage} onAdvance={refreshWorkflow} />
          )}
          {currentIndex >= WORKFLOW_STAGE_ORDER.indexOf("backup") && (
            <BackupPanel vin={lastScannedVin} currentStage={currentStage} onAdvance={refreshWorkflow} />
          )}
          {currentIndex >= WORKFLOW_STAGE_ORDER.indexOf("ssh_root") && (
            <SshRootPanel
              vin={lastScannedVin}
              currentStage={currentStage}
              onAdvance={refreshWorkflow}
              compatibility={compatibility}
              onCompatibilityConfirmed={setCompatibility}
            />
          )}
          {currentIndex >= WORKFLOW_STAGE_ORDER.indexOf("restore_coding") && (
            <RestoreCodingPanel vin={lastScannedVin} currentStage={currentStage} onAdvance={refreshWorkflow} />
          )}
          {currentIndex >= WORKFLOW_STAGE_ORDER.indexOf("install_mgu_store") && (
            <McuStorePanel
              vin={lastScannedVin}
              currentStage={currentStage}
              onAdvance={refreshWorkflow}
              compatibility={compatibility}
            />
          )}
          {currentStage === "completion" && (
            <CompletionPanel
              vin={lastScannedVin}
              architecture={compatibility?.architecture ?? ""}
              compatibilityStatus={compatibility?.status ?? null}
              onReset={resetSession}
            />
          )}
        </>
      ) : (
        <div className="card">
          <h3 style={{ marginTop: 0 }}>Guided workflow</h3>
          <p className="empty-state">
            Scan your vehicle first (Scan My Vehicle) — the workflow and backup folder are both
            keyed to its VIN.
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
