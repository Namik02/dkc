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

export interface BackupArtefactStatus {
  name: string; // e.g. "Vehicle Order (FA)", "ECU configuration (SVT)", "Coding data (NCD/CAFD)"
  present: boolean;
  verified: boolean;
}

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
