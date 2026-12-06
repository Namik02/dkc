//! Connection Manager (section 6, module 4 / section 4.2).
//!
//! Manufacturer-agnostic trait; BMW's ENET detector is implemented for
//! real in Phase 2 (not simulated): it enumerates actual network
//! adapters and, on a plausible candidate, attempts a genuine DoIP
//! (ISO 13400-2) vehicle-identification broadcast — see `doip.rs`. Per
//! section 4.2's explicit warning, finding an adapter is never treated
//! as the same thing as a verified connection: `CandidateFound` and
//! `Verified` are kept as separate states, and only a real DoIP response
//! moves a detection into `Verified`.

pub mod doip;

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Disconnected,
    Detecting,
    /// An adapter looks ENET-like (link-local 169.254.x.x) but no DoIP
    /// vehicle announcement has been received yet.
    CandidateFound,
    Verified,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatus {
    pub state: ConnectionState,
    pub adapter_name: Option<String>,
    pub detail: String,
    /// Populated only when `state == Verified`, from a real DoIP
    /// Vehicle Announcement response.
    pub vin: Option<String>,
}

pub trait ConnectionMethod {
    fn method_name(&self) -> &'static str;
    fn detect(&self, simulation_mode: bool) -> ConnectionStatus;
}

/// Real (non-simulated) adapter enumeration, used by `bmw::EnetConnection`
/// and exposed separately so it's independently testable/inspectable.
/// Returns every adapter carrying an IPv4 link-local address
/// (169.254.0.0/16), which is the address range the upstream
/// `idrive7-8-ssh-root` README documents Windows using for ENET once
/// Administrator privileges are granted.
pub fn find_link_local_adapters() -> Vec<String> {
    match if_addrs::get_if_addrs() {
        Ok(addrs) => addrs
            .into_iter()
            .filter(|iface| {
                if let std::net::IpAddr::V4(v4) = iface.ip() {
                    v4.octets()[0] == 169 && v4.octets()[1] == 254
                } else {
                    false
                }
            })
            .map(|iface| iface.name)
            .collect(),
        Err(e) => {
            tracing::warn!(error = %e, "failed to enumerate network adapters");
            Vec::new()
        }
    }
}

pub mod bmw {
    use super::*;

    pub struct EnetConnection;

    impl ConnectionMethod for EnetConnection {
        fn method_name(&self) -> &'static str {
            "BMW ENET"
        }

        fn detect(&self, simulation_mode: bool) -> ConnectionStatus {
            if simulation_mode {
                return ConnectionStatus {
                    state: ConnectionState::Verified,
                    adapter_name: Some("Simulated ENET adapter".into()),
                    detail: "Simulation mode — no real adapter was inspected".into(),
                    vin: Some("SIMULATEDVIN000001".into()),
                };
            }

            let candidates = find_link_local_adapters();
            let Some(adapter_name) = candidates.into_iter().next() else {
                return ConnectionStatus {
                    state: ConnectionState::Disconnected,
                    adapter_name: None,
                    detail: "No adapter with a 169.254.x.x link-local address was found. \
                             Connect the ENET cable and ensure DyNamik is running with \
                             Administrator privileges (required on Windows for the \
                             link-local address to come up)."
                        .into(),
                    vin: None,
                };
            };

            // An adapter looks right — now try to actually hear from a
            // vehicle before claiming Verified. Real network I/O; a
            // short timeout because this runs synchronously from a UI
            // action.
            match doip::discover_vehicles("0.0.0.0", Duration::from_millis(1500)) {
                Ok(announcements) if !announcements.is_empty() => {
                    let first = &announcements[0];
                    ConnectionStatus {
                        state: ConnectionState::Verified,
                        adapter_name: Some(adapter_name),
                        detail: "DoIP vehicle announcement received".into(),
                        vin: Some(first.vin.clone()),
                    }
                }
                Ok(_) => ConnectionStatus {
                    state: ConnectionState::CandidateFound,
                    adapter_name: Some(adapter_name),
                    detail: "Link-local adapter found, but no DoIP vehicle announcement was \
                             received. Check ignition is on and the car is awake."
                        .into(),
                    vin: None,
                },
                Err(e) => ConnectionStatus {
                    state: ConnectionState::Failed,
                    adapter_name: Some(adapter_name),
                    detail: format!("DoIP discovery failed: {e}"),
                    vin: None,
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_mode_never_calls_real_network_io() {
        let detector = bmw::EnetConnection;
        let status = detector.detect(true);
        assert_eq!(status.state, ConnectionState::Verified);
        assert_eq!(
            status.adapter_name.as_deref(),
            Some("Simulated ENET adapter")
        );
    }
}
