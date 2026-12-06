# DyNamik

Commercial desktop application for guided vehicle infotainment coding, software
modification, feature activation and compatible infotainment enhancements
across multiple vehicle manufacturers.

**Phase 1 status:** application foundation only. See
[`docs/PROJECT_STATUS.md`](docs/PROJECT_STATUS.md) for exactly what is
implemented, partially implemented, or a placeholder. The only manufacturer
with a working (in-progress) module is BMW, and BMW's SSH-root / MGU Store
flashing functionality is **not yet implemented** — see that file before
assuming anything works end to end.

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
│       └── db/                    # SQLite schema + data access
├── docs/
│   ├── PROJECT_STATUS.md          # Implemented / partial / placeholder — read this first
│   ├── THIRD_PARTY_SOURCES.md     # Upstream project research (required by section 9/13)
│   └── THIRD_PARTY_NOTICES.md     # License register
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

To build a release bundle:

```bash
npm run tauri build
```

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

## Safety notice (do not remove or weaken)

This application is designed to require explicit, informed consent before
any operation that writes to a vehicle's infotainment system, and to never
re-flash automatically as a troubleshooting step. See
`docs/PROJECT_STATUS.md` and the BMW module's `UNLOCK MGU STORE` workflow
copy for the specific safeguards and why they exist.
