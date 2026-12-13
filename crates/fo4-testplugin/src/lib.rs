//! Test-only data plugins (`docs/test-plugin.md`): record views and
//! builders for the kinds a test cell needs, a case file that names every
//! record by a role of ours and master records only by FormID, the writer
//! that turns it into a plugin, and the checks that need no game.
//!
//! A test plugin is a test aid, never game data: a result measured with
//! one is labelled `profile: test` and is at best `observed`.
#![forbid(unsafe_code)]
pub mod case;
pub mod check;
pub mod plugin;
pub mod rebuild;
pub mod talk;
pub mod talkcase;
pub mod views;

use sha2::{Digest, Sha256};

/// The SHA-256 of `bytes` in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
