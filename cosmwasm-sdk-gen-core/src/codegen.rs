//! Code generation utilities and templates for SDK generation.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::Type;

/// Code generation context passed between generators
#[derive(Clone)]
pub struct CodegenContext {
    pub sdk_name: String,
    pub client_name: String,
    pub error_type: String,
    pub contracts: Vec<ContractInfo>,
}

#[derive(Clone)]
pub struct ContractInfo {
    pub name: String,
    pub field_name: Ident,
    pub required: bool,
    pub methods: Vec<MethodInfo>,
}

#[derive(Clone)]
pub struct MethodInfo {
    pub name: String,
    pub method_type: MethodType,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
}

#[derive(Clone)]
pub struct Parameter {
    pub name: String,
    pub param_type: Type,
    pub optional: bool,
}

#[derive(Clone, PartialEq)]
pub enum MethodType {
    Execute,
    Query,
}

/// Generate the main client implementation
pub fn generate_client_impl(ctx: &CodegenContext) -> TokenStream {
    let client_name = format_ident!("{}", ctx.client_name);
    let error_type = format_ident!("{}", ctx.error_type);
    
    let contract_methods = ctx.contracts.iter().map(|contract| {
        generate_contract_methods(contract, &error_type)
    });
    
    quote! {
        impl #client_name {
            /// Create a new client instance
            pub async fn new(config: NetworkConfig) -> Result<Self, #error_type> {
                let rpc_client = cosmrs::rpc::HttpClient::new(config.rpc_url.as_str())
                    .map_err(|e| #error_type::Network(format!("Failed to create RPC client: {}", e)))?;
                
                Ok(Self {
                    config,
                    wallet: None,
                    rpc_client: std::sync::Arc::new(tokio::sync::Mutex::new(rpc_client)),
                })
            }
            
            /// Set wallet for signing transactions
            pub fn with_wallet(mut self, wallet: impl Into<Box<dyn crate::Wallet>>) -> Self {
                self.wallet = Some(wallet.into());
                self
            }
            
            /// Get network configuration
            pub fn config(&self) -> &NetworkConfig {
                &self.config
            }
            
            /// Execute a contract message
            async fn execute_contract<T: serde::Serialize>(
                &self,
                contract_addr: &str,
                msg: &T,
                funds: Vec<cosmwasm_std::Coin>,
            ) -> Result<cosmrs::proto::cosmos::base::abci::v1beta1::TxResponse, #error_type> {
                let wallet = self.wallet.as_ref()
                    .ok_or_else(|| #error_type::Wallet("No wallet configured".to_string()))?;
                
                // Implementation would use cosmrs to broadcast transaction
                todo!("Implement contract execution")
            }
            
            /// Query a contract
            async fn query_contract<Q: serde::Serialize, R: serde::de::DeserializeOwned>(
                &self,
                contract_addr: &str,
                query: &Q,
            ) -> Result<R, #error_type> {
                // Implementation would use RPC client to query
                todo!("Implement contract querying")
            }
            
            #(#contract_methods)*
        }
    }
}

/// Generate methods for a specific contract
fn generate_contract_methods(contract: &ContractInfo, error_type: &Ident) -> TokenStream {
    let execute_methods = contract.methods.iter()
        .filter(|m| m.method_type == MethodType::Execute)
        .map(|method| generate_execute_method(contract, method, error_type));
    
    let query_methods = contract.methods.iter()
        .filter(|m| m.method_type == MethodType::Query)
        .map(|method| generate_query_method(contract, method, error_type));
    
    quote! {
        #(#execute_methods)*
        #(#query_methods)*
    }
}

/// Generate an execute method
fn generate_execute_method(
    contract: &ContractInfo,
    method: &MethodInfo,
    error_type: &Ident,
) -> TokenStream {
    let method_name = format_ident!("{}", method.name);
    let contract_field = &contract.field_name;
    let contract_name = format_ident!("{}", contract.name);
    
    let params = method.parameters.iter().map(|p| {
        let name = format_ident!("{}", p.name);
        let ty = &p.param_type;
        quote! { #name: #ty }
    });
    
    let param_assignments = method.parameters.iter().map(|p| {
        let name = format_ident!("{}", p.name);
        quote! { #name }
    });
    
    let doc = format!("Execute {} operation on {} contract", method.name, contract.name);
    
    quote! {
        #[doc = #doc]
        pub async fn #method_name(
            &self,
            #(#params),*
        ) -> Result<cosmrs::proto::cosmos::base::abci::v1beta1::TxResponse, #error_type> {
            let contract_addr = if let Some(addr) = &self.config.contracts.#contract_field {
                addr
            } else {
                return Err(#error_type::Config(format!("{} contract not configured", stringify!(#contract_field))));
            };
            
            let msg = #contract_name::ExecuteMsg::#method_name {
                #(#param_assignments),*
            };
            
            self.execute_contract(contract_addr, &msg, vec![]).await
        }
    }
}

/// Generate a query method  
fn generate_query_method(
    contract: &ContractInfo,
    method: &MethodInfo,
    error_type: &Ident,
) -> TokenStream {
    let method_name = format_ident!("{}", method.name);
    let contract_field = &contract.field_name;
    let contract_name = format_ident!("{}", contract.name);
    
    let params = method.parameters.iter().map(|p| {
        let name = format_ident!("{}", p.name);
        let ty = &p.param_type;
        quote! { #name: #ty }
    });
    
    let param_assignments = method.parameters.iter().map(|p| {
        let name = format_ident!("{}", p.name);
        quote! { #name }
    });
    
    let return_type = method.return_type.as_ref()
        .map(|t| quote! { #t })
        .unwrap_or_else(|| quote! { serde_json::Value });
    
    let doc = format!("Query {} from {} contract", method.name, contract.name);
    
    quote! {
        #[doc = #doc]
        pub async fn #method_name(
            &self,
            #(#params),*
        ) -> Result<#return_type, #error_type> {
            let contract_addr = if let Some(addr) = &self.config.contracts.#contract_field {
                addr
            } else {
                return Err(#error_type::Config(format!("{} contract not configured", stringify!(#contract_field))));
            };
            
            let query = #contract_name::QueryMsg::#method_name {
                #(#param_assignments),*
            };
            
            self.query_contract(contract_addr, &query).await
        }
    }
}

/// Generate message enum for a contract
pub fn generate_contract_messages(contract: &ContractInfo) -> TokenStream {
    let contract_name = format_ident!("{}", contract.name);
    
    let execute_variants = contract.methods.iter()
        .filter(|m| m.method_type == MethodType::Execute)
        .map(|method| generate_message_variant(method));
    
    let query_variants = contract.methods.iter()
        .filter(|m| m.method_type == MethodType::Query)
        .map(|method| generate_message_variant(method));
    
    quote! {
        pub mod #contract_name {
            use super::*;
            
            #[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
            #[serde(rename_all = "snake_case")]
            pub enum ExecuteMsg {
                #(#execute_variants,)*
            }
            
            #[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
            #[serde(rename_all = "snake_case")]
            pub enum QueryMsg {
                #(#query_variants,)*
            }
        }
    }
}

/// Generate a message variant for execute/query enums
fn generate_message_variant(method: &MethodInfo) -> TokenStream {
    let variant_name = format_ident!("{}", pascal_case(&method.name));
    
    if method.parameters.is_empty() {
        quote! { #variant_name }
    } else {
        let fields = method.parameters.iter().map(|p| {
            let name = format_ident!("{}", p.name);
            let ty = &p.param_type;
            quote! { #name: #ty }
        });
        
        quote! {
            #variant_name {
                #(#fields),*
            }
        }
    }
}

/// Convert snake_case to PascalCase
fn pascal_case(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pascal_case() {
        assert_eq!(pascal_case("get_pool"), "GetPool");
        assert_eq!(pascal_case("create_pool"), "CreatePool");
        assert_eq!(pascal_case("swap"), "Swap");
    }
}