//! Tool Integration Manager (section 6, module 5).
//!
//! Wraps external tools as identifiable, separate components rather than
//! reimplementing them (sections 4.3, 4.5, 4.7). Real as of Phases 3-5
//! for E-Sys, idrive7-8-ssh-root and mgu-store respectively — each
//! submodule invokes exactly the commands documented in
//! `docs/THIRD_PARTY_SOURCES.md`, no invented flags or undocumented
//! behaviour.

use serde::{Deserialize, Serialize};

pub mod esys;
pub mod mgu_store;
pub mod ssh_root;

/// Shared shape for "ran an external CLI tool and captured the result" —
/// used by both the SSH-root wrapper and the mgu-store wrapper so
/// neither module reinvents it. A non-zero exit is always `success:
/// false`; this struct never collapses "the process returned" into "the
/// operation succeeded."
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub success: bool,
}
