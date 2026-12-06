# Project status — read before assuming anything works

Per section 12/13 of the project brief: this file is the single source of
truth for what is implemented, partially implemented, or a placeholder.
Nothing here should be taken as "working" beyond what's stated.
This is Phase 1 (Application foundation) only.

## Implemented

- Desktop app shell (Tauri + React + TypeScript), dark theme, navigation between Dashboard / Scan My Vehicle / Manufacturers (BMW, Audi, Mercedes-Benz, Volkswagen) / Settings.
- Dashboard layout: branding, "Scan My Vehicle" button, recently-connected list (empty state), connection status indicator, available-modifications list, installation history (empty state), app version, notifications area.
- BMW manufacturer page listing the "Unlock MGU Store" module with its description and the 7-stage `UNLOCK MGU STORE` workflow UI (Vehicle identification → Preparation → Backup → SSH Root → Restore coding → Install MGU Store → Completion), rendered as a stepper. **Every stage beyond stage display is a placeholder** — see below.
- Audi, Mercedes-Benz, Volkswagen manufacturer pages as "coming soon" placeholders.
- Settings page: Application, Theme, Connection (incl. Simulation Mode toggle), Tool Locations (E-Sys path picker — stores a path, does not validate it yet), Installation Preferences, Diagnostic Logs (reads real log file), Update Architecture (placeholder), About DyNamik, Licence Information (links to `docs/THIRD_PARTY_NOTICES.md` content).
- Rust backend module skeleton for all 10 core modules listed in section 6, with real (not stubbed) public interfaces/traits even where the implementation behind them is a placeholder.
- BMW compatibility matrix (`compatibility::bmw`) — **implemented**, data-driven from the upstream `idrive7-8-ssh-root` README's documented `--arch` values (`id7`, `id8-bdc3`, `id8-bcp`). Anything that doesn't match resolves to `NotVerified`.
- Local SQLite database schema for vehicle records, modification records and installation records (section 7), with migrations. No UI reads/writes real rows yet beyond what Settings/logging need.
- Structured logging to a per-session diagnostics log file, with private-key-path redaction.
- Simulation Mode: a real app-wide flag, persisted in settings, surfaced as a persistent UI badge, and checked by every backend command that would otherwise touch hardware.
- Third-party research (`docs/THIRD_PARTY_SOURCES.md`) for both primary BMW upstream repositories, done before writing any integration code, per section 13's explicit requirement.
- Third-party license register (`docs/THIRD_PARTY_NOTICES.md`).

## Explicitly NOT implemented yet (placeholders only — do not treat as working)

- **ENET connection detection** (Connection Manager) — `connection::bmw::detect_enet()` returns `ConnectionStatus::Unimplemented` always. No real network adapter inspection happens. Planned: Phase 2.
- **Vehicle identification** (Vehicle Detection Engine) — no real VIN/head-unit/firmware reading. Planned: Phase 2.
- **E-Sys integration** (Tool Integration Manager → `tool_integration::esys`) — detection of an installed E-Sys is stubbed to always return "not detected"; no launch, backup-monitoring or restoration-guidance logic exists yet. Planned: Phase 3.
- **Backup validation** (Backup Manager) — the required-artefact list (FA, SVT, NCD/CAFD) is modeled in code as data, but there is no logic yet that creates, reads or validates real files. Planned: Phase 3.
- **SSH-root wrapper** (`tool_integration::ssh_root`) — no subprocess invocation of the upstream tool exists. The "Flash + Enable" UI button in the workflow is present but disabled, with a tooltip explaining why. Planned: Phase 4.
- **SSH key management** (SSH Manager) — no key generation, OS-credential-store integration, or connectivity validation exists yet. Planned: Phase 4.
- **MGU Store installer wrapper** (`tool_integration::mgu_store`) — no subprocess invocation exists. Planned: Phase 5.
- **Installation Manager execution** — the state machine's stage *definitions* exist and match section 5 exactly, but transitions between stages are not wired to real backend calls; the UI currently cannot progress past Stage 1 because Stage 1 itself (connection + identification) isn't implemented. Planned: across Phases 2-6.
- **Update Manager** — empty module, no logic.
- **Central/remote database** — only the local schema exists; no sync layer.
- **Audi/VW/Mercedes-Benz features** — UI placeholders only, per section 8's explicit instruction. No code reads the candidate source repos listed for those manufacturers.
- **Packaging/code-signing/installer** (Phase 7) — not started.
- **Legal review of GPL-3.0 (mgu-store) and Unlicense (idrive7-8-ssh-root) distribution obligations** — not performed. This is a real prerequisite to any commercial release that bundles or redistributes either project, not just paperwork; see `docs/THIRD_PARTY_NOTICES.md`.

## Explicit safety posture carried from day one (not a placeholder — this is real)

- The UI's Flash/Enable/Restore-coding buttons in the BMW workflow are disabled by default pending backend implementation, and even once backend logic lands, the brief's constraints are enforced:
  - No automatic flashing without an explicit, separate consent screen.
  - No re-flashing as a troubleshooting measure under any UI path.
  - Compatibility must resolve to a confirmed status (not "unknown treated as compatible") before Stage 1 can complete.
  - Simulation Mode is checked before any command that could touch a real vehicle.
