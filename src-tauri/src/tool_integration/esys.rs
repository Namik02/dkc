//! E-Sys integration (section 4.3).
//!
//! E-Sys is proprietary BMW-associated software. DyNamik never bundles,
//! redistributes or embeds it, and never invents undocumented CLI
//! switches or APIs for it — see docs/THIRD_PARTY_SOURCES.md. The only
//! supported integration shape is: detect a separately, legitimately
//! obtained installation; launch it; guide the user through its own
//! manual workflows; monitor/validate the files it exports.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EsysDetectionResult {
    NotDetected,
    Detected { install_path: String },
}

/// PLACEHOLDER — Phase 3. Real implementation should check the
/// user-provided path from Settings (and/or common install locations)
/// for E-Sys's actual executable, not assume presence.
pub fn detect(configured_path: Option<&str>) -> EsysDetectionResult {
    match configured_path {
        Some(_path) => {
            // TODO(Phase 3): actually verify the executable exists at
            // this path before reporting Detected.
            EsysDetectionResult::NotDetected
        }
        None => EsysDetectionResult::NotDetected,
    }
}

/// PLACEHOLDER — Phase 3. Launching E-Sys and guiding the backup /
/// restoration workflow requires user interaction at several points
/// (section 4.3 explicitly forbids assuming it can run invisibly); this
/// will return clear step-by-step instructions rather than attempt to
/// drive E-Sys's UI programmatically unless a documented, supported
/// automation surface is confirmed to exist.
pub fn launch() -> Result<(), String> {
    Err("E-Sys launch integration is not implemented yet (Phase 3)".into())
}
