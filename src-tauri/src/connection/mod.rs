//! Connection Manager (section 6, module 4 / section 4.2).
//!
//! Manufacturer-agnostic trait; BMW's ENET detector is the only one
//! planned for Phase 1→2 and is still a placeholder here. Per section
//! 4.2's explicit warning, detecting a network adapter is never treated
//! as the same thing as a verified ENET connection — `CandidateFound`
//! and `Verified` are deliberately separate states.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionState {
    Disconnected,
    Detecting,
    /// An adapter looks ENET-like (e.g. link-local 169.254.x.x) but
    /// communication with a vehicle has not been verified.
    CandidateFound,
    Verified,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub state: ConnectionState,
    pub adapter_name: Option<String>,
    pub detail: String,
}

pub trait ConnectionMethod {
    fn method_name(&self) -> &'static str;
    fn detect(&self, simulation_mode: bool) -> ConnectionStatus;
}

pub mod bmw {
    use super::*;

    pub struct EnetConnection;

    impl ConnectionMethod for EnetConnection {
        fn method_name(&self) -> &'static str {
            "BMW ENET"
        }

        /// PLACEHOLDER — Phase 2. Real implementation needs to: enumerate
        /// network adapters, identify link-local 169.254.x.x
        /// configuration consistent with ENET (per the upstream README's
        /// note that Windows requires Administrator for this address to
        /// be used), then attempt actual communication with the head
        /// unit (e.g. the upstream `status` command) before claiming
        /// `Verified`. Never promote `CandidateFound` to `Verified`
        /// without that communication step succeeding.
        fn detect(&self, simulation_mode: bool) -> ConnectionStatus {
            if simulation_mode {
                ConnectionStatus {
                    state: ConnectionState::Verified,
                    adapter_name: Some("Simulated ENET adapter".into()),
                    detail: "Simulation mode — no real adapter was inspected".into(),
                }
            } else {
                ConnectionStatus {
                    state: ConnectionState::Disconnected,
                    adapter_name: None,
                    detail: "ENET detection is not yet implemented (Phase 2)".into(),
                }
            }
        }
    }
}
