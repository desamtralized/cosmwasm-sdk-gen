//! Error types and handling for generated SDKs.

use thiserror::Error;

/// Base error trait that all generated SDK errors implement
pub trait SdkError: std::error::Error + Send + Sync + 'static {
    /// Convert to a generic SDK error
    fn into_sdk_error(self) -> GenericSdkError;
    
    /// Check if this error indicates a temporary failure that could be retried
    fn is_retryable(&self) -> bool {
        false
    }
    
    /// Get error category for logging and metrics
    fn category(&self) -> ErrorCategory;
}

/// Generic SDK error that can represent any SDK error
#[derive(Debug, Error)]
pub enum GenericSdkError {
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

impl SdkError for GenericSdkError {
    fn into_sdk_error(self) -> GenericSdkError {
        self
    }
    
    fn is_retryable(&self) -> bool {
        matches!(self, 
            GenericSdkError::Network(_) | 
            GenericSdkError::Rpc(_)
        )
    }
    
    fn category(&self) -> ErrorCategory {
        match self {
            GenericSdkError::Rpc(_) => ErrorCategory::Network,
            GenericSdkError::Contract(_) => ErrorCategory::Contract,
            GenericSdkError::Wallet(_) => ErrorCategory::Wallet,
            GenericSdkError::Transaction(_) => ErrorCategory::Transaction,
            GenericSdkError::Network(_) => ErrorCategory::Network,
            GenericSdkError::Config(_) => ErrorCategory::Configuration,
            GenericSdkError::Validation(_) => ErrorCategory::Validation,
            GenericSdkError::Serialization(_) => ErrorCategory::Serialization,
            GenericSdkError::Other(_) => ErrorCategory::Other,
        }
    }
}

/// Error categories for classification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    Network,
    Contract,
    Wallet,
    Transaction,
    Configuration,
    Validation,
    Serialization,
    Other,
}

/// Common error result type
pub type SdkResult<T> = Result<T, GenericSdkError>;

/// Error context for better error reporting
#[derive(Debug, Clone)]
pub struct ErrorContext {
    pub operation: String,
    pub contract: Option<String>,
    pub method: Option<String>,
    pub additional_info: std::collections::HashMap<String, String>,
}

impl ErrorContext {
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            contract: None,
            method: None,
            additional_info: std::collections::HashMap::new(),
        }
    }
    
    pub fn with_contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }
    
    pub fn with_method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }
    
    pub fn with_info(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.additional_info.insert(key.into(), value.into());
        self
    }
}

/// Enhanced error with context
#[derive(Debug, Error)]
#[error("{context:?}: {source}")]
pub struct ContextualError {
    pub context: ErrorContext,
    pub source: GenericSdkError,
}

impl ContextualError {
    pub fn new(context: ErrorContext, source: GenericSdkError) -> Self {
        Self { context, source }
    }
}

impl SdkError for ContextualError {
    fn into_sdk_error(self) -> GenericSdkError {
        self.source
    }
    
    fn is_retryable(&self) -> bool {
        self.source.is_retryable()
    }
    
    fn category(&self) -> ErrorCategory {
        self.source.category()
    }
}

/// Macro for creating contextual errors
#[macro_export]
macro_rules! sdk_error {
    ($category:ident, $msg:expr) => {
        GenericSdkError::$category($msg.to_string())
    };
    ($category:ident, $fmt:expr, $($args:expr),*) => {
        GenericSdkError::$category(format!($fmt, $($args),*))
    };
}

/// Macro for adding context to errors
#[macro_export]
macro_rules! with_context {
    ($result:expr, $operation:expr) => {
        $result.map_err(|e| ContextualError::new(
            ErrorContext::new($operation),
            e.into()
        ))
    };
    ($result:expr, $operation:expr, $contract:expr) => {
        $result.map_err(|e| ContextualError::new(
            ErrorContext::new($operation).with_contract($contract),
            e.into()
        ))
    };
    ($result:expr, $operation:expr, $contract:expr, $method:expr) => {
        $result.map_err(|e| ContextualError::new(
            ErrorContext::new($operation)
                .with_contract($contract)
                .with_method($method),
            e.into()
        ))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_error_categorization() {
        let error = GenericSdkError::Network("Connection failed".to_string());
        assert_eq!(error.category(), ErrorCategory::Network);
        assert!(error.is_retryable());
    }
    
    #[test]
    fn test_error_context() {
        let context = ErrorContext::new("swap")
            .with_contract("pool_manager")
            .with_method("execute_swap")
            .with_info("pool_id", "pool_1");
        
        assert_eq!(context.operation, "swap");
        assert_eq!(context.contract, Some("pool_manager".to_string()));
        assert_eq!(context.method, Some("execute_swap".to_string()));
        assert_eq!(context.additional_info.get("pool_id"), Some(&"pool_1".to_string()));
    }
    
    #[test]
    fn test_contextual_error() {
        let base_error = GenericSdkError::Contract("Pool not found".to_string());
        let context = ErrorContext::new("get_pool").with_contract("pool_manager");
        let contextual_error = ContextualError::new(context, base_error);
        
        assert_eq!(contextual_error.category(), ErrorCategory::Contract);
        assert!(!contextual_error.is_retryable());
    }
}