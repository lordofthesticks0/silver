//! Pure-Rust core domain engine for Silver (zero Rune dependencies).
//!
//! Contains:
//! - Stage 1 Smart Tokenizer & lossless token merging (`tokenizer`)
//! - Stage 2–3 Visual-to-Regex Compiler & evaluator (`compiler`)
//! - Stage 4 Locale Number Normalizer & currency formatting (`number`)
//! - SQLite WAL persistence, balance queries & retroactive re-parsing (`db`)
//! - Versioned Rule Pack JSON schema v1 with privacy redaction (`pack`)
//! - RFC-4180 CSV ledger exporter (`export`)
//! - Interactive 20-second tutorial fixtures & progression checks (`tutorial`)
//! - Optional realistic demo dataset seeder (`demo`)

#![forbid(unsafe_code)]

pub mod compiler;
pub mod db;
pub mod demo;
pub mod export;
pub mod model;
pub mod number;
pub mod pack;
pub mod tokenizer;
pub mod tutorial;

pub const APP_PACKAGE_ID: &str = "io.github.lordofthesticks0.silver";
pub const DEFAULT_CURRENCY: &str = "IDR";
