//! BMW VIN decoding (standardized fields only) and a small, deliberately
//! limited vehicle-model reference table.
//!
//! Scope decision (per explicit instruction): compiling a full
//! model-by-model BMW compatibility list would require data this project
//! doesn't have a reliable public source for, and guessing at it risks
//! exactly the kind of fabricated technical claim section 10 forbids
//! ("Do not guess... When technical information is missing, stop and
//! report what needs to be verified."). So this reference table covers
//! only the BMW 3 Series (chassis G20/G21), and every other BMW model is
//! explicitly marked as not catalogued rather than guessed at. This table
//! is informational only — it never grants `CompatibilityStatus::Compatible`
//! by itself; only `compatibility::check_bmw_compatibility` with a
//! confirmed infotainment generation does that.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VinDecode {
    /// Whether the VIN's WMI (positions 1-3) matches a known-BMW code
    /// from the public NHTSA WMI registry. `false` is a warning, not a
    /// hard block — it just means this doesn't look like a BMW VIN.
    pub wmi_matches_bmw: bool,
    pub wmi: String,
    /// Model year is ambiguous across VIN's 30-year repeat cycle; both
    /// candidates are returned rather than asserting one with false
    /// confidence. `None` if the year character isn't in the standard
    /// table at all (malformed VIN).
    pub candidate_model_years: Option<(u16, u16)>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum VinDecodeError {
    #[error("VIN must be exactly 17 characters, got {0}")]
    WrongLength(usize),
}

/// Known BMW World Manufacturer Identifiers, from the public NHTSA WMI
/// registry (vpic.nhtsa.dot.gov) — not a BMW-internal secret, and not
/// exhaustive of every BMW WMI ever issued.
const KNOWN_BMW_WMI: &[&str] = &["WBA", "WBS", "WBY", "4US", "5UX", "5YM"];

/// SAE/ISO 3779 standard VIN model-year character table (position 10),
/// identical across all manufacturers. The same letter/digit repeats
/// every 30 years, so this always returns both the 1980s-2009 cycle year
/// and the 2010+ cycle year — picking between them needs more context
/// than the character alone provides.
fn model_year_candidates(code: char) -> Option<(u16, u16)> {
    let code = code.to_ascii_uppercase();
    let early_cycle: &[(char, u16)] = &[
        ('A', 1980),
        ('B', 1981),
        ('C', 1982),
        ('D', 1983),
        ('E', 1984),
        ('F', 1985),
        ('G', 1986),
        ('H', 1987),
        ('J', 1988),
        ('K', 1989),
        ('L', 1990),
        ('M', 1991),
        ('N', 1992),
        ('P', 1993),
        ('R', 1994),
        ('S', 1995),
        ('T', 1996),
        ('V', 1997),
        ('W', 1998),
        ('X', 1999),
        ('Y', 2000),
        ('1', 2001),
        ('2', 2002),
        ('3', 2003),
        ('4', 2004),
        ('5', 2005),
        ('6', 2006),
        ('7', 2007),
        ('8', 2008),
        ('9', 2009),
    ];
    early_cycle
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, y)| (*y, *y + 30))
}

/// Decodes only the two VIN fields that are genuinely standardized across
/// the whole industry (WMI, model-year character) — deliberately does
/// NOT attempt to decode BMW's vehicle-descriptor-section digits into a
/// specific chassis/series, since BMW does not publish an open mapping
/// for that and inventing one would violate section 10.
pub fn decode_vin(vin: &str) -> Result<VinDecode, VinDecodeError> {
    let vin = vin.trim();
    if vin.len() != 17 {
        return Err(VinDecodeError::WrongLength(vin.len()));
    }
    let wmi = vin[0..3].to_string();
    let wmi_matches_bmw = KNOWN_BMW_WMI.contains(&wmi.as_str());
    let year_char = vin.chars().nth(9).unwrap_or(' ');
    let candidate_model_years = model_year_candidates(year_char);

    Ok(VinDecode {
        wmi_matches_bmw,
        wmi,
        candidate_model_years,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelReferenceEntry {
    pub model_name: String,
    pub chassis_codes: Vec<String>,
    pub notes: String,
    /// Always "reference only — confirm via vehicle scan", never a
    /// stand-in for `compatibility::CompatibilityStatus`.
    pub infotainment_note: String,
}

/// The entire, deliberately small reference table. Every other BMW model
/// (5 Series, X3, X5, 7 Series, etc.) is intentionally absent rather than
/// guessed at — the UI must render that as "not catalogued yet", not as
/// "incompatible".
pub fn bmw_model_reference() -> Vec<ModelReferenceEntry> {
    vec![ModelReferenceEntry {
        model_name: "3 Series".into(),
        chassis_codes: vec!["G20".into(), "G21".into()],
        notes: "Sedan (G20) and Touring/wagon (G21), produced from MY2019. \
                Received a mid-cycle LCI (facelift) update for MY2023 \
                (introduced mid-2022)."
            .into(),
        infotainment_note: "Pre-LCI cars (MY2019–MY2022) commonly shipped with iDrive 7. \
                             Post-LCI cars (MY2023+) commonly shipped with iDrive 8 on the \
                             curved display, though this can vary by trim and market. This is \
                             reference information only — DyNamik still requires a real \
                             compatibility check (section 4.1) before treating any vehicle as \
                             compatible."
            .into(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_known_bmw_wmi() {
        let decoded = decode_vin("WBA3A5C50FD123456").unwrap();
        assert!(decoded.wmi_matches_bmw);
        assert_eq!(decoded.wmi, "WBA");
    }

    #[test]
    fn flags_unknown_wmi_without_hard_failure() {
        let decoded = decode_vin("1HGCM82633A123456").unwrap(); // Honda WMI
        assert!(!decoded.wmi_matches_bmw);
    }

    #[test]
    fn rejects_wrong_length() {
        let err = decode_vin("TOOSHORT").unwrap_err();
        assert_eq!(err, VinDecodeError::WrongLength(8));
    }

    #[test]
    fn model_year_returns_both_cycle_candidates() {
        // position 10 (index 9) is 'K' -> 1989 or 2019
        let decoded = decode_vin("WBA3A5C50KD123456").unwrap();
        assert_eq!(decoded.candidate_model_years, Some((1989, 2019)));
    }

    #[test]
    fn reference_table_contains_only_3_series() {
        let table = bmw_model_reference();
        assert_eq!(table.len(), 1);
        assert_eq!(table[0].model_name, "3 Series");
    }
}
