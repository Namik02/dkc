# Project status — read before assuming anything works

Per section 12/13 of the project brief: this file is the single source of
truth for what is implemented, partially implemented, or a placeholder.
Nothing here should be taken as "working" beyond what's stated.
This covers Phase 1 (Application foundation), Phase 2 (BMW vehicle
connection), Phase 3 (E-Sys integration + backup), Phase 4 (SSH Root
wrapper + SSH Manager), Phase 5 (mgu-store installer wrapper), Phase 6
(complete workflow integration) and Phase 7 (commercial packaging) — the
7 phases of the original project brief — plus Phase 8 (Testing Mode),
added afterward at the user's request and outside that original 7-phase
scope.

## Implemented in Phase 8 (new)

There is no publicly available, downloadable "iDrive 7/8 simulator."
This was researched directly (web search, the two upstream repos'
READMEs, their issues) before writing any code, per the project's
standing research-before-integration rule. `idrive7-8-ssh-root`'s
README mentions no simulator at all. `mgu-store`'s README has exactly
one relevant line — "iDrive 8 is tested in an emulator only, not yet on
a real car" — with no name, link, or setup instructions; nothing further
turned up in its issues either. It reads like a private dev setup the
author used personally, not a distributed tool. So Phase 8 does **not**
integrate with "the mgu-store emulator" — there is no such integratable
thing — and does not attempt to simulate the real root-gaining mechanism
`idrive7-8-ssh-root` uses or mgu-store's actual install protocol, since
neither is publicly documented and guessing at either would violate
section 10. What it builds instead:

- **A real simulated vehicle** (`testing::sim_vehicle`) — runs inside
  DyNamik itself (Settings → Simulated vehicle), not a separate program.
  Opens a genuine DoIP (ISO 13400-2) UDP responder (reusing
  `connection::doip`'s real wire-format encode/decode, same as Phase 2)
  and a plain TCP listener standing in for a head unit's SSH port. This
  lets Stage 1 (vehicle identification) and the SSH Manager's
  connectivity check succeed against something real on the wire, without
  a car. It does **not** make the real `idrive7-8-ssh-root`/`mgu-store`
  tools' own flash/install commands succeed if pointed at it — expect
  those to fail, since the simulator has no reason to implement whatever
  undocumented mechanism their real commands depend on.
- **Testing Mode** (`AppState::testing_mode`/`testing_target_ip`,
  `connection::bmw::detect_test_target`) — a setting distinct from
  Simulation Mode (which fakes everything with canned data and does zero
  I/O). Testing Mode keeps DyNamik's real detection code running but
  points it at the configured target (the simulated vehicle above, by
  default `127.0.0.1`) instead of requiring a physical 169.254.x.x
  adapter. Mutually exclusive with Simulation Mode in both directions —
  turning either on turns the other off, enforced in
  `commands::set_simulation_mode`/`set_testing_mode`.
- **Manual ENET Cable Test** (`enet_diagnostic_scan`, the "ENET Cable
  Test" page) — for testing against a real BMW. Always runs the real
  adapter enumeration and DoIP broadcast, ignoring both Simulation Mode
  and Testing Mode, and reports each step individually (every link-local
  adapter found, not just the first; whether the broadcast could be
  sent; every Vehicle Announcement response received) rather than the
  single pass/fail `bmw_detect_connection` returns.
- **Fixed a real pre-existing gap**: the Settings page's Simulation Mode
  toggle updated only `localStorage` and the sidebar badge — it never
  actually called `set_simulation_mode`, so the backend's `AppState`
  (which is what every real/simulated command actually reads) stayed at
  its default regardless of what the toggle showed. `AppStateContext`
  now pushes `simulationMode`/`testingMode`/`testingTargetIp` to the
  backend on app start and on every change. This was found while wiring
  Testing Mode's own toggle and fixed alongside it, since it's the same
  mechanism.
- Verified: cargo check, cargo test (74/74 passing, 11 new —
  `connection::doip`'s new `encode_vehicle_announcement`/
  `discover_vehicle_at`/`is_vehicle_identification_request`,
  `connection::bmw::detect_test_target`, and `testing::sim_vehicle`),
  tsc --noEmit, vite build all succeed.

## Implemented in Phase 7 (new)

- **Real app icon set** — `src-tauri/icons/` now holds an actual
  generated icon set (including `.ico` for Windows and `.icns` for
  macOS) instead of the Phase 1-6 generic placeholder square, produced
  by `tauri icon` from an original SVG design (no third-party marks).
  `tauri.conf.json`'s `bundle.icon` array points at the real files.
- **Installer metadata** — `tauri.conf.json`'s `bundle` section now sets
  `publisher`, `copyright`, `category`, `shortDescription`,
  `longDescription`, and `licenseFile` (pointing at `docs/EULA.txt`, a
  plain-text copy of `docs/EULA.md` for the NSIS/WiX license screen,
  which can't render Markdown).
- **Draft EULA** (`docs/EULA.md` / `docs/EULA.txt`) — a structural
  placeholder, explicitly marked as such, covering acceptance, licence
  grant, third-party tools, warranty, liability, the vehicle-modification
  risk acknowledgment, export control, and governing law. Every section
  that requires an actual legal or business decision (pricing model,
  liability wording, governing jurisdiction) is left as a labeled
  placeholder rather than invented — see the file's own header for what
  must happen before it can be shown to a paying customer.
- **GPL-3.0/Unlicense distribution-method decision recorded** —
  `docs/THIRD_PARTY_NOTICES.md` now states, as a fact about the Phase 7
  packaging config (not a legal opinion), that DyNamik's installer
  bundles neither `idrive7-8-ssh-root` nor `mgu-store`: both are only
  ever detected on, and invoked against, a copy the user separately
  obtained, exactly as `tool_integration::ssh_root` and
  `tool_integration::mgu_store` have worked since Phase 4/5. Whether
  that is sufficient under GPL-3.0 still needs real legal review — the
  file says so explicitly and this status doc is not overstating it.
- **Dependency license scan** — `docs/licenses/rust-dependencies.txt`
  (560 resolved crates, via `cargo metadata`) and
  `docs/licenses/npm-dependencies.txt` (77 packages, via each installed
  package's own `package.json`) confirm no GPL/LGPL/AGPL-licensed
  framework/tooling dependency exists anywhere in either stack. A
  factual scan, regenerable before each release — not a substitute for
  the legal review the two integrated BMW tools still need.
- **Settings → About** now also states the EULA's draft/unreviewed
  status and that none of the three third-party tools is ever bundled,
  rather than only linking the notices file as before.
- Verified: cargo check, cargo test (64/64 passing, no new Rust tests —
  this phase is packaging/config/docs, not new application logic), tsc
  --noEmit, vite build all succeed. `tauri.conf.json` is valid JSON and
  its new fields match the current Tauri v2 `BundleConfig` schema
  (checked against the published schema/reference, not guessed).
  **Not verified, and cannot be in this Linux sandbox:** actually
  running `tauri build` to produce a real `.msi`/`.exe` — both targets
  require their respective Windows-only bundling toolchains (WiX,
  NSIS/makensis), which aren't available here. The config has been
  checked for correctness, not exercised end-to-end.

## Implemented in Phase 6 (new)

- **Installation Manager wired up** — `installation::WorkflowSession`
  (modeled since Phase 1 but never connected to anything) now lives in
  `AppState` and is exposed via `workflow_current_stage`,
  `workflow_advance`, `workflow_is_failed`, `workflow_mark_failed` and
  `workflow_reset`. The BMW page's stepper now reflects the real current
  stage instead of a hardcoded mockup, and each stage's panel only
  becomes usable once the session has actually reached it — the UI can't
  be talked into skipping ahead, because the backend's own
  `complete_current_and_advance` refuses an out-of-order call regardless
  of what the frontend sends.
- **Stage 1 (Vehicle identification)** auto-completes the moment a scan
  returns a VIN (the real signal Phase 2 already produced) — no separate
  "confirm" step was meaningful here since the scan itself is the
  identification.
- **Stage 2 (Preparation)** — new, real where it can be: the ENET
  connection check and E-Sys detection re-use the exact same backend
  calls as the Scan and Settings pages. "Parked" and "stable power" stay
  honest, explicit self-reported checkboxes — DyNamik has no sensor for
  either, and the UI says so rather than implying otherwise.
- **Stage 3 (Backup)** — unchanged real logic from Phase 3; now gated by,
  and advances, the real workflow stage via an explicit "Confirm
  backup — continue" action rather than being usable at any time.
- **Stage 4 (SSH Root)** — unchanged real logic from Phase 4; a
  successful flash now auto-advances the stage, and any flash failure
  (thrown error or a reported non-zero exit) calls `workflow_mark_failed`
  — consistent with flash already being single-attempt by design.
  Architecture/compatibility confirmation is now a single piece of state
  lifted to the BMW page, shared with the mgu-store and completion
  panels, instead of being re-confirmed independently in each.
- **Stage 5 (Restore coding)** — new. Uses the real `esys::guard_restore`
  gate added in Phase 3 but never wired to any command until now
  (`esys_guard_restore`): requires a verified backup, a VIN match, and
  explicit confirmation before the stage can complete. The actual
  coding-restore write still happens inside E-Sys, performed by the
  customer — this stage's real contribution is the gate, not the write.
- **Stage 6 (Install MGU Store)** — unchanged real logic from Phase 5; a
  successful install now auto-advances the stage.
- **Stage 7 (Completion)** — new. A real report assembled from what
  DyNamik itself tracked this session: VIN, the confirmed architecture/
  compatibility, the backup summary (`backup_get_summary`), and SSH key
  provisioning status. Deliberately does not invent fields DyNamik has
  no real source for (head unit software version, Digital Key pairing
  status) — see the "Explicitly NOT implemented" section below. Offers
  "Start a new guided session," which resets the workflow and clears the
  scanned vehicle so the next scan starts clean.
- Verified: cargo check, cargo test (64/64 passing, 2 new), tsc --noEmit,
  vite build all succeed.

## Implemented in Phase 5

- **mgu-store installer detection** (`tool_integration::mgu_store::detect`)
  — real filesystem check for either of the upstream project's two
  documented shapes: `install.ps1` (PowerShell) or `mgu-install.js`
  (Node.js), each with a real PATH lookup for a working interpreter
  (`pwsh`/`powershell`, or `node`) — actually invoked, not assumed.
- **Real preconditions** (`check_preconditions`, section 4.7 steps 1-4) —
  confirmed `CompatibilityStatus::Compatible`, a provisioned SSH key for
  the VIN (from the real `ssh_manager` store), and a live TCP
  reachability check against the head unit, checked in that order. This
  reuses `ssh_manager::validate_connectivity` rather than inventing a
  second connectivity check — mgu-store's prerequisite is the same "a
  route to the head unit's SSH" the SSH-root wrapper already needs.
- **Real install execution** — on `Ready`, writes the already-imported
  key out to a short-lived temp file (the installer takes a file path,
  the OS credential store doesn't), runs the real subprocess with
  exactly `first-install --identity <path> --host <ip> --port <port>
  --no-restart-prompt` (flags from `docs/THIRD_PARTY_SOURCES.md`, no
  invented ones), and deletes the temp key file via an RAII guard that
  runs on every exit path, not just the success path. `--no-restart-prompt`
  is necessary because DyNamik spawns the installer non-interactively —
  the README's own documented limitation (manual restart needed for the
  Store tile to appear on iDrive 8) still applies and is surfaced to the
  user rather than silently assumed away.
- Shared `ToolExecutionResult` type (moved to `tool_integration::mod`)
  used by both the SSH-root and mgu-store wrappers, instead of two
  near-identical structs.
- Frontend: Settings gets an mgu-store installer path Browse/Detect
  section; BMW page gets an Install MGU Store panel (its own
  architecture confirmation, key-status display, head-unit address
  input, a "Check readiness" step before Install is enabled, and the raw
  installer output).
- Verified: cargo check, cargo test (62/62 passing, 8 new — including a
  real end-to-end test that runs an actual Node.js script as the
  "installer" against a local TCP listener standing in for the head
  unit, and confirms the temp identity file is deleted afterwards), tsc
  --noEmit, vite build all succeed.

## Implemented in Phase 4

- **SSH-root tool detection** (`tool_integration::ssh_root::detect`) —
  real filesystem check for either of the upstream tool's two shapes: a
  prebuilt executable, or `ssh_enable.py` plus a real PATH lookup for a
  working `python3`/`python` interpreter (actually invokes `--version`,
  doesn't assume). Settings has a working Browse/Detect flow for this,
  mirroring the E-Sys one.
- **Real subprocess execution** — `status`/`enable`/`persist`/`close`/
  `disable` all spawn the detected tool with exactly the flags in
  `docs/THIRD_PARTY_SOURCES.md`, and capture stdout, stderr and the exit
  code separately; a non-zero exit is always surfaced as failure, never
  silently treated as success. `status`'s output is shown to the user
  **raw and unparsed** — the upstream README doesn't document a stable
  output format, so DyNamik doesn't guess a parser for it. The user reads
  the output themselves and confirms which architecture it shows via a
  manual selector, which calls the real `bmw_check_compatibility` engine
  (unchanged from Phase 1) — this is the real way `CompatibilityStatus`
  now reaches `Compatible` for a specific vehicle, rather than only from
  the previously-unused manual test path.
- **Guarded flash** (`SshRootSession::flash`) — the *only* code path that
  can run `flash`. Requires confirmed `Compatible` status and a verified
  backup (re-checked from the real `backup::BackupManifest`, not trusted
  from stale frontend state) before it will even construct the command,
  and refuses a second flash in the same app run regardless of whether
  the first attempt succeeded, failed, or errored before running at all.
  `execute()` itself structurally cannot run a `Flash` command — it
  refuses rather than panicking if ever called with one directly.
- **SSH Manager** (`ssh_manager/`) — real, narrowly scoped:
  - *Import, not generate*: the private key is generated by the upstream
    tool during flash/enable; DyNamik imports the resulting file into the
    OS credential store (via the `keyring` crate — Windows Credential
    Manager on the shipping target) rather than leaving it as a bare file
    longer than necessary. DyNamik does not generate SSH keys itself.
  - A SHA-256 fingerprint over the stored key lets the UI show
    "is a key provisioned / has it changed" without ever displaying or
    logging the key material — explicitly **not** an `ssh-keygen
    -l`-compatible fingerprint (see module docs for why).
  - `validate_connectivity` is a plain TCP reachability check against the
    head unit's SSH port — proves a socket opens, says nothing about
    whether the stored key would authenticate.
  - Storage sits behind a `SecretStore` trait so unit tests exercise real
    import/status/forget logic against an in-memory fake, without
    depending on a live OS credential store being available wherever
    `cargo test` runs.
- Frontend: a new SSH Root panel on the BMW page (gated on a verified
  backup existing, consistent with the state machine) for running
  `status`, confirming architecture, importing the key, checking
  connectivity, and the gated Flash button with its own explicit
  confirmation checkbox.
- Verified: cargo check, cargo test (54/54 passing, 14 new), tsc
  --noEmit, vite build all succeed.

## Implemented in Phase 3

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

- **A real iDrive 7/8 simulator exercising the actual root-gaining tools**
  — does not exist, publicly or inside this repo. Phase 8's "Simulated
  vehicle" is DyNamik's own DoIP + TCP test double, built from the public
  ISO 13400-2 standard, for exercising DyNamik's own detection and
  workflow code. It cannot and does not make `idrive7-8-ssh-root` or
  `mgu-store`'s real commands succeed — see "Implemented in Phase 8"
  above for exactly what it does do.
- **E-Sys backup/restore guidance inside E-Sys itself** — DyNamik can detect and launch E-Sys, and can verify the files the customer exports from it, but does not (and, without documented E-Sys automation, cannot safely) drive E-Sys's own UI to perform the export/restore. The customer still does that part manually, guided by `tool_integration::esys::BACKUP_GUIDANCE`/`RESTORE_GUIDANCE` text.
- **SSH-root key generation itself** — DyNamik never generates SSH keys; it only imports the file the upstream tool generates during flash/enable into the OS credential store. There is no DyNamik-side keypair generation, and none is planned — inventing one would duplicate behaviour the upstream tool already owns.
- **A real head-unit software/firmware version in the Completion report** — the report (Stage 7) only states what DyNamik itself tracked (VIN, confirmed architecture, backup summary, SSH key status); it does not include MGU hardware/firmware version, since that still requires the SSH-root tool's `status` output to be parsed, which Phase 4 deliberately does not do (no documented stable format to parse — see Phase 4 notes above).
- **Digital Key pairing status** — never asserted anywhere in the app; the upstream README doesn't document SSH-root's effect on it either way, and section 4.4 requires not understating risk, not inventing a status.
- **Packaged installer running all 7 stages against a real vehicle end-to-end** — every stage's logic is real and genuinely gated by the Installation Manager now, but none of it has been exercised against an actual BMW; see the Simulation-Mode note in each phase's section above for what has and hasn't been tested against real hardware.
- **Exact infotainment generation confirmation** is real as of Phase 4, but manual: DyNamik runs the SSH-root tool's `status` command and shows its raw output, and the user reads it themselves to pick the matching architecture, which is what actually drives `bmw_check_compatibility` now. DyNamik does not auto-parse `status`'s output, because the upstream README doesn't document a stable format to parse — auto-detecting this would mean guessing at an undocumented format, which section 10 rules out.
- **Update Manager** — empty module, no logic.
- **Central/remote database** — only the local schema exists; no sync layer.
- **Audi/VW/Mercedes-Benz features** — UI placeholders only, per section 8's explicit instruction. No code reads the candidate source repos listed for those manufacturers.
- **Code signing** — not started, and not something this environment can
  do: it requires a real code-signing certificate (Windows Authenticode)
  issued to a verified legal entity, which doesn't exist yet. `tauri.conf.json`
  has no `certificateThumbprint`/`digestAlgorithm` configured; an
  unsigned `.msi`/`.exe` will trigger OS/SmartScreen warnings until this
  is addressed.
- **Producing an actual installer artifact** — the `bundle` config is in
  place (icon, metadata, license file) and validated for correctness,
  but running `tauri build` to produce a real `.msi` or NSIS `.exe`
  needs Windows-only tooling (WiX, makensis) this Linux sandbox doesn't
  have. Someone needs to run the build on Windows (or a Windows CI
  runner) before a real installer exists.
- **Auto-update / signed update artifacts** — the Update Manager remains
  an empty module (unchanged from Phase 1); `bundle.createUpdaterArtifacts`
  is intentionally left unset rather than turned on without an update
  signing key and server.
- **Legal review of GPL-3.0 (mgu-store) and Unlicense (idrive7-8-ssh-root) distribution obligations** — the Phase 7 packaging decision (never bundle either tool; detect and invoke only a separately-obtained copy) is now recorded as a fact in `docs/THIRD_PARTY_NOTICES.md`, but whether that decision is itself sufficient under GPL-3.0 has not had real legal review. Treat it as a documented engineering choice, not a legal clearance.
- **Legal review of the EULA** — `docs/EULA.md` is a structural draft with explicit placeholders (licence grant, warranty, liability, governing law); no lawyer has reviewed it and it must not be shown to a paying customer as-is.
- **Business/legal entity details** — publisher name, copyright holder, and governing jurisdiction used in `tauri.conf.json` and the EULA draft are placeholders ("DyNamik"), not a confirmed registered legal entity.

## Explicit safety posture carried from day one (not a placeholder — this is real)

- The UI's Flash button is real as of Phase 4, and stays disabled until confirmed compatibility + a verified backup + an explicit extra checkbox are all true; Restore-coding is still pending Phase 6 wiring. In both cases the brief's constraints are enforced in backend code, not just the UI:
  - No automatic flashing without an explicit, separate consent screen.
  - No re-flashing as a troubleshooting measure under any UI path.
  - Compatibility must resolve to a confirmed status (not "unknown treated as compatible") before Stage 1 can complete.
  - Simulation Mode is checked before any command that could touch a real vehicle.
