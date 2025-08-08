//! Utility functions for code generation and SDK development.

use heck::{ToPascalCase, ToSnakeCase};
use syn::{GenericArgument, Path, PathArguments, Type, TypePath};

/// Extract the inner type from Result<T, E>, Option<T>, etc.
pub fn extract_inner_type(ty: &Type, wrapper: &str) -> Option<Type> {
    if let Type::Path(TypePath { path, .. }) = ty {
        if let Some(segment) = path.segments.last() {
            if segment.ident == wrapper {
                if let PathArguments::AngleBracketed(args) = &segment.arguments {
                    if let Some(GenericArgument::Type(inner)) = args.args.first() {
                        return Some(inner.clone());
                    }
                }
            }
        }
    }
    None
}

/// Check if a type is wrapped in Result<T, E>
pub fn is_result_type(ty: &Type) -> bool {
    extract_inner_type(ty, "Result").is_some()
}

/// Check if a type is wrapped in Option<T>
pub fn is_option_type(ty: &Type) -> bool {
    extract_inner_type(ty, "Option").is_some()
}

/// Convert a type to its owned version (remove references)
pub fn to_owned_type(ty: &Type) -> Type {
    match ty {
        Type::Reference(type_ref) => (*type_ref.elem).clone(),
        _ => ty.clone(),
    }
}

/// Convert string to PascalCase
pub fn to_pascal_case(s: &str) -> String {
    s.to_pascal_case()
}

/// Convert string to snake_case
pub fn to_snake_case(s: &str) -> String {
    s.to_snake_case()
}

/// Generate a unique identifier with prefix
pub fn generate_unique_ident(prefix: &str) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{}_{}", prefix, id)
}

/// Validate that an identifier is a valid Rust identifier
pub fn is_valid_rust_ident(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    
    let mut chars = s.chars();
    
    // First character must be letter or underscore
    match chars.next() {
        Some('a'..='z') | Some('A'..='Z') | Some('_') => {},
        _ => return false,
    }
    
    // Remaining characters must be letter, digit, or underscore
    chars.all(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_'))
}

/// Convert a contract name to a valid field name
pub fn contract_name_to_field(name: &str) -> String {
    let snake = to_snake_case(name);
    if is_valid_rust_ident(&snake) {
        snake
    } else {
        format!("contract_{}", snake)
    }
}

/// Extract method name from a function signature
pub fn extract_method_name(method: &syn::ImplItemFn) -> String {
    method.sig.ident.to_string()
}

/// Check if a method has a specific attribute
pub fn method_has_attribute(method: &syn::ImplItemFn, attr_name: &str) -> bool {
    method.attrs.iter().any(|attr| {
        attr.path().is_ident(attr_name)
    })
}

/// Extract documentation from attributes
pub fn extract_doc_comments(attrs: &[syn::Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter_map(|attr| {
            if attr.path().is_ident("doc") {
                if let syn::Meta::NameValue(meta) = &attr.meta {
                    if let syn::Expr::Lit(expr_lit) = &meta.value {
                        if let syn::Lit::Str(lit_str) = &expr_lit.lit {
                            return Some(lit_str.value().trim().to_string());
                        }
                    }
                }
            }
            None
        })
        .collect()
}

/// Format documentation comments for code generation
pub fn format_doc_comment(docs: &[String]) -> String {
    if docs.is_empty() {
        return String::new();
    }
    
    docs.join("\n")
}

/// Create a sanitized module name from a string
pub fn sanitize_module_name(name: &str) -> String {
    let snake = to_snake_case(name);
    
    // Ensure it starts with a letter or underscore
    if snake.chars().next().map_or(false, |c| c.is_numeric()) {
        format!("mod_{}", snake)
    } else {
        snake
    }
}

/// Generate getter method name for a field
pub fn generate_getter_name(field_name: &str) -> String {
    if field_name.starts_with("get_") {
        field_name.to_string()
    } else {
        format!("get_{}", field_name)
    }
}

/// Generate setter method name for a field
pub fn generate_setter_name(field_name: &str) -> String {
    if field_name.starts_with("set_") {
        field_name.to_string()
    } else {
        format!("set_{}", field_name)
    }
}

/// Check if a path represents a CosmWasm standard type
pub fn is_cosmwasm_type(path: &Path) -> bool {
    if let Some(first) = path.segments.first() {
        matches!(first.ident.to_string().as_str(), 
            "Coin" | "Decimal" | "Uint128" | "Uint256" | "Addr" | "Binary")
    } else {
        false
    }
}

/// Generate import statements for common CosmWasm types
pub fn generate_cosmwasm_imports() -> proc_macro2::TokenStream {
    quote::quote! {
        use cosmwasm_std::{Addr, Binary, Coin, Decimal, Uint128, Uint256};
    }
}

/// Utility for working with file paths in code generation
pub mod file_utils {
    use std::path::{Path, PathBuf};
    
    /// Ensure a directory exists
    pub fn ensure_dir_exists(path: &Path) -> std::io::Result<()> {
        if !path.exists() {
            std::fs::create_dir_all(path)?;
        }
        Ok(())
    }
    
    /// Create a backup of an existing file
    pub fn backup_file(path: &Path) -> std::io::Result<PathBuf> {
        if path.exists() {
            let backup_path = path.with_extension("rs.backup");
            std::fs::copy(path, &backup_path)?;
            Ok(backup_path)
        } else {
            Ok(PathBuf::new())
        }
    }
    
    /// Write content to file with proper formatting
    pub fn write_formatted_rust(path: &Path, content: &str) -> std::io::Result<()> {
        // Parse and format the Rust code
        match syn::parse_file(content) {
            Ok(parsed) => {
                let formatted = prettyplease::unparse(&parsed);
                std::fs::write(path, formatted)
            }
            Err(_) => {
                // Fallback to writing unformatted if parsing fails
                std::fs::write(path, content)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{parse_quote, Type};
    
    #[test]
    fn test_extract_inner_type() {
        let result_type: Type = parse_quote!(Result<String, Error>);
        let inner = extract_inner_type(&result_type, "Result");
        assert!(inner.is_some());
        
        let option_type: Type = parse_quote!(Option<u64>);
        let inner = extract_inner_type(&option_type, "Option");
        assert!(inner.is_some());
    }
    
    #[test]
    fn test_case_conversions() {
        assert_eq!(to_pascal_case("pool_manager"), "PoolManager");
        assert_eq!(to_snake_case("PoolManager"), "pool_manager");
    }
    
    #[test]
    fn test_rust_ident_validation() {
        assert!(is_valid_rust_ident("pool_manager"));
        assert!(is_valid_rust_ident("_private"));
        assert!(is_valid_rust_ident("value123"));
        assert!(!is_valid_rust_ident("123invalid"));
        assert!(!is_valid_rust_ident(""));
        assert!(!is_valid_rust_ident("pool-manager"));
    }
    
    #[test]
    fn test_contract_name_conversion() {
        assert_eq!(contract_name_to_field("PoolManager"), "pool_manager");
        assert_eq!(contract_name_to_field("pool-manager"), "contract_pool_manager");
    }
    
    #[test]
    fn test_module_name_sanitization() {
        assert_eq!(sanitize_module_name("PoolManager"), "pool_manager");
        assert_eq!(sanitize_module_name("123invalid"), "mod_123_invalid");
    }
}