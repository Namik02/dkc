//! Vehicle Detection Engine (section 6, module 2 / section 3 "Scan My
//! Vehicle").
//!
//! Manufacturer-agnostic trait so BMW can be implemented first without
//! hardcoding BMW into the engine itself (section 6's explicit
//! requirement). BMW's scanner is real as of Phase 2: it calls the
//! Connection Manager's DoIP-based detection, decodes the standardized
//! fields of any VIN it receives (`bmw_reference::decode_vin`), and
//! cross-references the small 3 Series reference table. It still cannot
//! identify head unit hardware/firmware version — that needs the
//! SSH-root tool's `status` command, which is Phase 4 scope (see
//! docs/THIRD_PARTY_SOURCES.md) — so those fields stay `None` with an
//! honest reason rather than a guess.

pub mod bmw_reference;

use crate::connection::{bmw::EnetConnection, ConnectionMethod, ConnectionState};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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

    impl BmwScanner {
        /// Turns an already-obtained `ConnectionStatus` into a
        /// `ScanResult` — the VIN-decode/identity-assembly logic shared
        /// by the real/simulated scan path (`scan` below, which gets its
        /// `ConnectionStatus` from `EnetConnection::detect`) and Testing
        /// Mode (which gets its `ConnectionStatus` from
        /// `connection::bmw::detect_test_target` instead — see
        /// `commands::bmw_scan_vehicle`). Pulled out as its own function
        /// so Testing Mode doesn't duplicate this logic.
        pub fn identity_from_connection(connection: crate::connection::ConnectionStatus) -> ScanResult {
            if connection.state != ConnectionState::Verified {
                return ScanResult::Failed {
                    reason: format!("No verified BMW connection — {}", connection.detail),
                };
            }

            let Some(vin) = connection.vin else {
                return ScanResult::Failed {
                    reason: "Connection verified but no VIN was returned by the vehicle \
                             announcement"
                        .into(),
                };
            };

            let vin_decode = bmw_reference::decode_vin(&vin).ok();
            if let Some(decode) = &vin_decode {
                if !decode.wmi_matches_bmw {
                    tracing::warn!(vin = %vin, "VIN's WMI does not match a known BMW code");
                }
            }

            ScanResult::Identified(VehicleIdentity {
                manufacturer: "BMW".into(),
                // Model/chassis cannot be reliably decoded from VIN alone
                // (see bmw_reference.rs) — left None rather than guessed.
                // The reference table is surfaced separately in the UI.
                model: None,
                production_year: vin_decode
                    .as_ref()
                    .and_then(|d| d.candidate_model_years.map(|(_, recent)| recent)),
                vin: Some(vin),
                head_unit: Some("MGU (generation not yet confirmed)".into()),
                // Requires the SSH-root tool's `status` command (Phase 4)
                // to confirm for real.
                infotainment_generation: None,
                hardware_version: None,
                firmware_version: None,
            })
        }
    }

    impl VehicleScanner for BmwScanner {
        fn manufacturer_name(&self) -> &'static str {
            "BMW"
        }

        /// Real as of Phase 2 for the connection + VIN-decode portion;
        /// still a documented placeholder for head unit hardware/firmware
        /// version and exact model/chassis, which need the SSH-root
        /// tool's `status` command (Phase 4) or more than a VIN alone can
        /// tell us (see bmw_reference.rs's scope note).
        fn scan(&self, simulation_mode: bool) -> ScanResult {
            let connection = EnetConnection.detect(simulation_mode);
            Self::identity_from_connection(connection)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_mode_returns_identified_with_simulated_vin() {
        let scanner = bmw::BmwScanner;
        match scanner.scan(true) {
            ScanResult::Identified(identity) => {
                assert_eq!(identity.manufacturer, "BMW");
                assert_eq!(identity.vin.as_deref(), Some("SIMULATEDVIN000001"));
            }
            other => panic!("expected Identified in simulation mode, got {other:?}"),
        }
    }
}
