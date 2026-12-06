//! Wrapper around the upstream `mgu-store` project (section 4.7).
//!
//! Source: https://github.com/robertnisipeanu/mgu-store (GPL-3.0-or-later).
//! See docs/THIRD_PARTY_SOURCES.md for the documented installer
//! (`install.ps1` on Windows, `first-install --identity <key>`) this
//! wrapper is scoped to.
//!
//! Per section 4.7, DyNamik invokes the upstream installer as a separate,
//! identifiable component rather than reimplementing it. The
//! bundle-vs-fetch-at-install-time decision affects GPL-3.0 obligations
//! and is explicitly left unresolved pending legal review (section 9) —
//! this module must not be wired to actually distribute copies of
//! mgu-store until that review happens.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MguStorePrecondition {
    SshRootNotVerified,
    SshIdentityMissing,
    HeadUnitUnreachable,
    Ready,
}

#[derive(Debug, thiserror::Error)]
pub enum MguStoreError {
    #[error("not implemented yet (Phase 5)")]
    NotImplemented,
    #[error("preconditions not met: {0:?}")]
    PreconditionsNotMet(MguStorePrecondition),
}

/// Section 4.7 step list 1-4: check SSH root works, check the SSH
/// identity is available, check the head unit is reachable, check
/// dependencies — before attempting anything else.
///
/// PLACEHOLDER — Phase 5. Currently always reports the first
/// precondition as unmet, since SSH Root (Phase 4) doesn't exist yet
/// either.
pub fn check_preconditions() -> MguStorePrecondition {
    MguStorePrecondition::SshRootNotVerified
}

/// PLACEHOLDER — Phase 5. Real implementation runs the documented
/// `install.ps1 first-install --identity <key>` (Windows) against the
/// verified SSH identity, captures output, and only reports success on
/// a genuine success signal from the installer — never on process exit
/// alone.
pub fn install() -> Result<String, MguStoreError> {
    match check_preconditions() {
        MguStorePrecondition::Ready => Err(MguStoreError::NotImplemented),
        other => Err(MguStoreError::PreconditionsNotMet(other)),
    }
}
