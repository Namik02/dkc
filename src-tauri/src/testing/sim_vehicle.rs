//! Simulated vehicle for Testing Mode.
//!
//! **What this is:** a small local process (run in a background thread
//! of the DyNamik app itself, not a separate binary) that speaks the
//! real, open DoIP standard (ISO 13400-2 — see `connection::doip`) and
//! opens a plain TCP port in place of a head unit's SSH port. It exists
//! so DyNamik's own detection, precondition-checking, and 7-stage
//! workflow logic can be exercised end-to-end without a real BMW, an
//! ENET cable, or any vehicle at all.
//!
//! **What this is NOT**, and this matters: it is not a BMW head unit, it
//! does not run BMW's firmware, and it does not implement whatever
//! undocumented mechanism `idrive7-8-ssh-root` actually uses to gain
//! root (that mechanism isn't publicly documented, and section 10
//! forbids guessing at it). If you point the real `idrive7-8-ssh-root`
//! or `mgu-store` tools at this simulator, their own flash/install
//! commands will very likely fail — that's expected, not a bug. What
//! this simulator *does* let you exercise for real: Stage 1 (vehicle
//! identification via a genuine DoIP exchange), the SSH Manager's
//! connectivity check (a genuine TCP connect), and everything in
//! DyNamik's own UI/state-machine/precondition code that leads up to
//! actually invoking those external tools.
//!
//! Started/stopped from Settings → Testing Mode, or via the
//! `testing_start_sim_vehicle`/`testing_stop_sim_vehicle` commands.

use crate::connection::doip;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::net::{TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// How often each background loop wakes up to check whether it's been
/// asked to stop. Small enough that `stop()` returns quickly, large
/// enough not to busy-loop.
const POLL_INTERVAL: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimVehicleConfig {
    /// Bind address for both the DoIP responder and the TCP listener —
    /// almost always "127.0.0.1" (same machine as DyNamik itself), but
    /// left configurable in case someone runs the simulator on a
    /// different machine on the same network.
    pub bind_ip: String,
    /// A clearly-synthetic VIN. Not validated against any real
    /// manufacturer WMI registry — this is a test fixture, not a claim
    /// about a real vehicle.
    pub vin: String,
    pub ssh_port: u16,
    /// Defaults to the real standard DoIP port (13400, per ISO
    /// 13400-2 — see `connection::doip::DOIP_PORT`), since that's what a
    /// real ENET connection broadcasts to and what this module's own
    /// doc comment promises to emulate. Configurable so more than one
    /// simulated vehicle can run at once (this module's own tests rely
    /// on that) or so it can be moved off 13400 if something else on
    /// the machine is already using it.
    pub doip_port: u16,
}

impl Default for SimVehicleConfig {
    fn default() -> Self {
        Self {
            bind_ip: "127.0.0.1".to_string(),
            vin: "SIMDYNAMIK0000001".to_string(),
            ssh_port: 22,
            doip_port: doip::DOIP_PORT,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimVehicleStatus {
    pub running: bool,
    pub config: Option<SimVehicleConfig>,
    pub doip_port: Option<u16>,
    pub error: Option<String>,
}

impl SimVehicleStatus {
    fn not_running() -> Self {
        Self {
            running: false,
            config: None,
            doip_port: None,
            error: None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SimVehicleError {
    #[error("could not bind the DoIP UDP responder on {addr}: {source}")]
    DoipBind {
        addr: String,
        source: std::io::Error,
    },
    #[error("could not bind the simulated SSH TCP listener on {addr}: {source}")]
    TcpBind {
        addr: String,
        source: std::io::Error,
    },
    #[error("VIN must be exactly 17 characters (got {0})")]
    InvalidVin(usize),
}

/// A running simulated vehicle. Dropping this without calling `stop()`
/// first still signals both threads to stop (via the shared flag) but
/// does not block waiting for them to exit — prefer calling `stop()`
/// explicitly so the caller knows when the ports are actually free
/// again.
pub struct SimVehicleHandle {
    config: SimVehicleConfig,
    stop_flag: Arc<AtomicBool>,
    doip_thread: Option<JoinHandle<()>>,
    tcp_thread: Option<JoinHandle<()>>,
}

impl SimVehicleHandle {
    pub fn status(&self) -> SimVehicleStatus {
        SimVehicleStatus {
            running: true,
            doip_port: Some(self.config.doip_port),
            config: Some(self.config.clone()),
            error: None,
        }
    }

    /// Signals both background threads to stop and waits for them to
    /// exit, so the caller can rely on the ports being free immediately
    /// after this returns.
    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(h) = self.doip_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.tcp_thread.take() {
            let _ = h.join();
        }
    }
}

/// Starts the simulated vehicle: a DoIP UDP responder on
/// `config.bind_ip:13400` and a plain TCP listener on
/// `config.bind_ip:config.ssh_port`. Both run in their own background
/// thread and poll a shared stop flag every `POLL_INTERVAL` rather than
/// blocking forever, so `SimVehicleHandle::stop` returns promptly.
pub fn start(config: SimVehicleConfig) -> Result<SimVehicleHandle, SimVehicleError> {
    if config.vin.len() != 17 {
        return Err(SimVehicleError::InvalidVin(config.vin.len()));
    }

    let doip_addr = format!("{}:{}", config.bind_ip, config.doip_port);
    let doip_socket = UdpSocket::bind(&doip_addr).map_err(|source| SimVehicleError::DoipBind {
        addr: doip_addr,
        source,
    })?;
    doip_socket
        .set_read_timeout(Some(POLL_INTERVAL))
        .expect("setting a read timeout on a freshly bound socket cannot fail");

    let tcp_addr = format!("{}:{}", config.bind_ip, config.ssh_port);
    let tcp_listener =
        TcpListener::bind(&tcp_addr).map_err(|source| SimVehicleError::TcpBind {
            addr: tcp_addr,
            source,
        })?;
    tcp_listener
        .set_nonblocking(true)
        .expect("setting non-blocking mode on a freshly bound listener cannot fail");

    let stop_flag = Arc::new(AtomicBool::new(false));

    let doip_vin = config.vin.clone();
    let doip_stop = stop_flag.clone();
    let doip_thread = std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        // Clearly-synthetic placeholder identifiers — not a claim about
        // any real vehicle's actual logical address, EID, or GID. These
        // are never documented, standardized values; they only need to
        // be present and well-formed for the wire format.
        let announcement = doip::VehicleAnnouncement {
            vin: doip_vin,
            logical_address: 0x0E80,
            eid: [0x53, 0x49, 0x4d, 0x00, 0x00, 0x01], // "SIM\0\0\x01"
            gid: [0x53, 0x49, 0x4d, 0x00, 0x00, 0x01],
            further_action_required: 0,
        };
        let reply = doip::encode_vehicle_announcement(&announcement);

        while !doip_stop.load(Ordering::SeqCst) {
            match doip_socket.recv_from(&mut buf) {
                Ok((n, src)) => {
                    if doip::is_vehicle_identification_request(&buf[..n]) {
                        let _ = doip_socket.send_to(&reply, src);
                    }
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(_) => {
                    // Any other socket error: keep looping rather than
                    // taking the whole simulator down over one bad
                    // datagram — the stop flag is the only intended way
                    // to end this loop.
                }
            }
        }
    });

    let tcp_stop = stop_flag.clone();
    let tcp_thread = std::thread::spawn(move || {
        while !tcp_stop.load(Ordering::SeqCst) {
            match tcp_listener.accept() {
                Ok((mut stream, _addr)) => {
                    // Just enough to (a) prove a socket can be opened —
                    // all `ssh_manager::validate_connectivity` actually
                    // checks — and (b) make it obvious to anyone who
                    // connects manually (e.g. with `nc`/PuTTY) that
                    // they've reached the simulator, not a real head
                    // unit or anything else.
                    let _ = stream.write_all(
                        b"DyNamik simulated head unit (Testing Mode) \
                           -- not a real BMW head unit, for DyNamik testing only.\r\n",
                    );
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    std::thread::sleep(POLL_INTERVAL);
                }
                Err(_) => {
                    std::thread::sleep(POLL_INTERVAL);
                }
            }
        }
    });

    Ok(SimVehicleHandle {
        config,
        stop_flag,
        doip_thread: Some(doip_thread),
        tcp_thread: Some(tcp_thread),
    })
}

pub fn not_running_status() -> SimVehicleStatus {
    SimVehicleStatus::not_running()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::doip::discover_vehicle_at;
    use std::net::TcpStream;

    fn free_port() -> u16 {
        // Bind to port 0 to let the OS assign a free one, then drop the
        // listener immediately — a tiny race window exists (another
        // process could grab the port in between), but it's the
        // standard, good-enough approach for picking a free test port.
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    /// Same idea as `free_port` above but for UDP — tests must not all
    /// share the real DoIP port 13400 (`SimVehicleConfig::default()`'s
    /// value), or they race to bind it when `cargo test` runs them
    /// concurrently (which is exactly what happened before this helper
    /// was added — see the Phase 8 commit).
    fn free_udp_port() -> u16 {
        UdpSocket::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    #[test]
    fn rejects_a_vin_that_is_not_17_characters() {
        let config = SimVehicleConfig {
            vin: "TOOSHORT".to_string(),
            ..SimVehicleConfig::default()
        };
        let result = start(config);
        assert!(matches!(result, Err(SimVehicleError::InvalidVin(8))));
    }

    #[test]
    fn tcp_port_accepts_a_real_connection() {
        let port = free_port();
        let config = SimVehicleConfig {
            ssh_port: port,
            doip_port: free_udp_port(),
            ..SimVehicleConfig::default()
        };
        let handle = start(config).expect("should start");

        // Give the accept-loop thread a moment to reach its first
        // accept() call.
        std::thread::sleep(Duration::from_millis(100));
        let stream = TcpStream::connect(("127.0.0.1", port)).expect("should connect");
        drop(stream);

        handle.stop();
    }

    #[test]
    fn doip_responder_answers_a_real_discover_vehicle_at_call() {
        let ssh_port = free_port();
        let doip_port = free_udp_port();
        let config = SimVehicleConfig {
            vin: "SIMDYNAMIKTEST001".to_string(), // exactly 17 chars
            ssh_port,
            doip_port,
            ..SimVehicleConfig::default()
        };
        let expected_vin = config.vin.clone();
        let handle = start(config).expect("should start");

        let found = discover_vehicle_at("127.0.0.1", doip_port, Duration::from_secs(2))
            .expect("no socket error")
            .expect("should receive an announcement from the simulator");
        assert_eq!(found.vin, expected_vin);

        handle.stop();
    }
}
