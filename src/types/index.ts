// Shared frontend types. These mirror the Rust backend's serde-serialized
// IPC payloads (see src-tauri/src/*/mod.rs for the authoritative source).
// Kept here as placeholders where the backend doesn't emit real data yet —
// each such type is annotated below.

export type Manufacturer = "bmw" | "audi" | "mercedes-benz" | "volkswagen";

export type CompatibilityStatus =
  | "compatible"
  | "not_verified"
  | "known_incompatible";

export interface CompatibilityResult {
  status: CompatibilityStatus;
  architecture: "id7" | "id8-bdc3" | "id8-bcp" | null;
  reason: string;
}

export type ConnectionState =
  | "disconnected"
  | "detecting"
  | "candidate_found" // an adapter looks ENET-like but communication isn't verified yet
  | "verified"
  | "failed";

export interface ConnectionStatus {
  state: ConnectionState;
  adapterName: string | null;
  detail: string;
  vin: string | null;
}

// Real as of Phase 2 for BMW's connection + VIN-decode path; model,
// hardware and firmware version are still honestly null — see
// src-tauri/src/vehicle_detection/mod.rs for why.
export interface VehicleIdentity {
  manufacturer: Manufacturer;
  model: string | null;
  productionYear: number | null;
  vin: string | null;
  headUnit: string | null;
  infotainmentGeneration: string | null;
  hardwareVersion: string | null;
  firmwareVersion: string | null;
}

// Rust enum ScanResult is serialized by serde as internally-tagged-ish
// variants; with default serde(untagged-like) enum serialization these
// arrive as { Identified: {...} } | { NotSupported: {...} } | { Failed: {...} }.
export type ScanResult =
  | { Identified: VehicleIdentity }
  | { NotSupported: { manufacturer: string } }
  | { Failed: { reason: string } };

export interface BmwModelReferenceEntry {
  modelName: string;
  chassisCodes: string[];
  notes: string;
  infotainmentNote: string;
}

export type WorkflowStageId =
  | "vehicle_identification"
  | "preparation"
  | "backup"
  | "ssh_root"
  | "restore_coding"
  | "install_mgu_store"
  | "completion";

export type WorkflowStageState = "locked" | "available" | "in_progress" | "complete" | "failed";

export interface WorkflowStage {
  id: WorkflowStageId;
  title: string;
  description: string;
  state: WorkflowStageState;
}

// Matches src-tauri/src/backup/mod.rs BackupArtefactKind — the exact
// snake_case strings its #[serde(rename_all = "snake_case")] produces.
export type BackupArtefactKind = "vehicle_order_fa" | "ecu_configuration_svt" | "coding_data_ncd_cafd";

export const BACKUP_ARTEFACT_KINDS: { kind: BackupArtefactKind; label: string }[] = [
  { kind: "vehicle_order_fa", label: "Vehicle Order (FA)" },
  { kind: "ecu_configuration_svt", label: "ECU configuration (SVT)" },
  { kind: "coding_data_ncd_cafd", label: "Coding data (NCD/CAFD)" },
];

// Real as of Phase 3 — file-level integrity only (presence, non-zero
// size, checksum match between primary and protected copy), not a claim
// about the BMW-data correctness of the file's contents.
export interface BackupArtefactStatus {
  kindName: string;
  present: boolean;
  verified: boolean;
  sha256: string | null;
  sizeBytes: number | null;
}

export interface BackupManifest {
  vehicleVin: string;
  directory: string;
  artefacts: BackupArtefactStatus[];
  hasUntouchedCopy: boolean;
}

// Matches src-tauri/src/tool_integration/esys.rs EsysDetectionResult.
export type EsysDetectionResult =
  | "NotConfigured"
  | { NotFound: { checkedPath: string } }
  | { Detected: { installPath: string } };

export interface AppSettings {
  simulationMode: boolean;
  esysInstallPath: string | null;
  theme: "dark"; // dark is the only supported theme in Phase 1
}

export interface InstallationLogEntry {
  timestamp: string;
  stage: WorkflowStageId | "general";
  level: "info" | "warning" | "error";
  message: string;
}
