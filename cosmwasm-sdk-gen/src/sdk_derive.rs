use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Result};

use crate::attributes::parse_sdk_attributes;
use crate::validation::validate_sdk_struct;

/// Expands the #[derive(CosmWasmSdk)] macro
pub fn expand_sdk_derive(input: DeriveInput) -> Result<TokenStream> {
    // Validate the input structure
    validate_sdk_struct(&input)?;
    
    // Parse SDK-level attributes  
    let sdk_attrs = crate::attributes::parse_sdk_attributes(&input.attrs)?;
    
    // Extract contract field information
    let contracts = extract_contract_fields(&input)?;
    
    // Generate the expanded code
    let expanded = generate_sdk_code(&input, &sdk_attrs, &contracts)?;
    
    Ok(expanded)
}

/// Extract contract field information from the struct
fn extract_contract_fields(input: &DeriveInput) -> Result<Vec<ContractField>> {
    let mut contracts = Vec::new();
    
    if let Data::Struct(data_struct) = &input.data {
        if let Fields::Named(fields) = &data_struct.fields {
            for field in &fields.named {
                if let Some(contract_attrs) = crate::attributes::parse_contract_attributes(&field.attrs)? {
                    contracts.push(ContractField {
                        name: field.ident.clone().unwrap(),
                        attrs: contract_attrs,
                        ty: field.ty.clone(),
                    });
                }
            }
        }
    }
    
    Ok(contracts)
}

/// Generate the complete SDK code
fn generate_sdk_code(
    input: &DeriveInput,
    sdk_attrs: &crate::attributes::SdkAttributes,
    contracts: &[ContractField],
) -> Result<TokenStream> {
    let _struct_name = &input.ident;
    let client_name = format_ident!("{}", sdk_attrs.client_name);
    let sdk_name = &sdk_attrs.name;
    
    // Generate client struct
    let client_code = generate_client_struct(&client_name, contracts)?;
    
    // Generate configuration types
    let config_code = generate_config_types(sdk_name, contracts)?;
    
    // Generate error types
    let error_code = generate_error_types(sdk_name)?;
    
    // Generate test utilities
    let test_code = generate_test_utilities(sdk_name, &client_name)?;
    
    // Generate implementation
    let impl_code = generate_client_implementation(&client_name, contracts)?;
    
    Ok(quote! {
        // Original struct remains unchanged
        #input
        
        #client_code
        #config_code
        #error_code
        #test_code
        #impl_code
    })
}

/// Generate the main client struct
fn generate_client_struct(client_name: &proc_macro2::Ident, _contracts: &[ContractField]) -> Result<TokenStream> {
    let doc = format!("Generated CosmWasm SDK client providing access to all contract operations.");
    
    Ok(quote! {
        #[doc = #doc]
        #[derive(Debug)]
        pub struct #client_name {
            /// Network configuration
            config: NetworkConfig,
            /// Optional wallet for signing transactions
            wallet: Option<Wallet>,
            /// RPC client for blockchain communication
            rpc_client: std::sync::Arc<tokio::sync::Mutex<cosmrs::rpc::HttpClient>>,
        }
    })
}

/// Generate configuration types
fn generate_config_types(sdk_name: &str, contracts: &[ContractField]) -> Result<TokenStream> {
    let config_doc = format!("Network configuration for {}", sdk_name);
    let addresses_doc = format!("Contract addresses for {}", sdk_name);
    
    // Generate contract address fields
    let contract_fields = contracts.iter().map(|contract| {
        let field_name = &contract.name;
        let field_doc = format!("Address of the {} contract", field_name);
        
        if contract.attrs.required {
            quote! {
                #[doc = #field_doc]
                pub #field_name: String,
            }
        } else {
            quote! {
                #[doc = #field_doc]
                pub #field_name: Option<String>,
            }
        }
    });
    
    Ok(quote! {
        #[doc = #config_doc]
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct NetworkConfig {
            /// Network name (e.g., "testnet", "mainnet")
            pub network_name: String,
            /// Chain ID for the network
            pub chain_id: String,
            /// RPC endpoint URL
            pub rpc_url: String,
            /// Gas price for transactions
            pub gas_price: String,
            /// Gas adjustment factor
            pub gas_adjustment: f64,
            /// Native denomination for the network
            pub native_denom: String,
            /// Contract addresses
            pub contracts: ContractAddresses,
        }
        
        #[doc = #addresses_doc]
        #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
        pub struct ContractAddresses {
            #(#contract_fields)*
        }
    })
}

/// Generate error types
fn generate_error_types(sdk_name: &str) -> Result<TokenStream> {
    let error_name = format_ident!("{}Error", sdk_name.replace("Sdk", ""));
    let error_doc = format!("Comprehensive error type for {} operations", sdk_name);
    
    Ok(quote! {
        #[doc = #error_doc]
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
            
            #[error("Serialization error: {0}")]
            Serialization(#[from] serde_json::Error),
            
            #[error("Network error: {0}")]
            Network(String),
            
            #[error("Configuration error: {0}")]
            Config(String),
            
            #[error("Validation error: {0}")]
            Validation(String),
            
            #[error("Other error: {0}")]
            Other(String),
        }
    })
}

/// Generate test utilities
fn generate_test_utilities(sdk_name: &str, client_name: &proc_macro2::Ident) -> Result<TokenStream> {
    let test_module_doc = format!("Testing utilities for {}", sdk_name);
    let create_client_doc = format!("Create a test instance of {}", client_name);
    
    Ok(quote! {
        #[doc = #test_module_doc]
        #[cfg(test)]
        pub mod testing {
            use super::*;
            
            #[doc = #create_client_doc]
            pub async fn create_test_client() -> Result<#client_name, Box<dyn std::error::Error>> {
                let config = load_test_config()?;
                Ok(#client_name::new(config).await?)
            }
            
            /// Load test configuration from environment or config files
            pub fn load_test_config() -> Result<NetworkConfig, Box<dyn std::error::Error>> {
                // Load from config/test.toml or environment variables
                todo!("Implement test config loading")
            }
            
            /// Check if write operations should be executed in tests
            pub fn should_execute_writes() -> bool {
                std::env::var("EXECUTE_WRITES")
                    .unwrap_or_else(|_| "false".to_string())
                    .to_lowercase() == "true"
            }
        }
    })
}

/// Generate client implementation
fn generate_client_implementation(client_name: &proc_macro2::Ident, _contracts: &[ContractField]) -> Result<TokenStream> {
    Ok(quote! {
        impl #client_name {
            /// Create a new client instance
            pub async fn new(config: NetworkConfig) -> Result<Self, Box<dyn std::error::Error>> {
                let rpc_client = cosmrs::rpc::HttpClient::new(config.rpc_url.as_str())?;
                
                Ok(Self {
                    config,
                    wallet: None,
                    rpc_client: std::sync::Arc::new(tokio::sync::Mutex::new(rpc_client)),
                })
            }
            
            /// Set the wallet for signing transactions
            pub fn with_wallet(mut self, wallet: Wallet) -> Self {
                self.wallet = Some(wallet);
                self
            }
            
            /// Get the current configuration
            pub fn config(&self) -> &NetworkConfig {
                &self.config
            }
            
            /// Check if a wallet is configured
            pub fn has_wallet(&self) -> bool {
                self.wallet.is_some()
            }
        }
    })
}

// Helper structures for parsing
#[derive(Debug)]
struct ContractField {
    name: proc_macro2::Ident,
    attrs: crate::attributes::ContractAttributes,
    ty: syn::Type,
}