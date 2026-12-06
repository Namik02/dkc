//! E-Sys integration (section 4.3).
//!
//! E-Sys is proprietary BMW-associated software. DyNamik never bundles,
//! redistributes or embeds it, and never invents undocumented CLI
//! switches or APIs for it — see docs/THIRD_PARTY_SOURCES.md. The only
//! supported integration shape is real but deliberately narrow:
//!
//! 1. **Detection** — check whether a user-provided path points at an
//!    existing executable (or a directory containing one matching a
//!    common E-Sys naming pattern). This is a plain filesystem check,
//!    nothing proprietary.
//! 2. **Launch** — start that executable via the OS, exactly as if the
//!    user had double-clicked it themselves. DyNamik does not drive
//!    E-Sys's UI, does not read its memory, and does not call into it
//!    programmatically — section 4.3 explicitly says not to assume it
//!    can be operated invisibly, and this implementation doesn't try.
//! 3. **Guidance** — plain-language instructions telling the customer
//!    what to do *inside* E-Sys (read/save FA, SVT, CAFD/NCD; restore
//!    coding). These are deliberately high-level rather than exact
//!    menu paths, because E-Sys's UI differs between versions and DyNamik
//!    has no authoritative, version-specific documentation to draw exact
//!    click-steps from — inventing precise menu text here would be
//!    exactly the kind of guess section 10 prohibits. The guidance tells
//!    the customer to confirm exact steps against their own E-Sys
//!    version's documentation.
//! 4. **Restoration guard** — real gating logic (not UI-only) requiring
//!    a verified backup, a VIN match between that backup and the
//!    currently connected vehicle, and explicit user confirmation before
//!    DyNamik will consider a coding-restore step allowed to proceed.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

// Note: `rename_all` on an enum renames variant names, not the fields
// inside struct variants — each variant with fields gets its own
// `rename_all` so "NotFound"/"Detected" stay as-is (matching ScanResult's
// convention elsewhere) while their inner fields become camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EsysDetectionResult {
    NotConfigured,
    #[serde(rename_all = "camelCase")]
    NotFound {
        checked_path: String,
    },
    #[serde(rename_all = "camelCase")]
    Detected {
        install_path: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum EsysError {
    #[error("E-Sys path is not configured")]
    NotConfigured,
    #[error("E-Sys executable not found at the configured path")]
    NotFound,
    #[error("failed to launch E-Sys: {0}")]
    LaunchFailed(#[from] std::io::Error),
}

/// Common E-Sys executable name as referenced across community
/// installation guides. Not an assumption about internal behaviour —
/// just a filename to look for when the configured path is a directory
/// rather than the executable itself.
const COMMON_EXE_NAME: &str = "E-Sys.exe";

/// Checks whether the configured path is a real, existing E-Sys
/// executable, or a directory containing one. Does not execute
/// anything, read version info, or assume compatibility — a pure
/// filesystem existence check.
pub fn detect(configured_path: Option<&str>) -> EsysDetectionResult {
    let Some(path_str) = configured_path else {
        return EsysDetectionResult::NotConfigured;
    };
    let path = Path::new(path_str);

    if path.is_file() {
        return EsysDetectionResult::Detected {
            install_path: path.to_string_lossy().into_owned(),
        };
    }

    if path.is_dir() {
        let candidate = path.join(COMMON_EXE_NAME);
        if candidate.is_file() {
            return EsysDetectionResult::Detected {
                install_path: candidate.to_string_lossy().into_owned(),
            };
        }
    }

    EsysDetectionResult::NotFound {
        checked_path: path_str.to_string(),
    }
}

/// Launches E-Sys exactly as the OS would if the user double-clicked it
/// — no arguments, no automation, no assumption that it starts
/// non-interactively. The customer completes the actual backup/restore
/// steps themselves inside the application that opens.
pub fn launch(configured_path: Option<&str>) -> Result<Child, EsysError> {
    match detect(configured_path) {
        EsysDetectionResult::NotConfigured => Err(EsysError::NotConfigured),
        EsysDetectionResult::NotFound { .. } => Err(EsysError::NotFound),
        EsysDetectionResult::Detected { install_path } => {
            Command::new(&install_path).spawn().map_err(EsysError::from)
        }
    }
}

/// High-level, deliberately non-specific guidance — see the module-level
/// doc comment for why this doesn't attempt exact menu paths.
pub const BACKUP_GUIDANCE: &str = "In E-Sys, use its own vehicle-data read/save functions to \
    export your vehicle's Vehicle Order (FA), ECU configuration (SVT) and coding data \
    (NCD/CAFD). Exact menu steps vary by E-Sys version — check your version's own \
    documentation. Once exported, point DyNamik at each file so it can be copied into a \
    protected backup folder and verified.";

pub const RESTORE_GUIDANCE: &str = "In E-Sys, use its own coding-write/restore functions with \
    the backed-up data DyNamik has verified for this vehicle. Confirm the vehicle connected is \
    the same one the backup was taken from before writing anything — DyNamik checks the VIN \
    matches, but the final write is performed by you, inside E-Sys.";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RestoreGuardError {
    #[error("refused: a verified backup is required before restoring coding")]
    BackupNotVerified,
    #[error("refused: the backup's VIN does not match the connected vehicle")]
    VinMismatch,
    #[error("refused: explicit user confirmation is required before writing coding data")]
    ConfirmationMissing,
}

/// Real gating logic for Stage 5 (Restore coding). Mirrors
/// `tool_integration::ssh_root::SshRootSession::guard_flash` in spirit:
/// this is enforced here, not only suggested by the UI.
pub fn guard_restore(
    backup_verified: bool,
    backup_vin: &str,
    connected_vin: &str,
    user_confirmed: bool,
) -> Result<(), RestoreGuardError> {
    if !backup_verified {
        return Err(RestoreGuardError::BackupNotVerified);
    }
    if backup_vin != connected_vin {
        return Err(RestoreGuardError::VinMismatch);
    }
    if !user_confirmed {
        return Err(RestoreGuardError::ConfirmationMissing);
    }
    Ok(())
}

/// Used by Settings to offer a starting point when no path is configured
/// yet — these are plausible default install locations, not a claim that
/// E-Sys is installed there. Detection still requires the file to
/// actually exist.
pub fn common_install_locations() -> Vec<PathBuf> {
    let mut locations = Vec::new();
    for program_files_env in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Ok(base) = std::env::var(program_files_env) {
            locations.push(PathBuf::from(base).join("E-Sys"));
        }
    }
    locations
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn not_configured_when_no_path_given() {
        assert!(matches!(detect(None), EsysDetectionResult::NotConfigured));
    }

    #[test]
    fn not_found_for_nonexistent_path() {
        let result = detect(Some("/nonexistent/path/E-Sys.exe"));
        assert!(matches!(result, EsysDetectionResult::NotFound { .. }));
    }

    #[test]
    fn detects_direct_file_path() {
        let dir = std::env::temp_dir().join(format!("dynamik_test_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("E-Sys.exe");
        fs::write(&exe, b"fake").unwrap();

        let result = detect(Some(exe.to_str().unwrap()));
        assert!(matches!(result, EsysDetectionResult::Detected { .. }));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_exe_inside_directory() {
        let dir = std::env::temp_dir().join(format!("dynamik_test_dir_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("E-Sys.exe"), b"fake").unwrap();

        let result = detect(Some(dir.to_str().unwrap()));
        assert!(matches!(result, EsysDetectionResult::Detected { .. }));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn launch_refuses_without_detection() {
        let result = launch(None);
        assert!(matches!(result, Err(EsysError::NotConfigured)));
    }

    #[test]
    fn restore_guard_requires_verified_backup() {
        let result = guard_restore(false, "VIN1", "VIN1", true);
        assert_eq!(result, Err(RestoreGuardError::BackupNotVerified));
    }

    #[test]
    fn restore_guard_requires_matching_vin() {
        let result = guard_restore(true, "VIN1", "VIN2", true);
        assert_eq!(result, Err(RestoreGuardError::VinMismatch));
    }

    #[test]
    fn restore_guard_requires_explicit_confirmation() {
        let result = guard_restore(true, "VIN1", "VIN1", false);
        assert_eq!(result, Err(RestoreGuardError::ConfirmationMissing));
    }

    #[test]
    fn restore_guard_passes_when_all_conditions_met() {
        let result = guard_restore(true, "VIN1", "VIN1", true);
        assert!(result.is_ok());
    }
}
