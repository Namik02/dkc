import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useAppState } from "@/state/AppStateContext";
import { Badge } from "@/components/Badge";
import type { ConnectionStatus, EsysDetectionResult, WorkflowStageId } from "@/types";

/** Stage 2 — Preparation. Two of the four checks section 4.2/5 calls for
 * are genuinely verifiable by software (ENET connection, E-Sys present);
 * "parked" and "stable power" are physical facts about the car DyNamik
 * has no sensor for, so those stay honest self-reported confirmations
 * rather than something faked as an automatic check. */
export function PreparationPanel({
  currentStage,
  onAdvance,
}: {
  currentStage: WorkflowStageId;
  onAdvance: () => void;
}) {
  const { settings } = useAppState();
  const [connection, setConnection] = useState<ConnectionStatus | null>(null);
  const [checkingConnection, setCheckingConnection] = useState(false);
  const [esysResult, setEsysResult] = useState<EsysDetectionResult | null>(null);
  const [checkingEsys, setCheckingEsys] = useState(false);
  const [parkedConfirmed, setParkedConfirmed] = useState(false);
  const [stablePowerConfirmed, setStablePowerConfirmed] = useState(false);
  const [confirming, setConfirming] = useState(false);

  const checkConnection = async () => {
    setCheckingConnection(true);
    try {
      setConnection(await invoke<ConnectionStatus>("bmw_detect_connection"));
    } finally {
      setCheckingConnection(false);
    }
  };

  const checkEsys = async () => {
    setCheckingEsys(true);
    try {
      await invoke("set_esys_install_path", { path: settings.esysInstallPath });
      setEsysResult(await invoke<EsysDetectionResult>("esys_detect"));
    } finally {
      setCheckingEsys(false);
    }
  };

  const connectionOk = connection?.state === "verified";
  const esysOk = esysResult !== null && esysResult !== "NotConfigured" && "Detected" in esysResult;
  const canConfirm =
    currentStage === "preparation" && connectionOk && esysOk && parkedConfirmed && stablePowerConfirmed;

  const confirmPreparation = async () => {
    setConfirming(true);
    try {
      await invoke("workflow_advance");
      onAdvance();
    } finally {
      setConfirming(false);
    }
  };

  return (
    <div className="card">
      <h3 style={{ marginTop: 0 }}>Preparation</h3>
      <p style={{ color: "var(--dk-text-secondary)", fontSize: 13 }}>
        Confirm the vehicle and your setup are ready before anything else runs.
      </p>

      <div className="toggle-row">
        <div className="toggle-row-text">
          <strong>ENET connection</strong>
          <span>Real check — same detector used on the Scan page.</span>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          {connection && (
            <Badge variant={connectionOk ? "success" : "warning"}>{connection.state}</Badge>
          )}
          <button className="btn btn-secondary" onClick={checkConnection} disabled={checkingConnection} type="button">
            {checkingConnection ? "Checking…" : "Check"}
          </button>
        </div>
      </div>

      <div className="toggle-row">
        <div className="toggle-row-text">
          <strong>E-Sys available</strong>
          <span>Real check — same detector used in Settings.</span>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          {esysResult && <Badge variant={esysOk ? "success" : "warning"}>{esysOk ? "Detected" : "Not found"}</Badge>}
          <button className="btn btn-secondary" onClick={checkEsys} disabled={checkingEsys} type="button">
            {checkingEsys ? "Checking…" : "Check"}
          </button>
        </div>
      </div>

      <label className="toggle-row" style={{ cursor: "pointer" }}>
        <div className="toggle-row-text">
          <strong>Vehicle is parked</strong>
          <span>Self-confirmed — DyNamik has no way to verify this.</span>
        </div>
        <input type="checkbox" checked={parkedConfirmed} onChange={(e) => setParkedConfirmed(e.target.checked)} />
      </label>

      <label className="toggle-row" style={{ cursor: "pointer" }}>
        <div className="toggle-row-text">
          <strong>Stable power (engine running or charger connected)</strong>
          <span>Self-confirmed — DyNamik has no way to verify this.</span>
        </div>
        <input
          type="checkbox"
          checked={stablePowerConfirmed}
          onChange={(e) => setStablePowerConfirmed(e.target.checked)}
        />
      </label>

      <button
        className="btn btn-primary"
        style={{ marginTop: 14 }}
        disabled={!canConfirm || confirming}
        onClick={confirmPreparation}
        type="button"
      >
        {confirming ? "Confirming…" : "Confirm preparation complete"}
      </button>
    </div>
  );
}
