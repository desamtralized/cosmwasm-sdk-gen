use syn::{Data, DeriveInput, Error, Fields, Result};

/// Validate that the struct is appropriate for SDK generation
pub fn validate_sdk_struct(input: &DeriveInput) -> Result<()> {
    // Must be a struct
    match &input.data {
        Data::Struct(data_struct) => {
            validate_struct_fields(data_struct)?;
        }
        Data::Enum(_) => {
            return Err(Error::new_spanned(
                input,
                "CosmWasmSdk can only be derived for structs, not enums",
            ));
        }
        Data::Union(_) => {
            return Err(Error::new_spanned(
                input,
                "CosmWasmSdk can only be derived for structs, not unions",
            ));
        }
    }
    
    // Must have #[sdk(...)] attribute
    let has_sdk_attr = input.attrs.iter().any(|attr| attr.path().is_ident("sdk"));
    if !has_sdk_attr {
        return Err(Error::new_spanned(
            input,
            "Missing required #[sdk(...)] attribute",
        ));
    }
    
    Ok(())
}

/// Validate struct fields
fn validate_struct_fields(data_struct: &syn::DataStruct) -> Result<()> {
    match &data_struct.fields {
        Fields::Named(fields) => {
            if fields.named.is_empty() {
                return Err(Error::new_spanned(
                    fields,
                    "SDK struct must have at least one field",
                ));
            }
            
            // Each field should either have #[contract(...)] or be ignored
            for field in &fields.named {
                validate_field(field)?;
            }
        }
        Fields::Unnamed(fields) => {
            return Err(Error::new_spanned(
                fields,
                "SDK struct must use named fields, not tuple fields",
            ));
        }
        Fields::Unit => {
            return Err(Error::new_spanned(
                &data_struct.fields,
                "SDK struct cannot be a unit struct",
            ));
        }
    }
    
    Ok(())
}

/// Validate individual field
fn validate_field(field: &syn::Field) -> Result<()> {
    // For now, just ensure the field has a name
    if field.ident.is_none() {
        return Err(Error::new_spanned(
            field,
            "All fields must have names",
        ));
    }
    
    Ok(())
}