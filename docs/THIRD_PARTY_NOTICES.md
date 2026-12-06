# Third-party license register

This file must be kept in sync with every external project DyNamik
integrates with, downloads, or bundles, per section 9 of the project
brief. **Nothing described below has had the legal review section 9
requires before commercial distribution — treat every "required" line as
unresolved until that review happens.**

| Project | Repository | License | Integration method | Redistributed? | Attribution required? | Status |
|---|---|---|---|---|---|---|
| idrive7-8-ssh-root | github.com/cauliflowermossgrape/idrive7-8-ssh-root | The Unlicense | Integrated as of Phase 4 — real detection + subprocess execution, see `tool_integration::ssh_root` | TBD — not decided whether bundled or fetched at install time; current detection assumes a separately-obtained copy | No (public domain), but DyNamik will credit it anyway in About/Licences | Not started |
| mgu-store | github.com/robertnisipeanu/mgu-store | GPL-3.0-or-later | Integrated as of Phase 5 — real detection + subprocess execution, see `tool_integration::mgu_store`; invoked as a separate component, not reimplemented, per section 4.7 | TBD — current detection assumes a separately-obtained local copy; bundling vs. fetch-at-install-time is still undecided and changes the GPL analysis | Yes — copyright/license notices, source availability for any distributed copy | Not started |
| E-Sys | N/A — proprietary, not on GitHub | Proprietary, BMW-associated | Detect existing install + launch only; never bundled | No | N/A | Detection not started |
| Audi candidate sources (mib2q-carplay, mib2q-carplay-rgi, M.I.B.) | see `docs/THIRD_PARTY_SOURCES.md` §Audi | Unreviewed | Not integrated | No | Unknown | Research-only reference |
| VW candidate sources (mib2-toolbox, mib-std2-pq-zr-toolbox, M.I.B.) | see `docs/THIRD_PARTY_SOURCES.md` §VW | Unreviewed | Not integrated | No | Unknown | Research-only reference |
| Mercedes candidate sources (CAZE7, mbseedkey) | see `docs/THIRD_PARTY_SOURCES.md` §Mercedes | Unreviewed | Not integrated | No | Unknown | Research-only reference |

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
individually — a generated `cargo license` / `npm run licenses` report
should be attached to release builds once packaging (Phase 7) begins.
