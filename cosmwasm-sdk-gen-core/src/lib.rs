//! # CosmWasm SDK Generator Core
//!
//! Core logic and utilities for generating CosmWasm SDKs.
//!
//! This crate contains the foundational components used by the procedural macros
//! to generate client code, configuration types, error handling, and testing infrastructure.

pub mod client;
pub mod config;
pub mod error;
pub mod testing;
pub mod codegen;
pub mod templates;
pub mod utils;

// Re-export commonly used types
pub use client::*;
pub use config::{ConfigLoader, TestConfig, TestSettings, TestToken, ConfigError};
pub use error::*;
pub use testing::*;