//! # Geeks OSINT Core Library (v2.0.0)
//!
//! Separates data models, dataset loading, fuzzy search, config, reporting,
//! msfconsole-style interactive console, and OSINT checker modules from the TUI.

pub mod config;
pub mod console;
pub mod data;
pub mod models;
pub mod modules;
pub mod report;
pub mod search;
pub mod tui;
