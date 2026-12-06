# DyNamik — Architecture

## Desktop framework decision: Tauri (over Electron)

| Requirement (section 6) | Tauri | Electron |
|---|---|---|
| Windows compatibility | Yes — WebView2 (preinstalled on Win 10/11) | Yes — bundles Chromium |
| Process execution | Rust `std::process::Command`, or `tauri-plugin-shell` with an explicit allow-list of spawnable binaries | Node `child_process`, unrestricted by default |
| Filesystem access | Capability-scoped per window/command in `tauri.conf.json` | Full Node `fs` access unless manually sandboxed |
| Network access | Rust networking crates (`socket2`, `reqwest`, `ssh2`/`russh`) | Node networking, or native modules |
| Security | Smaller attack surface; no bundled Chromium; capability/permission system scopes what each webview can invoke | Larger attack surface; well-documented history of misconfigured `nodeIntegration`/`contextIsolation` issues in other apps |
| Packaging | Single MSI/NSIS installer, ~10-20MB base | Larger bundle (~100MB+) due to bundled Chromium/Node |
| Maintainability | Rust backend is more verbose to write but gives strong typing for the vehicle-safety-critical logic (compatibility checks, backup validation) | JS/TS backend, faster to write, weaker guarantees at the type level for this kind of state machine |

**Decision:** Tauri v2, Rust backend, React + TypeScript frontend.

The deciding factors specific to this project: DyNamik orchestrates
external processes that talk to a physical vehicle and handles SSH private
key material. A capability-scoped IPC boundary (only specific, named Rust
commands are callable from the webview, and only specific filesystem paths
and shell commands are reachable at all) is a meaningfully better security
posture for that than relying on careful discipline inside an Electron
main process. This is a judgment call, not a hard requirement — if the
team later needs a specific Node-only library (e.g. to reuse `mgu-store`'s
own `mgu-install.js` in-process rather than shelling out to it), that is a
reasonable point to revisit.

## Core modules (section 6)

Each module is a separate Rust module under `src-tauri/src/`, with a small,
explicit public interface. None of the BMW-specific logic lives outside
`tool_integration::bmw` / `compatibility::bmw` / `backup` — other
manufacturers plug into the same module interfaces later.

1. **Application Core** (`core/`) — module registry, app state, startup/shutdown.
2. **Vehicle Detection Engine** (`vehicle_detection/`) — manufacturer-agnostic trait (`VehicleScanner`); BMW scanner is real as of Phase 2 (connection + VIN decode), others remain unimplemented placeholders returning `ScanResult::NotSupported`.
3. **Compatibility Engine** (`compatibility/`) — BMW MGU compatibility matrix is implemented (data-driven, from upstream README), see below.
4. **Connection Manager** (`connection/`) — manufacturer-agnostic `ConnectionMethod` trait; BMW ENET detector is real as of Phase 2: real adapter enumeration plus a genuine DoIP (ISO 13400-2) vehicle-identification broadcast (`connection::doip`).
5. **Tool Integration Manager** (`tool_integration/`) — E-Sys detection/launch real as of Phase 3; idrive7-8-ssh-root (`ssh_root`) detection and real subprocess execution (status/enable/persist/close/disable/guarded-flash) real as of Phase 4; mgu-store (`mgu_store`) detection, real preconditions and real install execution (temp-file identity handoff, cleaned up via RAII) real as of Phase 5. All three share one `ToolExecutionResult` shape.
6. **Backup Manager** (`backup/`) — real as of Phase 3: manages a per-VIN directory, copies in customer-exported artefacts, keeps a protected second copy, and verifies file-level integrity (SHA-256 match, non-zero size). Does not and cannot validate E-Sys's proprietary file *formats* — see `backup/mod.rs` module docs.
7. **SSH Manager** (`ssh_manager/`) — real as of Phase 4: imports the upstream tool's generated key into the OS credential store via the `keyring` crate (never generates keys itself), exposes a non-reversible SHA-256 fingerprint for UI status, and does a plain TCP reachability check against the head unit's SSH port.
8. **Installation Manager** (`installation/`) — real as of Phase 6: the 7-stage `UNLOCK MGU STORE` state machine (modeled since Phase 1) now lives in `AppState` and is exposed over IPC (`workflow_current_stage`/`workflow_advance`/`workflow_mark_failed`/`workflow_reset`), driving the BMW page's stepper and gating each stage's panel for real — no stage can be reached before the one before it completes.
9. **Logging and Diagnostics** (`logging/`) — implemented: structured logging via `tracing`, written to a per-session log file, redacting any path that looks like a private key.
10. **Update Manager** (`update_manager/`) — placeholder, no implementation.
11. **Testing Mode** (`testing/`) — added in Phase 8, outside the original 10-module list above: `testing::sim_vehicle` runs a real DoIP (ISO 13400-2) UDP responder plus a plain TCP listener in-process, standing in for a head unit so DyNamik's real Stage 1 detection and SSH reachability checks can be exercised without a car. A distinct `AppState::testing_mode` toggle (mutually exclusive with Simulation Mode) points `connection::bmw::detect_test_target` at it instead of the real adapter-gated broadcast path. See `docs/PROJECT_STATUS.md`'s Phase 8 section for what this does and does not prove.

## BMW compatibility matrix (implemented, data-driven)

Sourced directly from the `idrive7-8-ssh-root` README (see
`docs/THIRD_PARTY_SOURCES.md`). The tool's own `--arch` flag only supports
three architectures, so the compatibility engine's matrix is exactly those
three plus an explicit "not verified" fallback — it does not extrapolate to
other iDrive 7/8 variants:

- `id7` — iDrive 7 (MGU ID7) — **default** arch
- `id8-bdc3` — iDrive 8 with BDC3
- `id8-bcp` — iDrive 8 with BCP

Any vehicle that cannot be matched to one of these three with reasonable
confidence resolves to `CompatibilityStatus::NotVerified`, which the UI
renders as **COMPATIBILITY NOT VERIFIED** and blocks progression past
Stage 1 of the workflow, per section 4.1.

## Data flow for the BMW workflow (once implemented)

```
Frontend (React)
  → invoke("bmw_check_connection")        [Connection Manager]
  → invoke("bmw_identify_vehicle")        [Vehicle Detection Engine]
  → invoke("bmw_check_compatibility")     [Compatibility Engine]
  → invoke("bmw_start_backup")            [Backup Manager + Tool Integration (E-Sys)]
  → invoke("bmw_validate_backup")         [Backup Manager]
  → invoke("bmw_request_flash_consent")   [Installation Manager — blocks on explicit UI consent]
  → invoke("bmw_execute_ssh_root")        [Tool Integration (idrive7-8-ssh-root wrapper)]
  → invoke("bmw_verify_ssh")              [SSH Manager]
  → invoke("bmw_restore_coding")          [Tool Integration (E-Sys) — requires re-confirmation]
  → invoke("bmw_install_mgu_store")       [Tool Integration (mgu-store wrapper)]
  → invoke("bmw_installation_report")     [Installation Manager + Logging]
```

Every `invoke` that can mutate vehicle state checks
`AppState::simulation_mode` first; in simulation mode it returns synthetic
results and never spawns a real subprocess.
