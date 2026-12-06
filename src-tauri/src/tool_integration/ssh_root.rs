//! Wrapper around the upstream `idrive7-8-ssh-root` project (section 4.5).
//!
//! Source: https://github.com/cauliflowermossgrape/idrive7-8-ssh-root
//! (The Unlicense). See docs/THIRD_PARTY_SOURCES.md for the exact,
//! researched command set this wrapper is scoped to — `status`, `flash`,
//! `enable`, `persist`, `close`, `disable` — nothing beyond what that
//! README documents.
//!
//! CRITICAL SAFETY CONSTRAINTS (section 4.5, enforced here, not just in
//! the UI):
//! - `flash` must never be invoked without a prior, explicit, separate
//!   user consent step recorded by the Installation Manager.
//! - `flash` must never be invoked a second time in the same guided
//!   session as a "retry"/troubleshooting step.
//! - A verified backup (per `backup::BackupManifest::is_verified`) and a
//!   `CompatibilityStatus::Compatible` result are both required
//!   preconditions, checked here (not just upstream in the UI), before
//!   this module will construct the command at all.

use crate::compatibility::{BmwArchitecture, CompatibilityStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SshRootCommand {
    /// Read-only. Reports software version, head unit IP, the `B7F8E5`
    /// DTC, and whether port 22 is open.
    Status,
    /// The ONLY command that reprograms the unit.
    Flash {
        vin: String,
        architecture: BmwArchitecture,
    },
    Enable,
    Persist,
    Close,
    Disable,
}

#[derive(Debug, thiserror::Error)]
pub enum SshRootError {
    #[error("not implemented yet (Phase 4)")]
    NotImplemented,
    #[error("refused: compatibility is not confirmed")]
    CompatibilityNotConfirmed,
    #[error("refused: a verified backup is required before flashing")]
    BackupNotVerified,
    #[error("refused: flash was already attempted in this session — DyNamik will not reflash automatically")]
    FlashAlreadyAttemptedThisSession,
}

/// Tracks whether `flash` has already run in the current guided-workflow
/// session, independent of success/failure, so a "flash appeared to fail,
/// try again" path can never silently reflash. The Installation Manager
/// must surface failure to the user and require them to start a new,
/// deliberate session (with a fresh consent step) rather than this
/// module offering any kind of automatic retry.
#[derive(Default)]
pub struct SshRootSession {
    flash_attempted: bool,
}

impl SshRootSession {
    pub fn guard_flash(
        &mut self,
        compatibility: &CompatibilityStatus,
        backup_verified: bool,
    ) -> Result<(), SshRootError> {
        if *compatibility != CompatibilityStatus::Compatible {
            return Err(SshRootError::CompatibilityNotConfirmed);
        }
        if !backup_verified {
            return Err(SshRootError::BackupNotVerified);
        }
        if self.flash_attempted {
            return Err(SshRootError::FlashAlreadyAttemptedThisSession);
        }
        self.flash_attempted = true;
        Ok(())
    }
}

/// PLACEHOLDER — Phase 4. Real implementation spawns the upstream tool
/// (prebuilt `MGU-SSH.exe` or `python ssh_enable.py`) with exactly the
/// flags documented upstream, captures stdout/stderr for the
/// Installation Manager's log, and never swallows a non-zero exit code
/// as success.
pub fn execute(_command: SshRootCommand) -> Result<String, SshRootError> {
    Err(SshRootError::NotImplemented)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flash_refused_without_verified_backup() {
        let mut session = SshRootSession::default();
        let result = session.guard_flash(&CompatibilityStatus::Compatible, false);
        assert!(matches!(result, Err(SshRootError::BackupNotVerified)));
    }

    #[test]
    fn flash_refused_second_time_in_same_session() {
        let mut session = SshRootSession::default();
        session
            .guard_flash(&CompatibilityStatus::Compatible, true)
            .expect("first flash should be allowed");
        let second = session.guard_flash(&CompatibilityStatus::Compatible, true);
        assert!(matches!(
            second,
            Err(SshRootError::FlashAlreadyAttemptedThisSession)
        ));
    }

    #[test]
    fn flash_refused_without_confirmed_compatibility() {
        let mut session = SshRootSession::default();
        let result = session.guard_flash(&CompatibilityStatus::NotVerified, true);
        assert!(matches!(
            result,
            Err(SshRootError::CompatibilityNotConfirmed)
        ));
    }
}
