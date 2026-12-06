//! Compatibility Engine (section 6, module 3 / section 4.1).
//!
//! The BMW matrix below is the one part of the compatibility engine that
//! is actually implemented, because it is small and fully documented
//! upstream (see docs/THIRD_PARTY_SOURCES.md) — it is **not** extrapolated
//! to vehicles outside the three architectures idrive7-8-ssh-root
//! supports. Anything else resolves to `NotVerified`, per section 4.1's
//! explicit instruction never to proceed on an assumption.

use serde::{Deserialize, Serialize};

// Explicit `rename`s so the JSON that crosses the IPC boundary is exactly
// the upstream tool's own `--arch` flag values — one less thing to keep
// in sync by hand between this enum and `cli_flag()` below.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BmwArchitecture {
    /// iDrive 7 MGU — upstream `--arch id7` (default)
    #[serde(rename = "id7")]
    Id7,
    /// iDrive 8 MGU with BDC3 — upstream `--arch id8-bdc3`
    #[serde(rename = "id8-bdc3")]
    Id8Bdc3,
    /// iDrive 8 MGU with BCP — upstream `--arch id8-bcp`
    #[serde(rename = "id8-bcp")]
    Id8Bcp,
}

impl BmwArchitecture {
    pub fn cli_flag(&self) -> &'static str {
        match self {
            BmwArchitecture::Id7 => "id7",
            BmwArchitecture::Id8Bdc3 => "id8-bdc3",
            BmwArchitecture::Id8Bcp => "id8-bcp",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityStatus {
    Compatible,
    /// Could not confirm compatibility with reasonable confidence. The UI
    /// must render this as "COMPATIBILITY NOT VERIFIED" and block
    /// progression — never silently treat this as compatible.
    NotVerified,
    KnownIncompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityResult {
    pub status: CompatibilityStatus,
    pub architecture: Option<BmwArchitecture>,
    pub reason: String,
}

/// Input signals this takes are intentionally vague placeholders
/// (`infotainment_generation`, `bdc_variant`) until the Vehicle Detection
/// Engine can actually supply real values (Phase 2). The matching logic
/// itself — which of the three architectures a given signal set maps to,
/// and that anything else is NotVerified rather than guessed — is real.
pub fn check_bmw_compatibility(
    infotainment_generation: Option<&str>,
    bdc_variant: Option<&str>,
) -> CompatibilityResult {
    match (infotainment_generation, bdc_variant) {
        (Some("id7"), _) => CompatibilityResult {
            status: CompatibilityStatus::Compatible,
            architecture: Some(BmwArchitecture::Id7),
            reason: "Matched iDrive 7 MGU (id7)".into(),
        },
        (Some("id8"), Some("bdc3")) => CompatibilityResult {
            status: CompatibilityStatus::Compatible,
            architecture: Some(BmwArchitecture::Id8Bdc3),
            reason: "Matched iDrive 8 MGU with BDC3".into(),
        },
        (Some("id8"), Some("bcp")) => CompatibilityResult {
            status: CompatibilityStatus::Compatible,
            architecture: Some(BmwArchitecture::Id8Bcp),
            reason: "Matched iDrive 8 MGU with BCP".into(),
        },
        (Some("id8"), _) => CompatibilityResult {
            status: CompatibilityStatus::NotVerified,
            architecture: None,
            reason: "iDrive 8 detected but BDC3/BCP variant could not be confirmed".into(),
        },
        _ => CompatibilityResult {
            status: CompatibilityStatus::NotVerified,
            architecture: None,
            reason: "Infotainment generation could not be confirmed from vehicle scan".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id7_is_compatible() {
        let r = check_bmw_compatibility(Some("id7"), None);
        assert_eq!(r.status, CompatibilityStatus::Compatible);
        assert_eq!(r.architecture, Some(BmwArchitecture::Id7));
    }

    #[test]
    fn id8_without_variant_is_not_verified() {
        let r = check_bmw_compatibility(Some("id8"), None);
        assert_eq!(r.status, CompatibilityStatus::NotVerified);
    }

    #[test]
    fn unknown_generation_is_not_verified_not_incompatible_or_compatible() {
        let r = check_bmw_compatibility(None, None);
        assert_eq!(r.status, CompatibilityStatus::NotVerified);
        assert!(r.architecture.is_none());
    }
}
