//! Wrapper around the upstream `mgu-store` project (section 4.7).
//!
//! Source: https://github.com/robertnisipeanu/mgu-store (GPL-3.0-or-later).
//! See docs/THIRD_PARTY_SOURCES.md for the documented installer
//! (`install.ps1` on Windows, or the Node.js `mgu-install.js`
//! alternative; `first-install --identity <key>` plus `--host`/`--port`,
//! `--no-restart-prompt`, etc.) this wrapper is scoped to — no invented
//! flags.
//!
//! Per section 4.7, DyNamik invokes the upstream installer as a separate,
//! identifiable component rather than reimplementing it. The
//! bundle-vs-fetch-at-install-time decision affects GPL-3.0 obligations
//! and is explicitly left unresolved pending legal review (section 9) —
//! this module assumes a separately-obtained local copy of the installer
//! script (the user points DyNamik at it, same pattern as E-Sys and
//! SSH-root), and does not fetch or bundle mgu-store itself.
//!
//! Real as of Phase 5:
//! - **Detection** — either `install.ps1` (run via a real PATH lookup for
//!   `pwsh`/`powershell`) or `mgu-install.js` (run via a real PATH lookup
//!   for `node`), mirroring the two shapes the README documents.
//! - **Preconditions** (section 4.7 steps 1-4) — real checks: confirmed
//!   `CompatibilityStatus::Compatible`, an SSH key actually provisioned
//!   for this VIN (`ssh_manager::KeyStatus::Provisioned`), and a real TCP
//!   reachability check against the head unit (reusing
//!   `ssh_manager::validate_connectivity` — the same plain port check
//!   used for SSH, since mgu-store's prerequisite is "a route to the
//!   head unit's SSH," not a separate protocol).
//! - **Install** — on `Ready`, writes the stored key out to a short-lived
//!   temp file (the installer takes a file path, not key bytes; the
//!   OS credential store doesn't), runs
//!   `first-install --identity <temp-key-path> --host <ip> --port <port>
//!   --no-restart-prompt` against the real subprocess, and always deletes
//!   the temp key file afterwards — success or failure — via an RAII
//!   guard, not a step that can be skipped by an early return.
//!   `--no-restart-prompt` is passed because DyNamik spawns the installer
//!   non-interactively (no terminal for its own "Restart now? [y/N]"
//!   prompt to read from); per the upstream README, the customer must
//!   still manually restart the head unit afterwards for the Store tile
//!   to appear — DyNamik does not invent a remote-restart capability the
//!   README doesn't document.

use crate::compatibility::CompatibilityStatus;
use crate::ssh_manager::{self, KeyStatus, SecretStore};
use crate::tool_integration::ToolExecutionResult;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MguStorePrecondition {
    SshRootNotVerified,
    SshIdentityMissing,
    HeadUnitUnreachable,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MguStoreToolKind {
    /// `install.ps1`, run via a discovered `pwsh`/`powershell`.
    PowerShellScript,
    /// `mgu-install.js`, run via a discovered `node`.
    NodeScript,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MguStoreDetectionResult {
    NotConfigured,
    #[serde(rename_all = "camelCase")]
    NotFound {
        checked_path: String,
    },
    #[serde(rename_all = "camelCase")]
    InterpreterNotFound {
        tool_path: String,
        kind: MguStoreToolKind,
    },
    #[serde(rename_all = "camelCase")]
    Detected {
        tool_path: String,
        kind: MguStoreToolKind,
        interpreter: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum MguStoreError {
    #[error("the mgu-store installer is not configured")]
    NotConfigured,
    #[error("the mgu-store installer was not found at the configured path")]
    NotFound,
    #[error("the installer script was found, but no usable PowerShell/Node interpreter was found on PATH")]
    InterpreterNotFound,
    #[error("preconditions not met: {0:?}")]
    PreconditionsNotMet(MguStorePrecondition),
    #[error("no SSH key is available for this VIN even though preconditions reported Ready")]
    IdentityUnavailable,
    #[error("failed to write temporary identity file: {0}")]
    TempKeyWrite(std::io::Error),
    #[error("failed to launch the mgu-store installer: {0}")]
    LaunchFailed(#[from] std::io::Error),
    #[error("credential store error: {0}")]
    Store(String),
}

impl From<ssh_manager::SshManagerError> for MguStoreError {
    fn from(e: ssh_manager::SshManagerError) -> Self {
        MguStoreError::Store(e.to_string())
    }
}

const DEFAULT_PS1_NAME: &str = "install.ps1";
const DEFAULT_JS_NAME: &str = "mgu-install.js";

/// Checks for either supported distribution shape, exactly like
/// `ssh_root::detect` does for its two shapes.
pub fn detect(configured_path: Option<&str>) -> MguStoreDetectionResult {
    let Some(path_str) = configured_path else {
        return MguStoreDetectionResult::NotConfigured;
    };
    let path = Path::new(path_str);

    let Some((resolved_path, kind)) = resolve_candidate(path) else {
        return MguStoreDetectionResult::NotFound {
            checked_path: path_str.to_string(),
        };
    };

    match find_interpreter(kind) {
        Some(interpreter) => MguStoreDetectionResult::Detected {
            tool_path: resolved_path.to_string_lossy().into_owned(),
            kind,
            interpreter,
        },
        None => MguStoreDetectionResult::InterpreterNotFound {
            tool_path: resolved_path.to_string_lossy().into_owned(),
            kind,
        },
    }
}

fn resolve_candidate(path: &Path) -> Option<(PathBuf, MguStoreToolKind)> {
    if path.is_file() {
        let kind = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("js"))
        {
            MguStoreToolKind::NodeScript
        } else {
            MguStoreToolKind::PowerShellScript
        };
        return Some((path.to_path_buf(), kind));
    }
    if path.is_dir() {
        let ps1 = path.join(DEFAULT_PS1_NAME);
        if ps1.is_file() {
            return Some((ps1, MguStoreToolKind::PowerShellScript));
        }
        let js = path.join(DEFAULT_JS_NAME);
        if js.is_file() {
            return Some((js, MguStoreToolKind::NodeScript));
        }
    }
    None
}

/// Real PATH lookup, same approach as `ssh_root::find_python_interpreter`
/// — actually invokes each candidate rather than assuming it's present.
fn find_interpreter(kind: MguStoreToolKind) -> Option<String> {
    let candidates: &[&str] = match kind {
        MguStoreToolKind::PowerShellScript => &["pwsh", "powershell"],
        MguStoreToolKind::NodeScript => &["node"],
    };
    for candidate in candidates {
        let probe = match kind {
            MguStoreToolKind::PowerShellScript => Command::new(candidate)
                .args(["-NoProfile", "-Command", "exit 0"])
                .output(),
            MguStoreToolKind::NodeScript => Command::new(candidate).arg("--version").output(),
        };
        if probe.map(|o| o.status.success()).unwrap_or(false) {
            return Some(candidate.to_string());
        }
    }
    None
}

/// Section 4.7 step list 1-4, all real: confirmed compatibility, a
/// provisioned SSH key for this VIN, and a live TCP reachability check
/// against the head unit — in that order, the first unmet one wins.
pub fn check_preconditions(
    compatibility: &CompatibilityStatus,
    key_status: &KeyStatus,
    head_unit_ip: &str,
    head_unit_port: u16,
) -> MguStorePrecondition {
    if *compatibility != CompatibilityStatus::Compatible {
        return MguStorePrecondition::SshRootNotVerified;
    }
    if !matches!(key_status, KeyStatus::Provisioned { .. }) {
        return MguStorePrecondition::SshIdentityMissing;
    }
    if ssh_manager::validate_connectivity(head_unit_ip, head_unit_port, Duration::from_millis(1500))
        .is_err()
    {
        return MguStorePrecondition::HeadUnitUnreachable;
    }
    MguStorePrecondition::Ready
}

/// Deletes its file on drop, so the identity never outlives the single
/// subprocess call it was written for — cleanup runs whether `install`
/// returns success, failure, or an error partway through.
struct TempKeyFile(PathBuf);

impl Drop for TempKeyFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Runs the real installer. Requires `check_preconditions` to already
/// report `Ready` — re-checked here, not trusted from a stale caller.
pub fn install(
    detected: &MguStoreDetectionResult,
    store: &impl SecretStore,
    vin: &str,
    compatibility: &CompatibilityStatus,
    head_unit_ip: &str,
    head_unit_port: u16,
) -> Result<ToolExecutionResult, MguStoreError> {
    let key_status = ssh_manager::current_key_status(store, vin);
    let precondition =
        check_preconditions(compatibility, &key_status, head_unit_ip, head_unit_port);
    if precondition != MguStorePrecondition::Ready {
        return Err(MguStoreError::PreconditionsNotMet(precondition));
    }

    let key_text = store.get(vin)?.ok_or(MguStoreError::IdentityUnavailable)?;

    let temp_path = std::env::temp_dir().join(format!(
        "dynamik_mgu_identity_{}_{}",
        std::process::id(),
        vin.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
    ));
    fs::write(&temp_path, &key_text).map_err(MguStoreError::TempKeyWrite)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&temp_path, fs::Permissions::from_mode(0o600));
    }
    let _cleanup = TempKeyFile(temp_path.clone());

    let mut cmd = build_command(detected, &temp_path, head_unit_ip, head_unit_port)?;
    let output = cmd.output()?;
    Ok(ToolExecutionResult {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code(),
        success: output.status.success(),
    })
    // `_cleanup` drops here, deleting the temp key file regardless of
    // the outcome above.
}

fn build_command(
    detected: &MguStoreDetectionResult,
    identity_path: &Path,
    host: &str,
    port: u16,
) -> Result<Command, MguStoreError> {
    let (tool_path, kind, interpreter) = match detected {
        MguStoreDetectionResult::NotConfigured => return Err(MguStoreError::NotConfigured),
        MguStoreDetectionResult::NotFound { .. } => return Err(MguStoreError::NotFound),
        MguStoreDetectionResult::InterpreterNotFound { .. } => {
            return Err(MguStoreError::InterpreterNotFound)
        }
        MguStoreDetectionResult::Detected {
            tool_path,
            kind,
            interpreter,
        } => (tool_path, kind, interpreter),
    };

    let args = [
        "first-install".to_string(),
        "--identity".to_string(),
        identity_path.to_string_lossy().into_owned(),
        "--host".to_string(),
        host.to_string(),
        "--port".to_string(),
        port.to_string(),
        "--no-restart-prompt".to_string(),
    ];

    let mut cmd = match kind {
        MguStoreToolKind::PowerShellScript => {
            let mut c = Command::new(interpreter);
            c.args(["-NoProfile", "-File", tool_path]);
            c
        }
        MguStoreToolKind::NodeScript => {
            let mut c = Command::new(interpreter);
            c.arg(tool_path);
            c
        }
    };
    cmd.args(args);
    Ok(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct FakeStore {
        entries: RefCell<HashMap<String, String>>,
    }

    impl SecretStore for FakeStore {
        fn set(&self, account: &str, secret: &str) -> Result<(), ssh_manager::SshManagerError> {
            self.entries
                .borrow_mut()
                .insert(account.to_string(), secret.to_string());
            Ok(())
        }
        fn get(&self, account: &str) -> Result<Option<String>, ssh_manager::SshManagerError> {
            Ok(self.entries.borrow().get(account).cloned())
        }
        fn delete(&self, account: &str) -> Result<(), ssh_manager::SshManagerError> {
            self.entries.borrow_mut().remove(account);
            Ok(())
        }
    }

    #[test]
    fn not_configured_when_no_path_given() {
        assert!(matches!(
            detect(None),
            MguStoreDetectionResult::NotConfigured
        ));
    }

    #[test]
    fn not_found_for_nonexistent_path() {
        let result = detect(Some("/nonexistent/install.ps1"));
        assert!(matches!(result, MguStoreDetectionResult::NotFound { .. }));
    }

    #[test]
    fn detects_js_installer_via_real_node_lookup() {
        let dir = std::env::temp_dir().join(format!("dynamik_mgu_js_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("mgu-install.js");
        fs::write(&script, b"console.log('ok');").unwrap();

        let result = detect(Some(script.to_str().unwrap()));
        // Node is known to be present in this build/dev environment
        // (the frontend is built with it), so this should resolve to
        // Detected rather than InterpreterNotFound.
        assert!(matches!(
            result,
            MguStoreDetectionResult::Detected {
                kind: MguStoreToolKind::NodeScript,
                ..
            }
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn preconditions_require_compatible_status_first() {
        let result = check_preconditions(
            &CompatibilityStatus::NotVerified,
            &KeyStatus::Provisioned {
                fingerprint: "x".into(),
            },
            "127.0.0.1",
            1,
        );
        assert_eq!(result, MguStorePrecondition::SshRootNotVerified);
    }

    #[test]
    fn preconditions_require_provisioned_key_second() {
        let result = check_preconditions(
            &CompatibilityStatus::Compatible,
            &KeyStatus::NotProvisioned,
            "127.0.0.1",
            1,
        );
        assert_eq!(result, MguStorePrecondition::SshIdentityMissing);
    }

    #[test]
    fn preconditions_require_reachable_head_unit_third() {
        // Port 1 on loopback never accepts connections.
        let result = check_preconditions(
            &CompatibilityStatus::Compatible,
            &KeyStatus::Provisioned {
                fingerprint: "x".into(),
            },
            "127.0.0.1",
            1,
        );
        assert_eq!(result, MguStorePrecondition::HeadUnitUnreachable);
    }

    #[test]
    fn install_refuses_without_compatible_status() {
        let store = FakeStore::default();
        let result = install(
            &MguStoreDetectionResult::NotConfigured,
            &store,
            "WBA1",
            &CompatibilityStatus::NotVerified,
            "127.0.0.1",
            1,
        );
        assert!(matches!(
            result,
            Err(MguStoreError::PreconditionsNotMet(
                MguStorePrecondition::SshRootNotVerified
            ))
        ));
    }

    #[test]
    fn install_runs_real_node_script_and_cleans_up_identity_file() {
        let store = FakeStore::default();
        store.set("WBA1", "fake-private-key-material").unwrap();

        // A TCP listener standing in for the reachable head unit —
        // check_preconditions only needs the port to accept a
        // connection, not speak any particular protocol.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        // Accept (and immediately drop) one connection in the background
        // so `validate_connectivity`'s connect() call succeeds.
        std::thread::spawn(move || {
            let _ = listener.accept();
        });

        let dir = std::env::temp_dir().join(format!("dynamik_mgu_install_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("mgu-install.js");
        // Echoes its args so the test can assert the real argv built,
        // and exits 0 so `success` is real rather than assumed.
        fs::write(
            &script,
            b"console.log('ARGS:' + process.argv.slice(2).join(' ')); process.exit(0);",
        )
        .unwrap();

        let detected = detect(Some(script.to_str().unwrap()));
        assert!(matches!(
            detected,
            MguStoreDetectionResult::Detected {
                kind: MguStoreToolKind::NodeScript,
                ..
            }
        ));

        let result = install(
            &detected,
            &store,
            "WBA1",
            &CompatibilityStatus::Compatible,
            &addr.ip().to_string(),
            addr.port(),
        )
        .expect("install should succeed against the fake listener and real node script");

        assert!(result.success);
        assert!(result.stdout.contains("first-install"));
        assert!(result.stdout.contains("--identity"));
        assert!(result.stdout.contains("--no-restart-prompt"));

        // The temp identity file must not survive past the call.
        let leftover =
            std::env::temp_dir().join(format!("dynamik_mgu_identity_{}_WBA1", std::process::id()));
        assert!(!leftover.exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
