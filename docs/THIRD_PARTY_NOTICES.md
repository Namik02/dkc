# Third-party license register

This file must be kept in sync with every external project DyNamik
integrates with, downloads, or bundles, per section 9 of the project
brief. **Nothing described below has had the legal review section 9
requires before commercial distribution — treat every "required" line as
unresolved until that review happens.**

| Project | Repository | License | Integration method | Redistributed? | Attribution required? | Status |
|---|---|---|---|---|---|---|
| idrive7-8-ssh-root | github.com/cauliflowermossgrape/idrive7-8-ssh-root | The Unlicense | Integrated as of Phase 4 — real detection + subprocess execution, see `tool_integration::ssh_root` | As packaged in Phase 7: **not bundled** — the `msi`/`nsis` installer built from `tauri.conf.json` contains only DyNamik's own code; detection/execution always targets a path the customer supplies or that was separately installed. See caveat below. | No (public domain), but DyNamik credits it anyway in About/Licences and `docs/EULA.md` §3 | Distribution method decided (external-only); legal sign-off still pending |
| mgu-store | github.com/robertnisipeanu/mgu-store | GPL-3.0-or-later | Integrated as of Phase 5 — real detection + subprocess execution, see `tool_integration::mgu_store`; invoked as a separate component, not reimplemented, per section 4.7 | As packaged in Phase 7: **not bundled**, same as above — this is the choice that keeps DyNamik's own installer out of GPL-3.0's "conveying a covered work" obligations (no DyNamik-controlled copy of mgu-store is ever distributed). See caveat below. | Yes — copyright/license notice kept in About/Licences and `docs/EULA.md` §3; a source offer would only be triggered if this decision changes | Distribution method decided (external-only); legal sign-off still pending |
| E-Sys | N/A — proprietary, not on GitHub | Proprietary, BMW-associated | Detect existing install + launch only; never bundled | No | N/A | Detection not started |
| Audi candidate sources (mib2q-carplay, mib2q-carplay-rgi, M.I.B.) | see `docs/THIRD_PARTY_SOURCES.md` §Audi | Unreviewed | Not integrated | No | Unknown | Research-only reference |
| VW candidate sources (mib2-toolbox, mib-std2-pq-zr-toolbox, M.I.B.) | see `docs/THIRD_PARTY_SOURCES.md` §VW | Unreviewed | Not integrated | No | Unknown | Research-only reference |
| Mercedes candidate sources (CAZE7, mbseedkey) | see `docs/THIRD_PARTY_SOURCES.md` §Mercedes | Unreviewed | Not integrated | No | Unknown | Research-only reference |

**Caveat on the "not bundled" conclusion above:** this describes what
the Phase 7 packaging config actually does (the installer's bundle
target list contains only DyNamik's own compiled app; no upstream
binary, script, or installer is added as a resource), not a legal
opinion that this is sufficient. Whether "the user must separately
obtain and point DyNamik at their own copy" fully avoids GPL-3.0's
distribution-triggered obligations for mgu-store still needs review by
someone qualified to give that opinion — see `docs/EULA.md` for the
same caveat applied to the EULA text.

## Process for adding an entry

Before any integration code is merged for a new upstream project:

1. Read the live README and LICENSE in full (not a cached/summarized copy).
2. Identify every bundled asset and third-party dependency the upstream project itself pulls in.
3. Decide and document the distribution method (invoke externally vs. bundle vs. fetch-at-install) — this materially changes GPL/copyleft obligations.
4. Add a row to the table above.
5. Flag for legal review before the row's "Status" can move to anything implying commercial release-readiness.

## Frontend/backend framework dependencies

Standard open-source dependencies (React, Tauri, Rust crates, npm
packages) are tracked via `package.json`/`Cargo.toml` lockfiles and their
own licenses (predominantly MIT/Apache-2.0), not duplicated here
individually. `docs/licenses/rust-dependencies.txt` and
`docs/licenses/npm-dependencies.txt` are generated full dependency
license scans (560 resolved crates, 77 npm packages as of Phase 7) — a
factual scan confirming no GPL/LGPL/AGPL-licensed dependency is pulled
in anywhere in the framework/tooling layer, not a legal clearance.
Regenerate them before each release (see the header of either file for
the exact commands) rather than trusting a stale copy.
