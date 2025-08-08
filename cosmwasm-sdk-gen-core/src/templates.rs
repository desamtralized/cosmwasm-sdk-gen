//! Code generation templates for common SDK patterns.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

/// Generate a complete testing module for the SDK
pub fn generate_test_module(sdk_name: &str, client_name: &str) -> TokenStream {
    let test_mod_name = format_ident!("{}_testing", sdk_name.to_lowercase());
    let client_type = format_ident!("{}", client_name);
    let create_client_fn = format_ident!("create_{}_client", client_name.to_lowercase());
    
    quote! {
        #[cfg(test)]
        pub mod #test_mod_name {
            use super::*;
            use cosmwasm_sdk_gen_core::testing::*;
            
            /// Create a test client with default configuration
            pub async fn #create_client_fn() -> Result<#client_type, Box<dyn std::error::Error>> {
                let env = TestEnvironment::new()?;
                let client = #client_type::new(env.network_config.clone()).await?;
                
                // Configure with test wallet if available
                if let Some(mnemonic) = env.get_test_wallet("primary") {
                    let wallet = create_test_wallet_from_mnemonic(mnemonic)?;
                    Ok(client.with_wallet(wallet))
                } else {
                    Ok(client)
                }
            }
            
            /// Create test wallet from mnemonic
            fn create_test_wallet_from_mnemonic(mnemonic: &str) -> Result<TestWallet, Box<dyn std::error::Error>> {
                // Implementation would create wallet from mnemonic
                todo!("Implement wallet creation")
            }
            
            /// Helper struct for test wallet
            pub struct TestWallet {
                mnemonic: String,
                address: String,
            }
            
            impl crate::Wallet for TestWallet {
                type Error = Box<dyn std::error::Error>;
                
                fn address(&self) -> Result<String, Self::Error> {
                    Ok(self.address.clone())
                }
                
                fn can_sign(&self) -> bool {
                    true
                }
            }
            
            /// Common test utilities
            pub struct TestHelpers;
            
            impl TestHelpers {
                /// Create a test pool for integration tests
                pub async fn create_test_pool(
                    client: &#client_type,
                    assets: Vec<&str>,
                ) -> Result<String, Box<dyn std::error::Error>> {
                    // Implementation would create a test pool
                    todo!("Implement test pool creation")
                }
                
                /// Fund test wallet with tokens
                pub async fn fund_test_wallet(
                    client: &#client_type,
                    tokens: Vec<(&str, u128)>,
                ) -> Result<(), Box<dyn std::error::Error>> {
                    // Implementation would fund wallet (in testnet only)
                    todo!("Implement wallet funding")
                }
                
                /// Wait for transaction confirmation
                pub async fn wait_for_tx_confirmation(
                    tx_hash: &str,
                    max_wait_secs: u64,
                ) -> Result<(), Box<dyn std::error::Error>> {
                    TestUtils::wait_for_tx(tx_hash, max_wait_secs).await?;
                    Ok(())
                }
            }
        }
    }
}

/// Generate configuration types and loading utilities
pub fn generate_config_types(sdk_name: &str, contracts: &[String]) -> TokenStream {
    let config_name = format_ident!("{}Config", sdk_name);
    let addresses_name = format_ident!("{}Addresses", sdk_name);
    
    let contract_fields: Vec<_> = contracts.iter().map(|contract| {
        let field_name = format_ident!("{}", contract);
        let doc = format!("Address of the {} contract", contract);
        
        quote! {
            #[doc = #doc]
            pub #field_name: Option<String>,
        }
    }).collect();
    
    let contract_getters: Vec<_> = contracts.iter().map(|contract| {
        let field_name = format_ident!("{}", contract);
        let getter_name = format_ident!("get_{}_address", contract);
        let doc = format!("Get the {} contract address", contract);
        
        quote! {
            #[doc = #doc]
            pub fn #getter_name(&self) -> Option<&str> {
                self.#field_name.as_deref()
            }
        }
    }).collect();
    
    quote! {
        /// Network configuration
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct #config_name {
            /// Network name (testnet, mainnet, etc.)
            pub network_name: String,
            /// Chain ID
            pub chain_id: String,
            /// RPC endpoint URL
            pub rpc_url: String,
            /// Gas price for transactions
            pub gas_price: String,
            /// Gas adjustment multiplier
            pub gas_adjustment: f64,
            /// Native token denomination
            pub native_denom: String,
            /// Contract addresses
            pub contracts: #addresses_name,
        }
        
        /// Contract addresses configuration
        #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
        pub struct #addresses_name {
            #(#contract_fields)*
        }
        
        impl #addresses_name {
            #(#contract_getters)*
        }
        
        impl #config_name {
            /// Load configuration from files
            pub fn load_from_files(config_dir: &str, network: &str) -> Result<Self, ConfigError> {
                let loader = cosmwasm_sdk_gen_core::config::ConfigLoader::new(config_dir);
                let network_config = loader.load_network_config(network)?;
                let contract_addresses = loader.load_contract_addresses(network)?;
                
                let mut addresses = #addresses_name::default();
                // Contract addresses would be loaded here
                // This is a placeholder for the actual implementation
                
                Ok(Self {
                    network_name: network_config.network_name,
                    chain_id: network_config.chain_id,
                    rpc_url: network_config.rpc_url,
                    gas_price: network_config.gas_price,
                    gas_adjustment: network_config.gas_adjustment,
                    native_denom: network_config.native_denom,
                    contracts: addresses,
                })
            }
            
            /// Load configuration from environment variables
            pub fn load_from_env() -> Result<Self, ConfigError> {
                use cosmwasm_sdk_gen_core::config::load_from_env;
                let network_config = load_from_env()?;
                
                Ok(Self {
                    network_name: network_config.network_name,
                    chain_id: network_config.chain_id,
                    rpc_url: network_config.rpc_url,
                    gas_price: network_config.gas_price,
                    gas_adjustment: network_config.gas_adjustment,
                    native_denom: network_config.native_denom,
                    contracts: #addresses_name::default(),
                })
            }
        }
    }
}

/// Generate error types specific to the SDK
pub fn generate_error_types(sdk_name: &str) -> TokenStream {
    let error_name = format_ident!("{}Error", sdk_name);
    let result_name = format_ident!("{}Result", sdk_name);
    
    quote! {
        /// Comprehensive error type for SDK operations
        #[derive(Debug, thiserror::Error)]
        pub enum #error_name {
            #[error("RPC error: {0}")]
            Rpc(String),
            
            #[error("Contract error: {0}")]
            Contract(String),
            
            #[error("Wallet error: {0}")]
            Wallet(String),
            
            #[error("Transaction error: {0}")]
            Transaction(String),
            
            #[error("Network error: {0}")]
            Network(String),
            
            #[error("Configuration error: {0}")]
            Config(String),
            
            #[error("Validation error: {0}")]
            Validation(String),
            
            #[error("Serialization error: {0}")]
            Serialization(#[from] serde_json::Error),
            
            #[error("Other error: {0}")]
            Other(String),
        }
        
        impl cosmwasm_sdk_gen_core::error::SdkError for #error_name {
            fn into_sdk_error(self) -> cosmwasm_sdk_gen_core::error::GenericSdkError {
                match self {
                    #error_name::Rpc(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Rpc(msg),
                    #error_name::Contract(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Contract(msg),
                    #error_name::Wallet(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Wallet(msg),
                    #error_name::Transaction(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Transaction(msg),
                    #error_name::Network(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Network(msg),
                    #error_name::Config(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Config(msg),
                    #error_name::Validation(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Validation(msg),
                    #error_name::Serialization(e) => cosmwasm_sdk_gen_core::error::GenericSdkError::Serialization(e),
                    #error_name::Other(msg) => cosmwasm_sdk_gen_core::error::GenericSdkError::Other(msg),
                }
            }
            
            fn is_retryable(&self) -> bool {
                matches!(self, 
                    #error_name::Network(_) | 
                    #error_name::Rpc(_)
                )
            }
            
            fn category(&self) -> cosmwasm_sdk_gen_core::error::ErrorCategory {
                match self {
                    #error_name::Rpc(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Network,
                    #error_name::Contract(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Contract,
                    #error_name::Wallet(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Wallet,
                    #error_name::Transaction(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Transaction,
                    #error_name::Network(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Network,
                    #error_name::Config(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Configuration,
                    #error_name::Validation(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Validation,
                    #error_name::Serialization(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Serialization,
                    #error_name::Other(_) => cosmwasm_sdk_gen_core::error::ErrorCategory::Other,
                }
            }
        }
        
        /// Convenience result type
        pub type #result_name<T> = Result<T, #error_name>;
    }
}

/// Generate example integration tests
pub fn generate_integration_tests(client_name: &str, contracts: &[String]) -> TokenStream {
    let client_type = format_ident!("{}", client_name);
    let test_mod = format_ident!("{}_integration_tests", client_name.to_lowercase());
    
    let test_functions = contracts.iter().map(|contract| {
        let test_name = format_ident!("test_{}_operations", contract);
        let _doc = format!("Integration test for {} contract operations", contract);
        
        quote! {
            #[tokio::test]
            async fn #test_name() {
                let env = TestEnvironment::new().expect("Failed to create test environment");
                
                // Skip if write operations are not enabled
                skip_without_writes!(env);
                
                let client = create_test_client(&env).await.expect("Failed to create client");
                let mut fixtures = env.setup_fixtures().await.expect("Failed to setup fixtures");
                
                // Test contract operations
                // This would be expanded with actual test logic
                println!("Testing {} contract operations", stringify!(#contract));
            }
        }
    });
    
    quote! {
        #[cfg(test)]
        mod #test_mod {
            use super::*;
            use cosmwasm_sdk_gen_core::testing::*;
            
            #(#test_functions)*
            
            #[tokio::test]
            async fn test_client_creation() {
                let env = TestEnvironment::new().expect("Failed to create test environment");
                let client = #client_type::new(env.network_config.clone())
                    .await
                    .expect("Failed to create client");
                
                assert_eq!(client.config().network_name, env.network_config.network_name);
            }
            
            #[tokio::test]
            async fn test_wallet_integration() {
                let env = TestEnvironment::new().expect("Failed to create test environment");
                
                if let Some(mnemonic) = env.get_test_wallet("primary") {
                    let client = #client_type::new(env.network_config.clone())
                        .await
                        .expect("Failed to create client");
                    
                    // Test wallet functionality
                    assert!(!client.has_wallet());
                    
                    // This would test actual wallet integration
                    println!("Wallet integration test completed");
                }
            }
        }
    }
}