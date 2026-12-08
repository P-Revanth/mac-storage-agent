//! Workspace-level integration tests.
//!
//! One test binary; each concern is a module.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: failing loudly is the desired behaviour"
)]

mod architecture;
