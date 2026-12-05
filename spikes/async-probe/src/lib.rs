//! Probe of issue #21: how worker tasks reach the zgui UI thread.
//!
//! `domain` stands for the domain crates and imports nothing from zgui. `bridge` is the only
//! module that does, and it is the whole of what `sidekicks-ui` would need.

pub mod bridge;
pub mod domain;
