//! # CosmWasm SDK Generator
//!
//! A procedural macro system for generating comprehensive CosmWasm SDKs with on-chain integration testing.
//!
//! ## Overview
//!
//! This crate provides powerful macros that automatically generate type-safe client interfaces,
//! configuration management, and testing infrastructure for CosmWasm smart contracts.
//!
//! ## Main Macros
//!
//! - `#[derive(CosmWasmSdk)]` - Generates the main SDK structure and client
//! - `#[contract_messages]` - Defines contract message implementations
//! - `#[contract_config]` - Generates configuration types and network management
//!
//! ## Example Usage
//!
//! ```rust
//! use cosmwasm_sdk_gen::*;
//! use cosmwasm_std::{Coin, Decimal};
//!
//! #[derive(CosmWasmSdk)]
//! #[sdk(name = "MyDexSdk", client = "MyDexClient")]
//! pub struct MyDexContracts {
//!     #[contract(name = "pool_manager", required)]
//!     pub pool_manager: ContractConfig,
//!     
//!     #[contract(name = "farm_manager")]
//!     pub farm_manager: Option<ContractConfig>,
//! }
//!
//! #[contract_messages(contract = "pool_manager")]
//! impl PoolManagerOps {
//!     #[execute]
//!     pub async fn swap(
//!         &self,
//!         pool_id: String,
//!         offer_asset: Coin,
//!         max_slippage: Option<Decimal>
//!     ) -> TxResponse;
//!     
//!     #[query]
//!     pub async fn get_pool(&self, pool_id: String) -> PoolInfo;
//! }
//! ```

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

mod sdk_derive;
mod contract_messages;
mod attributes;
mod validation;

// Note: proc-macro crates can only export proc-macro functions

/// Generates a complete CosmWasm SDK from contract specifications.
///
/// This macro generates:
/// - A main client struct with all contract operations
/// - Configuration types for network and contract management
/// - Error types for comprehensive error handling
/// - Test utilities for on-chain integration testing
///
/// # Attributes
///
/// - `#[sdk(name = "SdkName", client = "ClientName")]` - Specifies SDK and client names
/// - `#[contract(name = "contract_name", required)]` - Defines contract specifications
///
/// # Example
///
/// ```rust
/// #[derive(CosmWasmSdk)]
/// #[sdk(name = "MyDexSdk", client = "MyDexClient")]
/// pub struct MyContracts {
///     #[contract(name = "pool_manager", required)]
///     pub pool_manager: ContractConfig,
/// }
/// ```
#[proc_macro_derive(CosmWasmSdk, attributes(sdk, contract))]
pub fn derive_cosmwasm_sdk(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    
    match sdk_derive::expand_sdk_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Defines contract message implementations for a specific contract.
///
/// This macro generates type-safe methods for contract operations including
/// execute messages, queries, and response handling.
///
/// # Attributes
///
/// - `#[contract_messages(contract = "contract_name")]` - Specifies which contract
/// - `#[execute]` - Marks methods as execute operations
/// - `#[query]` - Marks methods as query operations
///
/// # Example
///
/// ```rust
/// #[contract_messages(contract = "pool_manager")]
/// impl PoolManager {
///     #[execute]
///     pub async fn swap(&self, pool_id: String, offer_asset: Coin) -> TxResponse;
///     
///     #[query]
///     pub async fn get_pool(&self, pool_id: String) -> PoolInfo;
/// }
/// ```
#[proc_macro_attribute]
pub fn contract_messages(args: TokenStream, input: TokenStream) -> TokenStream {
    match contract_messages::expand_contract_messages(args, input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Generates configuration types and network management for contracts.
///
/// This is typically used internally by the `CosmWasmSdk` derive macro but can
/// be used independently for more fine-grained control.
///
/// # Example
///
/// ```rust
/// #[contract_config]
/// pub struct NetworkConfig {
///     pub rpc_url: String,
///     pub chain_id: String,
///     pub contracts: ContractAddresses,
/// }
/// ```
#[proc_macro_attribute] 
pub fn contract_config(_args: TokenStream, input: TokenStream) -> TokenStream {
    // For now, just pass through - this will be implemented later
    input
}

// Note: Users should import cosmwasm-sdk-gen-core directly for types and utilities
// as proc-macro crates cannot export regular items