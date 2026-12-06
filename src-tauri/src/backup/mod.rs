//! Backup Manager (section 6, module 6 / section 4.4).
//!
//! E-Sys's own export file formats aren't publicly documented (see
//! docs/THIRD_PARTY_SOURCES.md), so DyNamik cannot parse or validate the
//! *semantic* correctness of an FA/SVT/CAFD file — doing so would mean
//! guessing a proprietary format, which section 10 forbids. What DyNamik
//! *can* do for real, and does: manage a dedicated, per-vehicle backup
//! directory; copy in whatever file the customer exported from E-Sys for
//! each required artefact; keep an independent second copy, marked
//! read-only, so the primary copy being touched later can't silently
//! take the only copy with it; and verify file-level integrity (exists,
//! non-empty, SHA-256 matches between the primary and the protected
//! copy). "Verified" in this module means *that*, not "confirmed to be
//! correct BMW coding data" — the UI must not conflate the two, per
//! section 4.4's warning not to claim a backup is complete on weaker
//! grounds than it actually is.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupArtefactKind {
    /// Vehicle Order
    VehicleOrderFa,
    /// ECU configuration
    EcuConfigurationSvt,
    /// Coding data
    CodingDataNcdCafd,
}

impl BackupArtefactKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            BackupArtefactKind::VehicleOrderFa => "Vehicle Order (FA)",
            BackupArtefactKind::EcuConfigurationSvt => "ECU configuration (SVT)",
            BackupArtefactKind::CodingDataNcdCafd => "Coding data (NCD/CAFD)",
        }
    }

    /// Filesystem-safe stem used for the copied file, independent of the
    /// customer's original filename.
    fn file_stem(&self) -> &'static str {
        match self {
            BackupArtefactKind::VehicleOrderFa => "fa",
            BackupArtefactKind::EcuConfigurationSvt => "svt",
            BackupArtefactKind::CodingDataNcdCafd => "cafd_ncd",
        }
    }

    pub fn required_artefacts() -> [BackupArtefactKind; 3] {
        [
            BackupArtefactKind::VehicleOrderFa,
            BackupArtefactKind::EcuConfigurationSvt,
            BackupArtefactKind::CodingDataNcdCafd,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtefactStatus {
    pub kind_name: String,
    pub present: bool,
    /// File-level integrity only (see module docs) — primary and
    /// protected copy both exist with matching SHA-256 and non-zero size.
    pub verified: bool,
    pub sha256: Option<String>,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub vehicle_vin: String,
    pub directory: PathBuf,
    pub artefacts: Vec<ArtefactStatus>,
    pub has_untouched_copy: bool,
}

impl BackupManifest {
    /// A backup counts as verified only when every required artefact is
    /// both present AND file-integrity-verified, and the protected copy
    /// exists. This is the single gate `tool_integration::esys::guard_restore`
    /// and `tool_integration::ssh_root::SshRootSession::guard_flash` check.
    pub fn is_verified(&self) -> bool {
        self.has_untouched_copy
            && BackupArtefactKind::required_artefacts().iter().all(|req| {
                self.artefacts
                    .iter()
                    .any(|a| a.kind_name == req.display_name() && a.present && a.verified)
            })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("source file does not exist or is not a regular file: {0}")]
    SourceNotFound(PathBuf),
    #[error("source file is empty — refusing to back up a zero-byte file")]
    SourceEmpty,
    #[error(
        "a backup for this artefact already exists at {0} — refusing to overwrite automatically"
    )]
    ArtefactAlreadyExists(PathBuf),
    #[error("integrity check failed: the copied file's checksum does not match the source")]
    IntegrityCheckFailed,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Keeps the VIN out of the path in anything but a safe, predictable
/// form — defensive against a malformed/adversarial VIN string being
/// used to escape the backup root.
fn sanitize_vin(vin: &str) -> String {
    vin.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn backup_root() -> PathBuf {
    crate::core::app_data_dir().join("DyNamik").join("backups")
}

pub fn vehicle_backup_dir(vin: &str) -> PathBuf {
    backup_root().join(sanitize_vin(vin))
}

fn primary_dir(vin: &str) -> PathBuf {
    vehicle_backup_dir(vin).join("primary")
}

fn verified_copy_dir(vin: &str) -> PathBuf {
    vehicle_backup_dir(vin).join("verified_copy")
}

fn sha256_of_file(path: &Path) -> Result<String, BackupError> {
    let bytes = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

/// Creates the per-vehicle directory structure (primary + verified_copy)
/// if it doesn't already exist. Safe to call repeatedly.
pub fn ensure_vehicle_dirs(vin: &str) -> Result<(), BackupError> {
    fs::create_dir_all(primary_dir(vin))?;
    fs::create_dir_all(verified_copy_dir(vin))?;
    Ok(())
}

/// Copies `source_path` in as the backup for `kind`, keeping an
/// independent second copy marked read-only. Refuses to silently
/// overwrite an existing backup for the same artefact (section 4.4) —
/// the caller must explicitly remove the old one first if they intend to
/// replace it.
pub fn register_artefact(
    vin: &str,
    kind: BackupArtefactKind,
    source_path: &Path,
) -> Result<ArtefactStatus, BackupError> {
    if !source_path.is_file() {
        return Err(BackupError::SourceNotFound(source_path.to_path_buf()));
    }
    let source_size = fs::metadata(source_path)?.len();
    if source_size == 0 {
        return Err(BackupError::SourceEmpty);
    }

    ensure_vehicle_dirs(vin)?;

    let ext = source_path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let filename = format!("{}{}", kind.file_stem(), ext);

    let primary_dest = primary_dir(vin).join(&filename);
    let copy_dest = verified_copy_dir(vin).join(&filename);

    if primary_dest.exists() || copy_dest.exists() {
        return Err(BackupError::ArtefactAlreadyExists(primary_dest));
    }

    let source_hash = sha256_of_file(source_path)?;

    fs::copy(source_path, &primary_dest)?;
    fs::copy(source_path, &copy_dest)?;

    // Mark the protected copy read-only so the primary being touched
    // later (or a mistaken delete) can't take the only copy with it.
    let mut perms = fs::metadata(&copy_dest)?.permissions();
    perms.set_readonly(true);
    fs::set_permissions(&copy_dest, perms)?;

    let primary_hash = sha256_of_file(&primary_dest)?;
    let copy_hash = sha256_of_file(&copy_dest)?;
    if primary_hash != source_hash || copy_hash != source_hash {
        return Err(BackupError::IntegrityCheckFailed);
    }

    Ok(ArtefactStatus {
        kind_name: kind.display_name().to_string(),
        present: true,
        verified: true,
        sha256: Some(primary_hash),
        size_bytes: Some(source_size),
    })
}

/// Finds a file in `dir` whose stem matches `stem` (any extension, since
/// DyNamik doesn't assume a specific E-Sys export extension).
fn find_by_stem(dir: &Path, stem: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .find_map(|entry| {
            let path = entry.path();
            if path.is_file() && path.file_stem().map(|s| s.to_string_lossy()) == Some(stem.into())
            {
                Some(path)
            } else {
                None
            }
        })
}

/// Re-derives the manifest from what's actually on disk — never trusts a
/// cached "verified" flag from an earlier run, since the underlying
/// files could have changed since.
pub fn load_manifest(vin: &str) -> BackupManifest {
    let primary = primary_dir(vin);
    let copy_dir = verified_copy_dir(vin);

    let artefacts: Vec<ArtefactStatus> = BackupArtefactKind::required_artefacts()
        .into_iter()
        .map(|kind| {
            let Some(primary_path) = find_by_stem(&primary, kind.file_stem()) else {
                return ArtefactStatus {
                    kind_name: kind.display_name().to_string(),
                    present: false,
                    verified: false,
                    sha256: None,
                    size_bytes: None,
                };
            };
            let primary_hash = sha256_of_file(&primary_path).ok();
            let copy_path = find_by_stem(&copy_dir, kind.file_stem());
            let copy_hash = copy_path.as_deref().and_then(|p| sha256_of_file(p).ok());
            let size_bytes = fs::metadata(&primary_path).ok().map(|m| m.len());

            let verified = primary_hash.is_some()
                && copy_hash.is_some()
                && primary_hash == copy_hash
                && size_bytes.map(|s| s > 0).unwrap_or(false);

            ArtefactStatus {
                kind_name: kind.display_name().to_string(),
                present: true,
                verified,
                sha256: primary_hash,
                size_bytes,
            }
        })
        .collect();

    let has_untouched_copy = copy_dir.is_dir()
        && artefacts.iter().any(|a| a.present)
        && artefacts.iter().all(|a| !a.present || a.verified);

    BackupManifest {
        vehicle_vin: vin.to_string(),
        directory: vehicle_backup_dir(vin),
        artefacts,
        has_untouched_copy,
    }
}

/// Human-readable summary for display before any flashing operation
/// (section 4.4's explicit requirement).
pub fn generate_summary(manifest: &BackupManifest) -> String {
    let mut lines = vec![format!("Backup for VIN {}:", manifest.vehicle_vin)];
    for artefact in &manifest.artefacts {
        let status = if artefact.verified {
            "verified"
        } else if artefact.present {
            "present but not verified"
        } else {
            "MISSING"
        };
        lines.push(format!("  - {}: {}", artefact.kind_name, status));
    }
    lines.push(format!(
        "Overall: {}",
        if manifest.is_verified() {
            "READY — all artefacts verified with a protected second copy"
        } else {
            "NOT READY — do not proceed with flashing"
        }
    ));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    /// Isolates each test's backup root under a unique temp directory so
    /// parallel test runs never collide. Rust runs unit tests on multiple
    /// threads by default, and `std::env::set_var` is process-global, so
    /// this also serializes the affected tests via a shared mutex to
    /// avoid one test's env var change leaking into another's.
    fn with_isolated_env<F: FnOnce()>(f: F) {
        use std::sync::Mutex;
        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap();

        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("dynamik_backup_test_{n}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("APPDATA", &dir);
        f();
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn write_fake_export(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn empty_manifest_is_not_verified() {
        with_isolated_env(|| {
            let manifest = load_manifest("TESTVIN1");
            assert!(!manifest.is_verified());
        });
    }

    #[test]
    fn registering_one_artefact_is_still_not_verified() {
        with_isolated_env(|| {
            let src_dir = std::env::temp_dir().join("dynamik_src_a");
            let src = write_fake_export(&src_dir, "export.fa", b"fake FA contents");

            register_artefact("TESTVIN2", BackupArtefactKind::VehicleOrderFa, &src).unwrap();
            let manifest = load_manifest("TESTVIN2");
            assert!(
                !manifest.is_verified(),
                "one artefact must never count as a complete backup"
            );

            let _ = std::fs::remove_dir_all(&src_dir);
        });
    }

    #[test]
    fn registering_all_three_artefacts_is_verified() {
        with_isolated_env(|| {
            let src_dir = std::env::temp_dir().join("dynamik_src_b");
            let fa = write_fake_export(&src_dir, "export.fa", b"fake FA");
            let svt = write_fake_export(&src_dir, "export.svt", b"fake SVT");
            let cafd = write_fake_export(&src_dir, "export.cafd", b"fake CAFD");

            register_artefact("TESTVIN3", BackupArtefactKind::VehicleOrderFa, &fa).unwrap();
            register_artefact("TESTVIN3", BackupArtefactKind::EcuConfigurationSvt, &svt).unwrap();
            register_artefact("TESTVIN3", BackupArtefactKind::CodingDataNcdCafd, &cafd).unwrap();

            let manifest = load_manifest("TESTVIN3");
            assert!(manifest.is_verified());

            let _ = std::fs::remove_dir_all(&src_dir);
        });
    }

    #[test]
    fn refuses_empty_source_file() {
        with_isolated_env(|| {
            let src_dir = std::env::temp_dir().join("dynamik_src_c");
            let empty = write_fake_export(&src_dir, "empty.fa", b"");

            let result = register_artefact("TESTVIN4", BackupArtefactKind::VehicleOrderFa, &empty);
            assert!(matches!(result, Err(BackupError::SourceEmpty)));

            let _ = std::fs::remove_dir_all(&src_dir);
        });
    }

    #[test]
    fn refuses_to_silently_overwrite_existing_backup() {
        with_isolated_env(|| {
            let src_dir = std::env::temp_dir().join("dynamik_src_d");
            let fa = write_fake_export(&src_dir, "export.fa", b"fake FA v1");

            register_artefact("TESTVIN5", BackupArtefactKind::VehicleOrderFa, &fa).unwrap();
            let second = register_artefact("TESTVIN5", BackupArtefactKind::VehicleOrderFa, &fa);
            assert!(matches!(second, Err(BackupError::ArtefactAlreadyExists(_))));

            let _ = std::fs::remove_dir_all(&src_dir);
        });
    }

    #[test]
    fn protected_copy_is_read_only() {
        with_isolated_env(|| {
            let src_dir = std::env::temp_dir().join("dynamik_src_e");
            let fa = write_fake_export(&src_dir, "export.fa", b"fake FA");

            register_artefact("TESTVIN6", BackupArtefactKind::VehicleOrderFa, &fa).unwrap();
            let copy_path = verified_copy_dir("TESTVIN6").join("fa.fa");
            let perms = std::fs::metadata(&copy_path).unwrap().permissions();
            assert!(perms.readonly());

            let _ = std::fs::remove_dir_all(&src_dir);
        });
    }
}
