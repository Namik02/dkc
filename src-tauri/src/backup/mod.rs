//! Backup Manager (section 6, module 6 / section 4.4).
//!
//! Critical per the brief: "Do not claim that a backup is complete simply
//! because one file has been created." The required-artefact list below
//! is modeled as data now; actual file creation/validation logic is a
//! placeholder pending Phase 3, when the exact E-Sys export format can be
//! confirmed against real exported files.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    pub fn required_artefacts() -> [BackupArtefactKind; 3] {
        [
            BackupArtefactKind::VehicleOrderFa,
            BackupArtefactKind::EcuConfigurationSvt,
            BackupArtefactKind::CodingDataNcdCafd,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtefactStatus {
    pub kind_name: String,
    pub present: bool,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub vehicle_vin: Option<String>,
    pub backup_date: Option<String>,
    pub software_version: Option<String>,
    pub directory: PathBuf,
    pub artefacts: Vec<ArtefactStatus>,
    /// A second, untouched copy exists, per section 4.4's requirement to
    /// prevent accidental overwriting.
    pub has_untouched_copy: bool,
}

impl BackupManifest {
    /// A backup counts as verified only when every required artefact is
    /// both present AND verified, and the untouched copy exists. This is
    /// the single gate `ssh_root::SshRootSession::guard_flash` checks —
    /// see tool_integration/ssh_root.rs.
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
    #[error("not implemented yet (Phase 3)")]
    NotImplemented,
}

/// PLACEHOLDER — Phase 3. Real implementation creates a dedicated,
/// per-vehicle backup directory, and the actual file-presence/integrity
/// checks behind `ArtefactStatus` — not just the structural model above.
pub fn create_backup_directory(_vin: &str) -> Result<PathBuf, BackupError> {
    Err(BackupError::NotImplemented)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_with_one_file_is_not_verified() {
        let manifest = BackupManifest {
            vehicle_vin: Some("TESTVIN".into()),
            backup_date: None,
            software_version: None,
            directory: PathBuf::from("/tmp/test"),
            artefacts: vec![ArtefactStatus {
                kind_name: BackupArtefactKind::VehicleOrderFa.display_name().into(),
                present: true,
                verified: true,
            }],
            has_untouched_copy: false,
        };
        assert!(
            !manifest.is_verified(),
            "one file must never count as a complete backup"
        );
    }

    #[test]
    fn manifest_with_all_artefacts_and_copy_is_verified() {
        let artefacts = BackupArtefactKind::required_artefacts()
            .into_iter()
            .map(|k| ArtefactStatus {
                kind_name: k.display_name().into(),
                present: true,
                verified: true,
            })
            .collect();
        let manifest = BackupManifest {
            vehicle_vin: Some("TESTVIN".into()),
            backup_date: None,
            software_version: None,
            directory: PathBuf::from("/tmp/test"),
            artefacts,
            has_untouched_copy: true,
        };
        assert!(manifest.is_verified());
    }
}
