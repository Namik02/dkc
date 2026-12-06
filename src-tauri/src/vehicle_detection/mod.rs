//! Vehicle Detection Engine (section 6, module 2 / section 3 "Scan My
//! Vehicle").
//!
//! Manufacturer-agnostic trait so BMW can be implemented first without
//! hardcoding BMW into the engine itself (section 6's explicit
//! requirement). No implementation exists yet for any manufacturer —
//! `bmw::scan()` is the nearest to real and is still a placeholder
//! pending Phase 2.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleIdentity {
    pub manufacturer: String,
    pub model: Option<String>,
    pub production_year: Option<u16>,
    pub vin: Option<String>,
    pub head_unit: Option<String>,
    pub infotainment_generation: Option<String>,
    pub hardware_version: Option<String>,
    pub firmware_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanResult {
    Identified(VehicleIdentity),
    /// No supported manufacturer-specific scanner exists yet.
    NotSupported {
        manufacturer: String,
    },
    /// A scanner exists but could not reach or identify the vehicle.
    Failed {
        reason: String,
    },
}

pub trait VehicleScanner {
    fn manufacturer_name(&self) -> &'static str;
    fn scan(&self, simulation_mode: bool) -> ScanResult;
}

pub mod bmw {
    use super::*;

    pub struct BmwScanner;

    impl VehicleScanner for BmwScanner {
        fn manufacturer_name(&self) -> &'static str {
            "BMW"
        }

        /// PLACEHOLDER — Phase 2. Real implementation requires the
        /// Connection Manager's ENET detection to land first (this
        /// module calls into `connection::bmw` once that exists), plus
        /// reading the head unit's actual software/hardware identifiers
        /// via the documented `status` command from idrive7-8-ssh-root
        /// (see docs/THIRD_PARTY_SOURCES.md) — not a new, undocumented
        /// command invented here.
        fn scan(&self, simulation_mode: bool) -> ScanResult {
            if simulation_mode {
                ScanResult::Identified(VehicleIdentity {
                    manufacturer: "BMW".into(),
                    model: Some("Simulated MGU test vehicle".into()),
                    production_year: None,
                    vin: None,
                    head_unit: Some("MGU (simulated)".into()),
                    infotainment_generation: Some("id7".into()),
                    hardware_version: None,
                    firmware_version: None,
                })
            } else {
                ScanResult::Failed {
                    reason: "BMW vehicle identification is not yet implemented (Phase 2)".into(),
                }
            }
        }
    }
}

macro_rules! not_supported_scanner {
    ($mod_name:ident, $struct_name:ident, $display_name:expr) => {
        pub mod $mod_name {
            use super::*;

            pub struct $struct_name;

            impl VehicleScanner for $struct_name {
                fn manufacturer_name(&self) -> &'static str {
                    $display_name
                }

                fn scan(&self, _simulation_mode: bool) -> ScanResult {
                    ScanResult::NotSupported {
                        manufacturer: $display_name.into(),
                    }
                }
            }
        }
    };
}

not_supported_scanner!(audi, AudiScanner, "Audi");
not_supported_scanner!(mercedes_benz, MercedesBenzScanner, "Mercedes-Benz");
not_supported_scanner!(volkswagen, VolkswagenScanner, "Volkswagen Group");
