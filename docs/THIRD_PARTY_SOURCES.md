# Third-party source research

Required by sections 4.5, 4.7, 9 and 13 of the project brief: this
research was done **before** any integration code was written, and no
command, flag, file path or key-handling behaviour described elsewhere in
this repository is invented — everything below is pulled directly from the
respective project's README as retrieved on the dates noted. Re-verify
against the live repository before relying on any of this in a release
build, since upstream projects can change.

## idrive7-8-ssh-root

- **Repository:** https://github.com/cauliflowermossgrape/idrive7-8-ssh-root
- **License:** The Unlicense (public domain, no attribution required per the README)
- **Retrieved:** README as of 2026-10-23

**What it does:** Python tooling that enables root SSH on BMW MGU head
units over the ENET diagnostic interface. It flashes a debug image,
enrolls an SSH identity, and can keep SSH persistent with debug mode off
(so the `B7F8E5` "debugging active" DTC doesn't remain set).

**Supported architectures** (the `--arch` flag): `id7` (iDrive 7 MGU,
default), `id8-bdc3` (iDrive 8 MGU with BDC3), `id8-bcp` (iDrive 8 MGU with
BCP). This is the entire supported set — the DyNamik compatibility engine
does not extrapolate beyond these three.

**Requirements:** Python 3.9+ (or the prebuilt Windows `.exe`), a system
OpenSSH client on `PATH`, Administrator privileges on Windows (so the
169.254.x.x link-local address is used on the ENET adapter), an ENET
cable, ignition on, car awake. Dependency: `cryptography`.

**Commands (CLI, `ssh_enable.py`):**
- `status` — read-only: software version, head unit IP, `B7F8E5` DTC, port 22 check. Does not modify anything.
- `flash --vin <VIN>` — **the only command that reprograms the unit.** One-time flash, then enables SSH.
- `enable` — re-opens SSH on an already-flashed unit. Does not reflash.
- `persist` — makes SSH survive debug mode being turned off.
- `close` — turns the SSH service off.
- `disable` — reverts persistence and stops debug/SSH.
- Flags: `--gateway`, `--mgu-ip`, `--vin`, `--arch`, `--yes`, `--verbose`, `--persist`, `--keep-debug`, `--unique-key`.
- A GUI (`gui.py`) wraps the same operations: VIN field + Detect VIN, and Flash+Enable / Enable / Disable buttons.
- Connect with: `ssh -i data/enrollments/<VIN>/id_rsa root@<ip>` (PuTTY/WinSCP use the generated `.ppk`).

**SSH key model:** root login is authorized by one fixed key baked into
the flashed debug image (`data/assets/05_SSH_ROOT_KEY.pem`). A second
asset (`01_PRIVATE_KEY.pem`) gates enrollment only — it is not a login
key. `flash`/`enable` write the shared key in several formats under
`data/enrollments/<VIN>/` (this directory is git-ignored upstream).
`--unique-key` optionally provisions a per-car key by adding it to the
real `AuthorizedKeysFile`, remounting the read-only rootfs read-write
briefly, verifying the new key logs in, then removing the shared key —
the README calls this "advanced" and "not recommended," and states it is
**one-time**: reflashing or losing the per-car key can cause loss of SSH
access with no way to create a new identity.

**Warnings (verbatim intent, not exact wording):**
- Use on your own vehicle, at your own risk — authors take no responsibility for damage.
- **`flash` can wipe coding and CAFD definitions**, and in the worst case can brick the module. This happened on a real car during the project's own development.
- Backup first — the README recommends BimmerCode, or ISTA/E-Sys, before the first flash.
- If a new key doesn't connect immediately, hold the volume/power knob ~20-30 seconds to force a restart.
- If `authorized_keys` sits on a read-only image, shared-key removal may not stick.
- Fail-safe: if persistence setup fails, the tool leaves debug mode on rather than lose access.
- The README does **not** mention Digital Key pairings at all — DyNamik's own copy should not claim certainty either way about Digital Key impact beyond "possible," per section 4.4's instruction not to understate risk.

**DyNamik integration implication:** only `flash` carries reprogramming
risk; all other subcommands are read-only or reversible by the tool's own
design. The Installation Manager's state machine should map 1:1 to these
subcommands rather than inventing new ones, and must never call `flash`
more than once per user-approved session (section 4.5's "never reflash as
troubleshooting").

## mgu-store

- **Repository:** https://github.com/robertnisipeanu/mgu-store
- **License:** GPL-3.0-or-later (per the repo's LICENSE file); bundled third-party components keep their own licenses, listed in the upstream `THIRD_PARTY_NOTICES.md`.
- **Retrieved:** README as of 2026-11-05

**What it does:** An app store for BMW iDrive 7/8 head units — browse,
install, update and remove apps on the car's screen, sourced from GitHub
repos, arbitrary URLs, or a USB stick.

**Components it installs on the head unit:** Store (browsing/management
UI), Updater, Deploy tool (performs/rolls back each install), App privacy
(keeps installed apps out of BMW's own telemetry), Renderer (optional,
draws Store/app graphics), Python runtime (for source-built apps),
optional internet uplink (USB Ethernet / LTE stick / tethered phone /
Wi-Fi).

**Prerequisites:** a computer (Win10/11, macOS or Linux) with OpenSSH
client; **root SSH access and root's private key already set up** — the
README points explicitly at `idrive7-8-ssh-root` for this; a route to the
head unit's SSH (car's Wi-Fi hotspot, default `172.16.222.97`, or ENET);
car parked on stable power until install finishes.

**Installation commands (from the README):**
- macOS/Linux: the repo's `deploy/install.sh`, piped through `curl | sh`, with `first-install --identity ~/.ssh/mgu_root_key`.
- Windows: the equivalent `install.ps1` via PowerShell.
- Optional (Node 18+): `mgu-install.js` with the same arguments.
- Installer flags: `--identity`, `--host`/`--port`, `--user` (default `root`), `--ssh-opt`, `--token`, `--no-uplink`, `--no-renderer`, `--no-restart-prompt`.
- Other commands: `token`, `usb-repo`, `first-install --from`.
- On prompt "Restart the head unit now? [y/N]", answering `y` is required for the Store tile to appear.

**Installation sources:** built-in (this repo, `idrive7-apps`,
`idrive-apps`, `car-apps`); user-added via `owner/repo`, a GitHub link, or
an `https://…/catalog.json`; layouts are Releases (`.tgz`/`.mgu`),
Catalog (`catalog.json`), or Repo tree (`mgu-repo.json`, built from
source on-device). USB flow via `node mgu-install.js usb-repo <stick> …`.

**Known limitations stated in the README:** iDrive 8 tested only in an
emulator, not a real car; on iDrive 8, installs/removals take effect only
after a head-unit restart; updates never install automatically; some
iDrive 7 units with a Broadcom radio can't join WPA3-only networks; iDrive
8 widget-screen typing doesn't work yet (use phone page or PC); iPhone
USB tethering stops USB music playback; turn off the phone access page
when finished.

**DyNamik integration implication (per section 4.7):** DyNamik should
invoke the upstream installer as a separate, identifiable component
(`install.ps1`/`mgu-install.js`) rather than reimplementing it, must only
proceed after confirming SSH root access works (precondition stated by
upstream itself), and must preserve GPL-3.0 notices/attribution if any
part of it is ever bundled rather than downloaded at install time —
bundling vs. downloading-at-install-time is a distribution-method decision
that affects GPL obligations and needs legal review before a commercial
release ships either way (section 9).

## E-Sys

Proprietary BMW-associated software. Not open source, not researched via
GitHub, and not bundled or redistributed by DyNamik under any
circumstances. DyNamik's integration is limited to: detecting an existing,
separately-and-legitimately-obtained installation, launching it, and
guiding the user through its documented manual workflows (backup export,
coding restore). No undocumented E-Sys command-line switches or APIs are
assumed anywhere in this codebase — see `tool_integration/esys.rs`.

## Audi / Volkswagen / Mercedes-Benz candidate sources

Listed in section 8 of the project brief as research references only.
None of these have been reviewed for license terms, redistribution
permission, or technical accuracy yet, and none of their functionality is
implemented or exposed as installable in the current codebase. The
Settings → Licence Information page should link to this file and state
plainly that these are unassessed research leads, not supported features.
