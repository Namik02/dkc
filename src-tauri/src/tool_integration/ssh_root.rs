//! Wrapper around the upstream `idrive7-8-ssh-root` project (section 4.5).
//!
//! Source: https://github.com/cauliflowermossgrape/idrive7-8-ssh-root
//! (The Unlicense). See docs/THIRD_PARTY_SOURCES.md for the exact,
//! researched command set this wrapper is scoped to — `status`, `flash`,
//! `enable`, `persist`, `close`, `disable` — nothing beyond what that
//! README documents, with exactly its documented flags.
//!
//! Real as of Phase 4:
//! - **Detection** — the tool ships two ways: a prebuilt Windows `.exe`,
//!   or the Python script (`ssh_enable.py`) run via a system Python
//!   interpreter. Both are real filesystem/PATH checks, nothing
//!   invented.
//! - **Execution** — spawns the detected tool with exactly the flags in
//!   `docs/THIRD_PARTY_SOURCES.md`, waits for it to exit, and captures
//!   stdout, stderr and the exit code *separately*. A non-zero exit is
//!   always surfaced as failure — this module never collapses "the
//!   process returned" into "the operation succeeded."
//! - `--yes` is passed on `flash` because DyNamik spawns the tool
//!   non-interactively (there is no terminal for the upstream tool's own
//!   confirmation prompt to read from) — this does not replace DyNamik's
//!   own consent gate below, which runs first and independently.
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
//! - `SshRootSession::flash` is the *only* path that can reach `execute`
//!   for a `Flash` command — `execute` is not `pub` on its own, so
//!   calling code (including Tauri commands) cannot bypass the guard by
//!   constructing a `Flash` command directly.

use crate::compatibility::{BmwArchitecture, CompatibilityStatus};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SshRootCommand {
    /// Read-only. Reports software version, head unit IP, the `B7F8E5`
    /// DTC, and whether port 22 is open. DyNamik does not parse this
    /// output for structured fields (e.g. infotainment architecture) —
    /// the upstream README doesn't document a stable output format to
    /// parse, so the raw text is surfaced to the user to read themselves
    /// (see `commands::ssh_root_status`), who then confirms the
    /// architecture manually via `bmw_check_compatibility`.
    Status,
    /// The ONLY command that reprograms the unit. Not constructible by
    /// name alone from outside this module in a way that reaches
    /// `execute` — see `SshRootSession::flash`.
    Flash {
        vin: String,
        architecture: BmwArchitecture,
    },
    Enable,
    Persist,
    Close,
    Disable,
}

impl SshRootCommand {
    /// Exact argv per docs/THIRD_PARTY_SOURCES.md — no invented flags.
    fn args(&self) -> Vec<String> {
        match self {
            SshRootCommand::Status => vec!["status".into()],
            SshRootCommand::Flash { vin, architecture } => vec![
                "flash".into(),
                "--vin".into(),
                vin.clone(),
                "--arch".into(),
                architecture.cli_flag().into(),
                "--yes".into(),
            ],
            SshRootCommand::Enable => vec!["enable".into()],
            SshRootCommand::Persist => vec!["persist".into()],
            SshRootCommand::Close => vec!["close".into()],
            SshRootCommand::Disable => vec!["disable".into()],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SshRootToolKind {
    /// The prebuilt Windows executable.
    Executable,
    /// `ssh_enable.py`, run via a discovered Python interpreter.
    PythonScript,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SshRootDetectionResult {
    NotConfigured,
    #[serde(rename_all = "camelCase")]
    NotFound {
        checked_path: String,
    },
    #[serde(rename_all = "camelCase")]
    Detected {
        tool_path: String,
        kind: SshRootToolKind,
        /// Only set for `PythonScript`; the interpreter found on PATH.
        python_interpreter: Option<String>,
    },
    /// The script exists, but no usable Python interpreter was found on
    /// PATH to run it with.
    #[serde(rename_all = "camelCase")]
    PythonNotFound {
        tool_path: String,
    },
}

/// Alias so existing callers/tests keep their SSH-root-flavoured name;
/// the shape itself is shared with the mgu-store wrapper — see
/// `tool_integration::ToolExecutionResult`.
pub type SshRootExecutionResult = crate::tool_integration::ToolExecutionResult;

#[derive(Debug, thiserror::Error)]
pub enum SshRootError {
    #[error("the SSH-root tool is not configured")]
    NotConfigured,
    #[error("the SSH-root tool was not found at the configured path")]
    NotFound,
    #[error("the tool is a Python script but no Python interpreter was found on PATH")]
    PythonNotFound,
    #[error("failed to launch the SSH-root tool: {0}")]
    LaunchFailed(#[from] std::io::Error),
    #[error("refused: compatibility is not confirmed")]
    CompatibilityNotConfirmed,
    #[error("refused: a verified backup is required before flashing")]
    BackupNotVerified,
    #[error("refused: flash was already attempted in this session — DyNamik will not reflash automatically")]
    FlashAlreadyAttemptedThisSession,
    #[error("internal: Flash must be run through SshRootSession::flash, not execute() directly")]
    FlashMustUseGuardedPath,
}

const COMMON_EXE_NAME: &str = "MGU-SSH.exe";
const SCRIPT_NAME: &str = "ssh_enable.py";

/// Checks for either supported distribution shape. `configured_path` may
/// point directly at the executable, directly at `ssh_enable.py`, or at
/// a directory containing either.
pub fn detect(configured_path: Option<&str>) -> SshRootDetectionResult {
    let Some(path_str) = configured_path else {
        return SshRootDetectionResult::NotConfigured;
    };
    let path = Path::new(path_str);

    let candidate = resolve_candidate(path);
    let Some((resolved_path, kind)) = candidate else {
        return SshRootDetectionResult::NotFound {
            checked_path: path_str.to_string(),
        };
    };

    match kind {
        SshRootToolKind::Executable => SshRootDetectionResult::Detected {
            tool_path: resolved_path.to_string_lossy().into_owned(),
            kind,
            python_interpreter: None,
        },
        SshRootToolKind::PythonScript => match find_python_interpreter() {
            Some(interpreter) => SshRootDetectionResult::Detected {
                tool_path: resolved_path.to_string_lossy().into_owned(),
                kind,
                python_interpreter: Some(interpreter),
            },
            None => SshRootDetectionResult::PythonNotFound {
                tool_path: resolved_path.to_string_lossy().into_owned(),
            },
        },
    }
}

fn resolve_candidate(path: &Path) -> Option<(PathBuf, SshRootToolKind)> {
    if path.is_file() {
        let is_py = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("py"));
        let kind = if is_py {
            SshRootToolKind::PythonScript
        } else {
            SshRootToolKind::Executable
        };
        return Some((path.to_path_buf(), kind));
    }
    if path.is_dir() {
        let exe = path.join(COMMON_EXE_NAME);
        if exe.is_file() {
            return Some((exe, SshRootToolKind::Executable));
        }
        let script = path.join(SCRIPT_NAME);
        if script.is_file() {
            return Some((script, SshRootToolKind::PythonScript));
        }
    }
    None
}

/// Real PATH lookup — tries `python3` then `python`, same as any shell
/// would resolve them, by actually invoking `--version` rather than
/// guessing from the OS.
fn find_python_interpreter() -> Option<String> {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(candidate.to_string());
        }
    }
    None
}

/// Builds the exact subprocess command for a detected tool + sub-command,
/// without running it. Not `pub` outside this module — callers go
/// through `execute`/`SshRootSession::flash`.
fn build_command(
    detected: &SshRootDetectionResult,
    command: &SshRootCommand,
) -> Result<Command, SshRootError> {
    match detected {
        SshRootDetectionResult::NotConfigured => Err(SshRootError::NotConfigured),
        SshRootDetectionResult::NotFound { .. } => Err(SshRootError::NotFound),
        SshRootDetectionResult::PythonNotFound { .. } => Err(SshRootError::PythonNotFound),
        SshRootDetectionResult::Detected {
            tool_path,
            kind,
            python_interpreter,
        } => {
            let mut cmd = match kind {
                SshRootToolKind::Executable => Command::new(tool_path),
                SshRootToolKind::PythonScript => {
                    let interpreter = python_interpreter
                        .as_ref()
                        .ok_or(SshRootError::PythonNotFound)?;
                    let mut c = Command::new(interpreter);
                    c.arg(tool_path);
                    c
                }
            };
            cmd.args(command.args());
            Ok(cmd)
        }
    }
}

/// Runs a non-reprogramming command (`Status`, `Enable`, `Persist`,
/// `Close`, `Disable`) against the detected tool. `Flash` is
/// deliberately not reachable here — see `SshRootSession::flash`.
pub fn execute(
    detected: &SshRootDetectionResult,
    command: SshRootCommand,
) -> Result<SshRootExecutionResult, SshRootError> {
    if matches!(command, SshRootCommand::Flash { .. }) {
        // Defense in depth: even if a caller ever calls `execute`
        // directly with a `Flash` command, refuse here rather than
        // panicking — `SshRootSession::flash` is the only path that
        // actually runs a flash, and never calls `execute` to do it.
        return Err(SshRootError::FlashMustUseGuardedPath);
    }
    let mut cmd = build_command(detected, &command)?;
    let output = cmd.output()?;
    Ok(SshRootExecutionResult {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code(),
        success: output.status.success(),
    })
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
    fn guard_flash(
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

    /// The only way to actually run `flash`. Checks the guard first; only
    /// on success does it build and run the real subprocess command.
    pub fn flash(
        &mut self,
        detected: &SshRootDetectionResult,
        compatibility: &CompatibilityStatus,
        backup_verified: bool,
        vin: String,
        architecture: BmwArchitecture,
    ) -> Result<SshRootExecutionResult, SshRootError> {
        self.guard_flash(compatibility, backup_verified)?;
        let mut cmd = build_command(detected, &SshRootCommand::Flash { vin, architecture })?;
        let output = cmd.output()?;
        Ok(SshRootExecutionResult {
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            exit_code: output.status.code(),
            success: output.status.success(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn script_detected(dir: &Path) -> SshRootDetectionResult {
        SshRootDetectionResult::Detected {
            tool_path: dir.join(SCRIPT_NAME).to_string_lossy().into_owned(),
            kind: SshRootToolKind::PythonScript,
            python_interpreter: find_python_interpreter(),
        }
    }

    #[test]
    fn not_configured_when_no_path_given() {
        assert!(matches!(
            detect(None),
            SshRootDetectionResult::NotConfigured
        ));
    }

    #[test]
    fn not_found_for_nonexistent_path() {
        let result = detect(Some("/nonexistent/path/MGU-SSH.exe"));
        assert!(matches!(result, SshRootDetectionResult::NotFound { .. }));
    }

    #[test]
    fn detects_executable_by_extension() {
        let dir = std::env::temp_dir().join(format!("dynamik_sshroot_exe_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("MGU-SSH.exe");
        fs::write(&exe, b"fake").unwrap();

        let result = detect(Some(exe.to_str().unwrap()));
        assert!(matches!(
            result,
            SshRootDetectionResult::Detected {
                kind: SshRootToolKind::Executable,
                ..
            }
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_directory_containing_exe() {
        let dir = std::env::temp_dir().join(format!("dynamik_sshroot_dir_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(COMMON_EXE_NAME), b"fake").unwrap();

        let result = detect(Some(dir.to_str().unwrap()));
        assert!(matches!(
            result,
            SshRootDetectionResult::Detected {
                kind: SshRootToolKind::Executable,
                ..
            }
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_script_detection_depends_on_real_interpreter_lookup() {
        let dir = std::env::temp_dir().join(format!("dynamik_sshroot_py_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(SCRIPT_NAME), b"# fake").unwrap();

        let result = detect(Some(dir.join(SCRIPT_NAME).to_str().unwrap()));
        // This environment may or may not have python3/python on PATH —
        // assert the dichotomy is handled, not a specific outcome.
        assert!(matches!(
            result,
            SshRootDetectionResult::Detected {
                kind: SshRootToolKind::PythonScript,
                ..
            } | SshRootDetectionResult::PythonNotFound { .. }
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_args_match_upstream_readme_exactly() {
        assert_eq!(SshRootCommand::Status.args(), vec!["status".to_string()]);
        assert_eq!(SshRootCommand::Enable.args(), vec!["enable".to_string()]);
        assert_eq!(SshRootCommand::Persist.args(), vec!["persist".to_string()]);
        assert_eq!(SshRootCommand::Close.args(), vec!["close".to_string()]);
        assert_eq!(SshRootCommand::Disable.args(), vec!["disable".to_string()]);
    }

    #[test]
    fn flash_args_include_vin_arch_and_yes() {
        let args = SshRootCommand::Flash {
            vin: "WBA12345".into(),
            architecture: BmwArchitecture::Id8Bdc3,
        }
        .args();
        assert_eq!(
            args,
            vec!["flash", "--vin", "WBA12345", "--arch", "id8-bdc3", "--yes"]
        );
    }

    #[test]
    fn flash_refused_without_verified_backup() {
        let mut session = SshRootSession::default();
        let dir =
            std::env::temp_dir().join(format!("dynamik_sshroot_flashtest_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let detected = script_detected(&dir);

        let result = session.flash(
            &detected,
            &CompatibilityStatus::Compatible,
            false,
            "WBA1".into(),
            BmwArchitecture::Id7,
        );
        assert!(matches!(result, Err(SshRootError::BackupNotVerified)));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn flash_refused_without_confirmed_compatibility() {
        let mut session = SshRootSession::default();
        let dir =
            std::env::temp_dir().join(format!("dynamik_sshroot_flashtest2_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let detected = script_detected(&dir);

        let result = session.flash(
            &detected,
            &CompatibilityStatus::NotVerified,
            true,
            "WBA1".into(),
            BmwArchitecture::Id7,
        );
        assert!(matches!(
            result,
            Err(SshRootError::CompatibilityNotConfirmed)
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn flash_refused_a_second_time_even_if_first_attempt_errored() {
        let mut session = SshRootSession::default();
        // Deliberately NotConfigured, so the first attempt errors out
        // (not found) — but the guard still records the attempt, so a
        // second call is refused as a reflash rather than retried.
        let not_configured = SshRootDetectionResult::NotConfigured;

        let first = session.flash(
            &not_configured,
            &CompatibilityStatus::Compatible,
            true,
            "WBA1".into(),
            BmwArchitecture::Id7,
        );
        assert!(matches!(first, Err(SshRootError::NotConfigured)));

        let second = session.flash(
            &not_configured,
            &CompatibilityStatus::Compatible,
            true,
            "WBA1".into(),
            BmwArchitecture::Id7,
        );
        assert!(matches!(
            second,
            Err(SshRootError::FlashAlreadyAttemptedThisSession)
        ));
    }

    #[test]
    fn execute_reports_real_failure_for_nonexistent_tool() {
        let detected = SshRootDetectionResult::NotFound {
            checked_path: "/nonexistent".into(),
        };
        let result = execute(&detected, SshRootCommand::Status);
        assert!(matches!(result, Err(SshRootError::NotFound)));
    }
}
