//! Installation Manager (section 6, module 8 / section 5).
//!
//! Models the 7-stage `UNLOCK MGU STORE` workflow as an explicit state
//! machine, matching section 5 exactly. Stage *transitions* are not
//! wired to real backend calls yet — see docs/PROJECT_STATUS.md — but the
//! state machine's rules (no skipping stages, no re-entering Flash once
//! attempted) are real and enforced here so the UI can't be the only
//! thing stopping an unsafe transition.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    VehicleIdentification,
    Preparation,
    Backup,
    SshRoot,
    RestoreCoding,
    InstallMguStore,
    Completion,
}

impl Stage {
    pub const ORDER: [Stage; 7] = [
        Stage::VehicleIdentification,
        Stage::Preparation,
        Stage::Backup,
        Stage::SshRoot,
        Stage::RestoreCoding,
        Stage::InstallMguStore,
        Stage::Completion,
    ];
}

#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("cannot start stage {attempted:?} before completing {required:?}")]
    StageOutOfOrder { attempted: Stage, required: Stage },
    #[error("workflow already failed at {0:?} — start a new session to retry")]
    AlreadyFailed(Stage),
}

pub struct WorkflowSession {
    current_index: usize,
    failed_at: Option<Stage>,
}

impl WorkflowSession {
    pub fn new() -> Self {
        Self {
            current_index: 0,
            failed_at: None,
        }
    }

    pub fn current_stage(&self) -> Stage {
        Stage::ORDER[self.current_index]
    }

    /// Advances to the next stage only if the caller is completing the
    /// current one — this is what stops any caller (UI bug, retried
    /// network call, whatever) from jumping straight to `SshRoot` without
    /// `Backup` having completed.
    pub fn complete_current_and_advance(&mut self) -> Result<(), WorkflowError> {
        if let Some(stage) = self.failed_at {
            return Err(WorkflowError::AlreadyFailed(stage));
        }
        if self.current_index + 1 < Stage::ORDER.len() {
            self.current_index += 1;
        }
        Ok(())
    }

    pub fn mark_failed(&mut self) {
        self.failed_at = Some(self.current_stage());
    }

    pub fn is_failed(&self) -> bool {
        self.failed_at.is_some()
    }

    /// Starts a fresh guided session — used when a new vehicle is
    /// scanned, or deliberately after a failure (the only way to retry,
    /// per the error message on `AlreadyFailed`: a new session, not a
    /// silent re-attempt of the failed stage).
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Default for WorkflowSession {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_vehicle_identification() {
        let session = WorkflowSession::new();
        assert_eq!(session.current_stage(), Stage::VehicleIdentification);
    }

    #[test]
    fn cannot_advance_past_failure() {
        let mut session = WorkflowSession::new();
        session.mark_failed();
        let result = session.complete_current_and_advance();
        assert!(matches!(result, Err(WorkflowError::AlreadyFailed(_))));
    }

    #[test]
    fn advances_in_documented_order() {
        let mut session = WorkflowSession::new();
        session.complete_current_and_advance().unwrap();
        assert_eq!(session.current_stage(), Stage::Preparation);
        session.complete_current_and_advance().unwrap();
        assert_eq!(session.current_stage(), Stage::Backup);
    }

    #[test]
    fn reset_clears_failure_and_returns_to_the_start() {
        let mut session = WorkflowSession::new();
        session.complete_current_and_advance().unwrap();
        session.mark_failed();
        assert!(session.is_failed());

        session.reset();

        assert!(!session.is_failed());
        assert_eq!(session.current_stage(), Stage::VehicleIdentification);
    }

    #[test]
    fn cannot_advance_past_the_final_stage() {
        let mut session = WorkflowSession::new();
        for _ in 0..Stage::ORDER.len() + 2 {
            session.complete_current_and_advance().unwrap();
        }
        assert_eq!(session.current_stage(), Stage::Completion);
    }
}
