//! Analyzers for development artifacts.
//!
//! **Status: not implemented.** Planned analyzers (roadmap milestone 4):
//!
//! - Node.js: `node_modules`, npm / pnpm / Yarn caches and stores.
//! - Python: virtual environments, `__pycache__`, pip caches.
//! - Docker: images, containers, volumes, build cache — via
//!   `macagent-integrations`, never by reading `Docker.raw`.
//! - Xcode: DerivedData, Archives, simulators and device support files.
//! - Homebrew caches.
//! - Cargo, Go, Gradle and Maven caches.
//!
//! Staleness (e.g. "project untouched for 90 days") is evidence, never a
//! decision on its own.
