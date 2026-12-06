//! Testing Mode (Phase 8).
//!
//! Distinct from **Simulation Mode** (`AppState::simulation_mode`),
//! which fakes every vehicle-facing result with canned data and never
//! does any real network I/O. Testing Mode does the opposite: it keeps
//! DyNamik's real detection/connectivity code paths, and points them at
//! a locally-run stand-in vehicle (`sim_vehicle`) instead of requiring a
//! real BMW and ENET cable. The two modes are mutually exclusive in the
//! UI (turning one on turns the other off) because running both at once
//! would be meaningless — Simulation Mode's canned data would just mask
//! whatever Testing Mode is trying to exercise.
//!
//! See `sim_vehicle`'s module doc for exactly what is, and is not,
//! genuinely exercised this way.

pub mod sim_vehicle;
