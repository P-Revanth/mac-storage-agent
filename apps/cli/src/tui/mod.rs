//! Interactive terminal UI.
//!
//! **Status: not implemented.** Planned for roadmap milestone 7 using Ratatui.
//! The `ratatui` dependency will be added to the workspace when this module
//! gains real code — not before.
//!
//! ## Intended scope
//!
//! - Browse scan results as a navigable size tree.
//! - Review recommendations with their evidence.
//! - Select items to include in a cleanup plan, then hand the plan to the same
//!   approval flow `macagent clean` uses. The TUI never deletes on keypress.
//!
//! Like the rest of the CLI, the TUI only renders state obtained from
//! `macagent-api`; it contains no scanning or cleanup logic.
