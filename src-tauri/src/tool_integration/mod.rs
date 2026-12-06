//! Tool Integration Manager (section 6, module 5).
//!
//! Wraps external tools as identifiable, separate components rather than
//! reimplementing them (sections 4.3, 4.5, 4.7). Every submodule here is
//! a placeholder: no subprocess is spawned yet. When implemented, each
//! must invoke exactly the commands documented in
//! `docs/THIRD_PARTY_SOURCES.md` — no invented flags or undocumented
//! behaviour.

pub mod esys;
pub mod mgu_store;
pub mod ssh_root;
