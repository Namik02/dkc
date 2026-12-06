# DyNamik

Commercial desktop application for guided vehicle infotainment coding, software
modification, feature activation and compatible infotainment enhancements
across multiple vehicle manufacturers.

**Status: Phases 1-7 of 7 built, plus Phase 8 (Testing Mode)** (application
foundation, BMW ENET connection, E-Sys detection + backup, SSH-root
wrapper, mgu-store wrapper, complete guided workflow, commercial packaging
groundwork, and — added afterward, outside the original 7-phase brief — a
Testing Mode that exercises DyNamik's real detection code against a local
simulated vehicle, plus a manual ENET Cable Test page for testing against a
real car). See [`docs/PROJECT_STATUS.md`](docs/PROJECT_STATUS.md) for
exactly what is implemented, partially implemented, or a placeholder — in
particular, none of this has been tested against a real vehicle, and
packaging items that need real legal review or a real code-signing
certificate are explicitly flagged as not done. The only manufacturer with
a working module is BMW; Audi/VW/Mercedes-Benz remain "coming soon"
placeholders.

## Why Tauri + React + Rust

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the full reasoning. Short
version: Tauri gives a small, capability-scoped native shell well suited to
an app that spawns external processes (SSH, E-Sys, vendor installers) and
touches the filesystem and network — a materially smaller attack surface
than bundling Chromium + unrestricted Node, which matters for an app that
will ask users to trust it with vehicle-modifying operations. The frontend
is React + TypeScript; the backend is Rust.

## Repository layout

```
dkc/
├── src/                     # React + TypeScript frontend
│   ├── pages/                # Dashboard, Scan Vehicle, manufacturer pages, Settings
│   ├── components/           # Shared UI components
│   ├── state/                 # App state (simulation mode, connection status, etc.)
│   ├── types/                  # Shared TS types mirroring backend IPC payloads
│   └── styles/                  # Dark theme design tokens
├── src-tauri/                # Rust backend
│   └── src/
│       ├── core/                  # Application Core — module registry, app lifecycle
│       ├── vehicle_detection/      # Vehicle Detection Engine (placeholder)
│       ├── compatibility/         # Compatibility Engine (BMW MGU matrix implemented)
│       ├── connection/            # Connection Manager — ENET detection
│       ├── tool_integration/      # Tool Integration Manager — E-Sys, ssh-root, mgu-store wrappers
│       ├── backup/                # Backup Manager — vehicle backup artefact tracking
│       ├── ssh_manager/           # SSH Manager — credential handling
│       ├── installation/          # Installation Manager — guided workflow state machine
│       ├── logging/               # Logging & Diagnostics
│       ├── update_manager/        # Update Manager (placeholder)
│       ├── testing/               # Testing Mode — in-process simulated vehicle (Phase 8)
│       └── db/                    # SQLite schema + data access
├── docs/
│   ├── PROJECT_STATUS.md          # Implemented / partial / placeholder — read this first
│   ├── THIRD_PARTY_SOURCES.md     # Upstream project research (required by section 9/13)
│   ├── THIRD_PARTY_NOTICES.md     # License register
│   ├── EULA.md / EULA.txt         # Draft End User Licence Agreement (unreviewed — see file header)
│   └── licenses/                  # Generated dependency-license scans (Rust + npm)
└── ARCHITECTURE.md
```

## Development setup

Requires Node.js 18+, Rust (stable) and the Tauri CLI prerequisites for
Windows (WebView2, MSVC build tools — see
https://tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev
```

To build a release bundle (produces a Windows `.msi` and NSIS `.exe`
installer, per `src-tauri/tauri.conf.json`'s `bundle.targets`):

```bash
npm run tauri build
```

This requires the Windows-only WiX and NSIS (`makensis`) toolchains that
`tauri build` expects on the host machine — it can only be run on Windows
(or a Windows CI runner), not on Linux/macOS dev machines. `cargo check` /
`cargo test` (Rust) and `npm run build` (`tsc && vite build`, frontend)
can be run anywhere and are what CI/this environment actually verifies; see
`docs/PROJECT_STATUS.md`'s Phase 7 notes for exactly what has and hasn't
been exercised.

The release build is unsigned (no code-signing certificate is configured
yet — see `docs/PROJECT_STATUS.md`), so Windows SmartScreen will warn on
first run until that's addressed.

## Simulation mode

The app ships with a **Simulation Mode** toggle (Settings → Connection
Settings). When enabled, all vehicle-facing operations return synthetic
data and no real ENET/SSH/E-Sys calls are made. The UI displays a
persistent "SIMULATION MODE" badge whenever it is on, and the backend
refuses to execute any real flashing or coding-write command while it is
enabled. This exists so the app can be developed and demoed without a
vehicle, per section 10 of the project brief — never rely on this badge
alone to confirm you're not touching a real car; check the connection
status panel too.

## Testing mode (Phase 8)

Distinct from Simulation Mode. **Testing Mode** (Settings → Connection
Settings, mutually exclusive with Simulation Mode) keeps DyNamik's real
detection and connectivity code running, but points it at a configured
target address instead of a real adapter — normally DyNamik's own
**Simulated vehicle** (Settings → Simulated vehicle), a real DoIP (ISO
13400-2) responder plus a stand-in SSH TCP listener that this app runs
in-process. This is useful for exercising DyNamik's own logic without a
car, but it is **not** a real head unit: it cannot make the real
`idrive7-8-ssh-root`/`mgu-store` tools' own commands succeed, since their
actual internals aren't publicly documented (see
[`docs/PROJECT_STATUS.md`](docs/PROJECT_STATUS.md) for the full
explanation, including why no third-party iDrive 7/8 simulator is
integrated here — none exists publicly).

For testing against a real BMW, use the **ENET Cable Test** page instead.
It always runs the real adapter enumeration and DoIP broadcast — ignoring
both Simulation Mode and Testing Mode — and reports each step
individually, so you can check whether your car's ENET cable is actually
recognized.

## Safety notice (do not remove or weaken)

This application is designed to require explicit, informed consent before
any operation that writes to a vehicle's infotainment system, and to never
re-flash automatically as a troubleshooting step. See
`docs/PROJECT_STATUS.md` and the BMW module's `UNLOCK MGU STORE` workflow
copy for the specific safeguards and why they exist.
