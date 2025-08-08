use syn::{Attribute, Error, Lit, Meta, Result};

/// Parse SDK-level attributes from #[sdk(...)]
pub fn parse_sdk_attributes(attrs: &[Attribute]) -> Result<SdkAttributes> {
    let mut name = None;
    let mut client_name = None;
    
    for attr in attrs {
        if attr.path().is_ident("sdk") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") {
                    let value: Lit = meta.value()?.parse()?;
                    if let Lit::Str(s) = value {
                        name = Some(s.value());
                    }
                } else if meta.path.is_ident("client") {
                    let value: Lit = meta.value()?.parse()?;
                    if let Lit::Str(s) = value {
                        client_name = Some(s.value());
                    }
                }
                Ok(())
            })?;
        }
    }
    
    let name = name.ok_or_else(|| Error::new_spanned(
        &attrs[0], 
        "Missing required 'name' attribute in #[sdk(...)]"
    ))?;
    
    let client_name = client_name.unwrap_or_else(|| format!("{}Client", name));
    
    Ok(SdkAttributes { name, client_name })
}

/// Parse contract-level attributes from #[contract(...)]
pub fn parse_contract_attributes(attrs: &[Attribute]) -> Result<Option<ContractAttributes>> {
    for attr in attrs {
        if attr.path().is_ident("contract") {
            let mut name = None;
            let mut required = false;
            
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") {
                    let value: Lit = meta.value()?.parse()?;
                    if let Lit::Str(s) = value {
                        name = Some(s.value());
                    }
                } else if meta.path.is_ident("required") {
                    required = true;
                }
                Ok(())
            })?;
            
            if let Some(name) = name {
                return Ok(Some(ContractAttributes { name, required }));
            }
        }
    }
    
    Ok(None)
}

#[derive(Debug)]
pub struct SdkAttributes {
    pub name: String,
    pub client_name: String,
}

#[derive(Debug)]
pub struct ContractAttributes {
    pub name: String,
    pub required: bool,
}