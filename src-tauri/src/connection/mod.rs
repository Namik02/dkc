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

    /// Testing Mode only (Phase 8) — performs a real DoIP exchange
    /// against a configured local target instead of requiring a
    /// physical 169.254.x.x adapter, so Stage 1 can be exercised against
    /// `testing::sim_vehicle`'s simulated vehicle on a dev machine with
    /// no real ENET cable plugged in. This is a *different* code path
    /// from `detect()` above, not a branch inside it — production
    /// detection and the manual real-ENET-cable diagnostic both still
    /// go through the unmodified `detect()`.
    pub fn detect_test_target(target_ip: &str, port: u16, timeout: Duration) -> ConnectionStatus {
        let adapter_name = Some(format!("Testing Mode target {target_ip}:{port}"));
        match doip::discover_vehicle_at(target_ip, port, timeout) {
            Ok(Some(announcement)) => ConnectionStatus {
                state: ConnectionState::Verified,
                adapter_name,
                detail: "DoIP vehicle announcement received from the configured Testing Mode \
                         target. This is DyNamik's own simulated vehicle, not a real car."
                    .into(),
                vin: Some(announcement.vin),
            },
            Ok(None) => ConnectionStatus {
                state: ConnectionState::Failed,
                adapter_name,
                detail: "No response from the configured Testing Mode target. Is the simulated \
                         vehicle running (Settings → Testing Mode) and reachable at this \
                         address?"
                    .into(),
                vin: None,
            },
            Err(e) => ConnectionStatus {
                state: ConnectionState::Failed,
                adapter_name,
                detail: format!("DoIP discovery against the Testing Mode target failed: {e}"),
                vin: None,
            },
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

    #[test]
    fn detect_test_target_fails_closed_when_nothing_listens() {
        // Nothing is bound on this port — proves Testing Mode's
        // detection fails honestly rather than fabricating a vehicle
        // when the simulator isn't actually running.
        let status = bmw::detect_test_target("127.0.0.1", 1, Duration::from_millis(200));
        assert_eq!(status.state, ConnectionState::Failed);
        assert!(status.vin.is_none());
    }

    #[test]
    fn detect_test_target_finds_a_real_local_responder() {
        use crate::connection::doip;
        use std::net::UdpSocket;
        use std::thread;

        let responder = UdpSocket::bind("127.0.0.1:0").unwrap();
        let responder_addr = responder.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let mut buf = [0u8; 64];
            responder
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            if let Ok((_n, src)) = responder.recv_from(&mut buf) {
                let announcement = doip::VehicleAnnouncement {
                    vin: "TESTTARGETVIN0001".to_string(),
                    logical_address: 0x0E80,
                    eid: [0x11; 6],
                    gid: [0x22; 6],
                    further_action_required: 0,
                };
                let reply = doip::encode_vehicle_announcement(&announcement);
                let _ = responder.send_to(&reply, src);
            }
        });

        let status = bmw::detect_test_target(
            "127.0.0.1",
            responder_addr.port(),
            Duration::from_secs(2),
        );
        assert_eq!(status.state, ConnectionState::Verified);
        assert_eq!(status.vin.as_deref(), Some(&"TESTTARGETVIN0001"[..17]));

        handle.join().unwrap();
    }
}
