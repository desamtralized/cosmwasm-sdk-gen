use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{parse::Parse, parse::ParseStream, Error, Ident, ImplItem, ItemImpl, Result, Token};

/// Parse and expand the #[contract_messages] attribute macro
pub fn expand_contract_messages(args: TokenStream, input: TokenStream) -> Result<TokenStream2> {
    // Parse the attribute arguments
    let args: ContractMessageArgs = syn::parse(args)?;
    
    // Parse the impl block
    let impl_block: ItemImpl = syn::parse(input)?;
    
    // Generate contract message implementations
    let expanded = generate_contract_messages(&args, &impl_block)?;
    
    Ok(expanded)
}

/// Generate contract message implementations
fn generate_contract_messages(
    args: &ContractMessageArgs,
    impl_block: &ItemImpl,
) -> Result<TokenStream2> {
    let contract_name = &args.contract;
    let impl_type = &impl_block.self_ty;
    
    // Process each method in the impl block
    let mut execute_methods = Vec::new();
    let mut query_methods = Vec::new();
    
    for item in &impl_block.items {
        if let ImplItem::Fn(method) = item {
            let method_info = parse_method_attributes(method)?;
            
            match method_info.method_type {
                MethodType::Execute => {
                    execute_methods.push(generate_execute_method(contract_name, method)?);
                }
                MethodType::Query => {
                    query_methods.push(generate_query_method(contract_name, method)?);
                }
                MethodType::None => {
                    // Skip methods without annotations
                    continue;
                }
            }
        }
    }
    
    // Generate the complete implementation
    Ok(quote! {
        // Keep the original impl block for reference
        #impl_block
        
        // Generate contract-specific methods
        impl #impl_type {
            #(#execute_methods)*
            #(#query_methods)*
        }
        
        // Generate message types for this contract
        pub mod #contract_name {
            use super::*;
            
            /// Execute messages for this contract
            #[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
            #[serde(rename_all = "snake_case")]
            pub enum ExecuteMsg {
                // Generated execute message variants will be added here
            }
            
            /// Query messages for this contract  
            #[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
            #[serde(rename_all = "snake_case")]
            pub enum QueryMsg {
                // Generated query message variants will be added here
            }
        }
    })
}

/// Generate an execute method implementation
fn generate_execute_method(
    contract_name: &Ident,
    method: &syn::ImplItemFn,
) -> Result<TokenStream2> {
    let method_name = &method.sig.ident;
    let method_doc = format!("Execute {} operation on the {} contract", method_name, contract_name);
    
    // Extract parameters (skip &self)
    let params = method.sig.inputs.iter().skip(1).collect::<Vec<_>>();
    
    // Generate parameter names for the message construction
    let param_names = params.iter()
        .filter_map(|param| {
            if let syn::FnArg::Typed(pat_type) = param {
                if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                    Some(&pat_ident.ident)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    
    Ok(quote! {
        #[doc = #method_doc]
        pub async fn #method_name(
            &self,
            #(#params),*
        ) -> Result<cosmrs::proto::cosmos::base::abci::v1beta1::TxResponse, crate::Error> {
            let contract_addr = self.config.contracts.#contract_name
                .as_ref()
                .ok_or_else(|| crate::Error::Config(format!("{} contract not configured", stringify!(#contract_name))))?;
            
            let msg = #contract_name::ExecuteMsg::#method_name {
                #(#param_names),*
            };
            
            self.execute_contract(contract_addr, &msg, vec![]).await
        }
    })
}

/// Generate a query method implementation
fn generate_query_method(
    contract_name: &Ident,
    method: &syn::ImplItemFn,
) -> Result<TokenStream2> {
    let method_name = &method.sig.ident;
    let method_doc = format!("Query {} from the {} contract", method_name, contract_name);
    
    // Extract return type from Result<T, _>
    let return_type = extract_return_type(&method.sig.output)?;
    
    // Extract parameters (skip &self)
    let params = method.sig.inputs.iter().skip(1).collect::<Vec<_>>();
    
    // Generate parameter names for the message construction
    let param_names = params.iter()
        .filter_map(|param| {
            if let syn::FnArg::Typed(pat_type) = param {
                if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                    Some(&pat_ident.ident)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    
    Ok(quote! {
        #[doc = #method_doc]
        pub async fn #method_name(
            &self,
            #(#params),*
        ) -> Result<#return_type, crate::Error> {
            let contract_addr = self.config.contracts.#contract_name
                .as_ref()
                .ok_or_else(|| crate::Error::Config(format!("{} contract not configured", stringify!(#contract_name))))?;
            
            let query = #contract_name::QueryMsg::#method_name {
                #(#param_names),*
            };
            
            self.query_contract(contract_addr, &query).await
        }
    })
}

/// Extract return type from method signature
fn extract_return_type(output: &syn::ReturnType) -> Result<syn::Type> {
    match output {
        syn::ReturnType::Default => {
            Err(Error::new_spanned(output, "Query methods must have a return type"))
        }
        syn::ReturnType::Type(_, ty) => {
            // If it's Result<T, E>, extract T
            if let syn::Type::Path(type_path) = &**ty {
                if let Some(segment) = type_path.path.segments.last() {
                    if segment.ident == "Result" {
                        if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                            if let Some(syn::GenericArgument::Type(inner_type)) = args.args.first() {
                                return Ok(inner_type.clone());
                            }
                        }
                    }
                }
            }
            Ok((**ty).clone())
        }
    }
}

/// Parse method attributes to determine if it's execute/query
fn parse_method_attributes(method: &syn::ImplItemFn) -> Result<MethodInfo> {
    let mut method_type = MethodType::None;
    
    for attr in &method.attrs {
        if attr.path().is_ident("execute") {
            method_type = MethodType::Execute;
        } else if attr.path().is_ident("query") {
            method_type = MethodType::Query;
        }
    }
    
    Ok(MethodInfo { method_type })
}

/// Parse contract message arguments from #[contract_messages(contract = "name")]
#[derive(Debug)]
struct ContractMessageArgs {
    contract: Ident,
}

impl Parse for ContractMessageArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        // Parse: contract = "contract_name"
        let _: Ident = input.parse()?; // "contract"
        let _: Token![=] = input.parse()?;
        let contract_str: syn::LitStr = input.parse()?;
        
        let contract = format_ident!("{}", contract_str.value());
        
        Ok(ContractMessageArgs { contract })
    }
}

#[derive(Debug)]
enum MethodType {
    Execute,
    Query,
    None,
}

#[derive(Debug)]
struct MethodInfo {
    method_type: MethodType,
}