//! # macagent-recommendation
//!
//! Explainable cleanup recommendations.
//!
//! **Status: not implemented** (roadmap milestone 5).
//!
//! ## Responsibilities
//!
//! - Turn classified findings into ranked recommendations (estimated reclaimable
//!   space, risk, recoverability).
//! - Attach evidence to every recommendation: matched rule, measured size,
//!   timestamps, and the reason it is considered unnecessary.
//! - Be deterministic: identical inputs produce identical recommendations.
//!
//! ## Must not
//!
//! - Execute cleanup or build executable plans. A recommendation is advice.
//! - Hide uncertainty (e.g. APFS clone sharing makes reclaimable size an estimate).
//!
//! ## Dependencies
//!
//! `macagent-core` only.
