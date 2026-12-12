//! Core logic behind Cyrano, a CV creation software made in Rust by M4elstr0m.

#![warn(missing_docs)]

/// Encryption and key derivation primitives.
pub mod crypto;
/// The CV content model.
pub mod cv_data;
mod path;
/// Encrypted profiles and their assets.
pub mod profile;
/// Template discovery, rendering and PDF conversion.
pub mod template;
mod time;
