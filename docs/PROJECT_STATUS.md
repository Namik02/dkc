# Project status — read before assuming anything works

Per section 12/13 of the project brief: this file is the single source of
truth for what is implemented, partially implemented, or a placeholder.
Nothing here should be taken as "working" beyond what's stated.
This covers Phase 1 (Application foundation), Phase 2 (BMW vehicle
connection) and Phase 3 (E-Sys integration + backup).

## Implemented in Phase 3 (new)

- **E-Sys detection and launch** (`tool_integration::esys`) — real
  filesystem check for a configured path (file or a folder containing
  `E-Sys.exe`), and a real process launch via `std::process::Command`
  when found — exactly like double-clicking it, no automation of its UI,
  no undocumented API calls. Settings now has a working "Browse…"
  (native file picker) and "Detect" button wired to this.
- **Backup Manager** (`backup/`) — real, not simulated. Since E-Sys's own
  export file formats aren't publicly documented, DyNamik does not parse
  or validate their *contents*; instead it manages a dedicated per-VIN
  backup directory, copies in whatever file the customer exported for
  each of the three required artefacts (FA, SVT, NCD/CAFD), keeps an
  independent second copy marked read-only, and verifies file-level
  integrity (non-empty, SHA-256 matches between the primary and
  protected copy). "Verified" means that — file integrity — not
  "confirmed correct BMW coding data"; the UI and code comments say so
  explicitly so this isn't later mistaken for more than it is. Refuses to
  silently overwrite an existing backup for the same artefact. A new
  Backup panel on the BMW page (gated on having scanned a vehicle first,
  so it's keyed to a real VIN) lets the customer pick each exported file
  via a native dialog and shows live verification status plus an
  overall-readiness summary.
- **Restoration guard** (`tool_integration::esys::guard_restore`) — real
  gating logic for Stage 5: refuses unless the backup is verified, the
  backup's VIN matches the currently connected vehicle's VIN, and the
  user has explicitly confirmed. This is enforced in code, not just
  suggested by the UI, matching the pattern already used for
  `ssh_root::SshRootSession::guard_flash`.
- Verified: cargo check, cargo test (40/40 passing, 13 new), tsc
  --noEmit, vite build all succeed.

## Implemented in Phase 2

- **ENET/DoIP connection detection** (`connection::bmw::EnetConnection`) —
  real, not simulated: enumerates actual network adapters (via `if-addrs`)
  for a 169.254.x.x link-local address consistent with ENET bring-up, then
  attempts a genuine DoIP (ISO 13400-2) Vehicle Identification broadcast
  and parses any Vehicle Announcement response. This is a published
  international standard (used by essentially all modern vehicle
  Ethernet diagnostic interfaces, BMW's ENET included) — not a
  BMW-specific reverse-engineered protocol, and it reads only what the
  standard defines (VIN, a logical gateway address, EID, GID). Verified
  with unit tests, including an end-to-end request/response test against
  a local mock UDP responder standing in for a vehicle — **not tested
  against a real BMW**, since no hardware is available in this
  environment. `CandidateFound` (adapter looks right, no response) and
  `Verified` (a real DoIP response was parsed) are kept as distinct
  states, per section 4.2.
- **BMW vehicle identification** (`vehicle_detection::bmw::BmwScanner`) —
  wired to the real connection detection above. When a VIN is received,
  it's decoded for the two fields that are genuinely standardized
  industry-wide: WMI (manufacturer check, from the public NHTSA WMI
  registry) and the SAE/ISO model-year character (both 30-year-cycle
  candidates returned, since the character alone is ambiguous). **Model
  and chassis are deliberately left unidentified** — BMW does not publish
  an open mapping from VIN digits to series/chassis, and inventing one
  would violate section 10's "do not guess" instruction. Head unit
  hardware/firmware version also stay unidentified; that needs the
  SSH-root tool's `status` command (Phase 4).
- **BMW model reference table** (`vehicle_detection::bmw_reference`) —
  by explicit instruction, scoped to **3 Series (G20/G21) only**, noting
  that pre-LCI cars commonly shipped with iDrive 7 and post-2022-LCI cars
  commonly shipped with iDrive 8 (varies by trim/market — stated as such,
  not asserted as a hard rule). Every other BMW model is intentionally
  absent from this table rather than guessed at; the UI renders that as
  "not catalogued yet," not as "incompatible." This table is purely
  informational — it is never used to grant `CompatibilityStatus::Compatible`
  on its own; only a confirmed infotainment generation does that.
- Frontend: Scan My Vehicle and the BMW page now call the real Tauri
  commands above instead of a fake timer, and render the honest partial
  result (VIN found, generation not yet confirmed) rather than a
  simulated "success."

## Implemented in Phase 1

- Desktop app shell (Tauri + React + TypeScript), dark theme, navigation between Dashboard / Scan My Vehicle / Manufacturers (BMW, Audi, Mercedes-Benz, Volkswagen) / Settings.
- Dashboard layout: branding, "Scan My Vehicle" button, recently-connected list (empty state), connection status indicator, available-modifications list, installation history (empty state), app version, notifications area.
- BMW manufacturer page listing the "Unlock MGU Store" module with its description and the 7-stage `UNLOCK MGU STORE` workflow UI (Vehicle identification → Preparation → Backup → SSH Root → Restore coding → Install MGU Store → Completion), rendered as a stepper. **Every stage beyond stage display is a placeholder** — see below.
- Audi, Mercedes-Benz, Volkswagen manufacturer pages as "coming soon" placeholders.
- Settings page: Application, Theme, Connection (incl. Simulation Mode toggle), Tool Locations (E-Sys path picker — real detection as of Phase 3, see below), Installation Preferences, Diagnostic Logs (reads real log file), Update Architecture (placeholder), About DyNamik, Licence Information (links to `docs/THIRD_PARTY_NOTICES.md` content).
- Rust backend module skeleton for all 10 core modules listed in section 6, with real (not stubbed) public interfaces/traits even where the implementation behind them is a placeholder.
- BMW compatibility matrix (`compatibility::bmw`) — **implemented**, data-driven from the upstream `idrive7-8-ssh-root` README's documented `--arch` values (`id7`, `id8-bdc3`, `id8-bcp`). Anything that doesn't match resolves to `NotVerified`.
- Local SQLite database schema for vehicle records, modification records and installation records (section 7), with migrations. No UI reads/writes real rows yet beyond what Settings/logging need.
- Structured logging to a per-session diagnostics log file, with private-key-path redaction.
- Simulation Mode: a real app-wide flag, persisted in settings, surfaced as a persistent UI badge, and checked by every backend command that would otherwise touch hardware.
- Third-party research (`docs/THIRD_PARTY_SOURCES.md`) for both primary BMW upstream repositories, done before writing any integration code, per section 13's explicit requirement.
- Third-party license register (`docs/THIRD_PARTY_NOTICES.md`).

## Explicitly NOT implemented yet (placeholders only — do not treat as working)

- **E-Sys backup/restore guidance inside E-Sys itself** — DyNamik can detect and launch E-Sys, and can verify the files the customer exports from it, but does not (and, without documented E-Sys automation, cannot safely) drive E-Sys's own UI to perform the export/restore. The customer still does that part manually, guided by `tool_integration::esys::BACKUP_GUIDANCE`/`RESTORE_GUIDANCE` text.
- **SSH-root wrapper** (`tool_integration::ssh_root`) — no subprocess invocation of the upstream tool exists. The "Flash + Enable" UI button in the workflow is present but disabled, with a tooltip explaining why. Planned: Phase 4.
- **SSH key management** (SSH Manager) — no key generation, OS-credential-store integration, or connectivity validation exists yet. Planned: Phase 4.
- **MGU Store installer wrapper** (`tool_integration::mgu_store`) — no subprocess invocation exists. Planned: Phase 5.
- **Installation Manager execution** — the state machine's stage *definitions* exist and match section 5 exactly, but transitions between stages are still not wired to real backend calls end-to-end. Stage 1 (connection + identification) now has real logic behind it (see above), but compatibility still correctly resolves to `NotVerified` until Phase 4 can confirm the actual infotainment generation, so the workflow still cannot progress past Stage 1 in practice. Planned: across Phases 3-6.
- **Exact infotainment generation confirmation** — DyNamik can now tell a BMW is connected and read its VIN, but cannot yet confirm whether it's `id7`/`id8-bdc3`/`id8-bcp`; that requires the SSH-root tool's read-only `status` command (Phase 4). Until then, `bmw_check_compatibility` is never called with real data from a scan, only from the (currently unused in the UI) manual test command.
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
