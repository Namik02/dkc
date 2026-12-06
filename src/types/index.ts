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

// Matches src-tauri/src/installation/mod.rs Stage::ORDER exactly — the
// backend enforces this same order in WorkflowSession; this is the
// mirror used to compute each stage's displayed state.
export const WORKFLOW_STAGE_ORDER: WorkflowStageId[] = [
  "vehicle_identification",
  "preparation",
  "backup",
  "ssh_root",
  "restore_coding",
  "install_mgu_store",
  "completion",
];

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
  testingMode: boolean;
  testingTargetIp: string | null;
  esysInstallPath: string | null;
  sshRootToolPath: string | null;
  mguStoreInstallerPath: string | null;
  theme: "dark"; // dark is the only supported theme in Phase 1
}

// Matches src-tauri/src/testing/sim_vehicle.rs. Testing Mode is
// distinct from Simulation Mode — see that module's doc comment.
export interface SimVehicleConfig {
  bindIp: string;
  vin: string;
  sshPort: number;
}

export interface SimVehicleStatus {
  running: boolean;
  config: SimVehicleConfig | null;
  doipPort: number | null;
  error: string | null;
}

// Matches src-tauri/src/connection/doip.rs VehicleAnnouncement.
export interface VehicleAnnouncement {
  vin: string;
  logicalAddress: number;
  eid: number[];
  gid: number[];
  furtherActionRequired: number;
}

// Matches src-tauri/src/commands.rs EnetDiagnosticResult — the manual,
// always-real diagnostic used to test an actual ENET cable against an
// actual car, regardless of Simulation/Testing Mode.
export interface EnetDiagnosticResult {
  linkLocalAdapters: string[];
  doipRequestSent: boolean;
  announcementsReceived: VehicleAnnouncement[];
  error: string | null;
}

// Matches src-tauri/src/compatibility/mod.rs BmwArchitecture.
export type BmwArchitecture = "id7" | "id8-bdc3" | "id8-bcp";

export const BMW_ARCHITECTURES: { value: BmwArchitecture; label: string }[] = [
  { value: "id7", label: "iDrive 7 MGU" },
  { value: "id8-bdc3", label: "iDrive 8 MGU (BDC3)" },
  { value: "id8-bcp", label: "iDrive 8 MGU (BCP)" },
];

// Matches src-tauri/src/tool_integration/ssh_root.rs SshRootDetectionResult.
export type SshRootToolKind = "Executable" | "PythonScript";

export type SshRootDetectionResult =
  | "NotConfigured"
  | { NotFound: { checkedPath: string } }
  | { Detected: { toolPath: string; kind: SshRootToolKind; pythonInterpreter: string | null } }
  | { PythonNotFound: { toolPath: string } };

// Matches src-tauri/src/tool_integration/ssh_root.rs SshRootExecutionResult.
// stdout/stderr are the tool's raw, unparsed output — DyNamik doesn't
// attempt to extract structured fields (e.g. architecture) from `status`
// output, since the upstream README doesn't document a stable format.
export interface SshRootExecutionResult {
  stdout: string;
  stderr: string;
  exitCode: number | null;
  success: boolean;
}

// Matches src-tauri/src/ssh_manager/mod.rs KeyStatus. `fingerprint` is a
// SHA-256 over the stored key file — never the key material itself.
export type KeyStatus = "NotProvisioned" | { Provisioned: { fingerprint: string } };

// Matches src-tauri/src/tool_integration/mod.rs ToolExecutionResult —
// shared shape for both the SSH-root and mgu-store subprocess results.
export type ToolExecutionResult = SshRootExecutionResult;

// Matches src-tauri/src/tool_integration/mgu_store.rs.
export type MguStoreToolKind = "PowerShellScript" | "NodeScript";

export type MguStoreDetectionResult =
  | "NotConfigured"
  | { NotFound: { checkedPath: string } }
  | { InterpreterNotFound: { toolPath: string; kind: MguStoreToolKind } }
  | { Detected: { toolPath: string; kind: MguStoreToolKind; interpreter: string } };

export type MguStorePrecondition =
  | "SshRootNotVerified"
  | "SshIdentityMissing"
  | "HeadUnitUnreachable"
  | "Ready";

export interface InstallationLogEntry {
  timestamp: string;
  stage: WorkflowStageId | "general";
  level: "info" | "warning" | "error";
  message: string;
}
