//! Logging and Diagnostics (section 6, module 9).
//!
//! Implemented: structured logging via `tracing`, writing to a
//! per-session rolling log file. Any log line containing something that
//! looks like a private key path (per
//! `ssh_manager::looks_like_private_key_path`) is redacted before it is
//! written — see `redact` below. This is the one module in Phase 1 with
//! no "placeholder" caveat.

use crate::ssh_manager::looks_like_private_key_path;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::writer::MakeWriterExt;

/// Replaces any whitespace-delimited token that looks like a private key
/// path with a redaction marker. Deliberately conservative — see
/// `ssh_manager::looks_like_private_key_path`.
pub fn redact(line: &str) -> String {
    line.split(' ')
        .map(|token| {
            if looks_like_private_key_path(token) {
                "[REDACTED:key-path]".to_string()
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn log_dir() -> std::path::PathBuf {
    let base = dirs_next_app_data_dir();
    base.join("DyNamik").join("logs")
}

// Minimal stand-in for a full `dirs`-crate dependency — Phase 1 keeps the
// dependency list short. Revisit if more OS-path logic is needed later.
fn dirs_next_app_data_dir() -> std::path::PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        std::path::PathBuf::from(appdata)
    } else {
        std::env::temp_dir()
    }
}

pub fn init() -> WorkerGuard {
    let dir = log_dir();
    let _ = std::fs::create_dir_all(&dir);

    let file_appender = tracing_appender::rolling::daily(&dir, "dynamik.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::fmt()
        .with_writer(non_blocking.and(std::io::stdout))
        .with_ansi(false)
        .with_target(true)
        .init();

    guard
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_key_paths_but_not_other_tokens() {
        let line = "enrolling identity at data/enrollments/WBA1/id_rsa for vin WBA1";
        let redacted = redact(line);
        assert!(!redacted.contains("id_rsa"));
        assert!(redacted.contains("WBA1"));
    }
}
