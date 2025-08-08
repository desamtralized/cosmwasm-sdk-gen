//! Configuration management utilities for generated SDKs.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Configuration loader for network settings and contract addresses
#[derive(Debug, Clone)]
pub struct ConfigLoader {
    config_dir: String,
}

impl ConfigLoader {
    pub fn new<P: AsRef<Path>>(config_dir: P) -> Self {
        Self {
            config_dir: config_dir.as_ref().to_string_lossy().to_string(),
        }
    }
    
    /// Load network configuration from config files
    pub fn load_network_config(&self, network: &str) -> Result<NetworkConfig, ConfigError> {
        let network_file = format!("{}/network.toml", self.config_dir);
        let content = fs::read_to_string(&network_file)
            .map_err(|e| ConfigError::FileRead(network_file, e))?;
        
        let config: NetworkConfigFile = toml::from_str(&content)
            .map_err(|e| ConfigError::Parse(format!("network.toml: {}", e)))?;
        
        config.networks
            .get(network)
            .cloned()
            .ok_or_else(|| ConfigError::NetworkNotFound(network.to_string()))
    }
    
    /// Load contract addresses for a specific network
    pub fn load_contract_addresses(&self, network: &str) -> Result<HashMap<String, String>, ConfigError> {
        let contracts_file = format!("{}/contracts.toml", self.config_dir);
        let content = fs::read_to_string(&contracts_file)
            .map_err(|e| ConfigError::FileRead(contracts_file, e))?;
        
        let config: ContractsConfigFile = toml::from_str(&content)
            .map_err(|e| ConfigError::Parse(format!("contracts.toml: {}", e)))?;
        
        Ok(config.networks
            .get(network)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, v.address))
            .collect::<HashMap<_, _>>())
    }
    
    /// Load test configuration
    pub fn load_test_config(&self) -> Result<TestConfig, ConfigError> {
        let test_file = format!("{}/test.toml", self.config_dir);
        let content = fs::read_to_string(&test_file)
            .map_err(|e| ConfigError::FileRead(test_file, e))?;
        
        toml::from_str(&content)
            .map_err(|e| ConfigError::Parse(format!("test.toml: {}", e)))
    }
}

impl Default for ConfigLoader {
    fn default() -> Self {
        Self::new("config")
    }
}

/// Network configuration as stored in files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub network_name: String,
    pub chain_id: String,
    pub rpc_url: String,
    pub gas_price: String,
    pub gas_adjustment: f64,
    pub native_denom: String,
}

/// Network configuration file format
#[derive(Debug, Deserialize)]
struct NetworkConfigFile {
    networks: HashMap<String, NetworkConfig>,
}

/// Contract configuration in files
#[derive(Debug, Clone, Deserialize)]
struct ContractConfig {
    address: String,
    #[serde(default)]
    code_id: Option<u64>,
}

/// Contracts configuration file format
#[derive(Debug, Deserialize)]
struct ContractsConfigFile {
    networks: HashMap<String, HashMap<String, ContractConfig>>,
}

/// Test configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    pub test: TestSettings,
    pub wallets: HashMap<String, String>,
    pub tokens: HashMap<String, TestToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSettings {
    pub network: String,
    pub execute_writes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestToken {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub denom: Option<String>,
}

/// Configuration errors
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Failed to read config file {0}: {1}")]
    FileRead(String, std::io::Error),
    
    #[error("Failed to parse config: {0}")]
    Parse(String),
    
    #[error("Network '{0}' not found in configuration")]
    NetworkNotFound(String),
    
    #[error("Invalid contract address format")]
    InvalidContractAddress,
    
    #[error("Environment variable not found: {0}")]
    EnvVarNotFound(String),
}

/// Environment variable utilities
pub fn load_from_env() -> Result<NetworkConfig, ConfigError> {
    Ok(NetworkConfig {
        network_name: std::env::var("NETWORK_NAME")
            .map_err(|_| ConfigError::EnvVarNotFound("NETWORK_NAME".to_string()))?,
        chain_id: std::env::var("CHAIN_ID")
            .map_err(|_| ConfigError::EnvVarNotFound("CHAIN_ID".to_string()))?,
        rpc_url: std::env::var("RPC_URL")
            .map_err(|_| ConfigError::EnvVarNotFound("RPC_URL".to_string()))?,
        gas_price: std::env::var("GAS_PRICE").unwrap_or_else(|_| "0.01uom".to_string()),
        gas_adjustment: std::env::var("GAS_ADJUSTMENT")
            .unwrap_or_else(|_| "1.5".to_string())
            .parse()
            .unwrap_or(1.5),
        native_denom: std::env::var("NATIVE_DENOM").unwrap_or_else(|_| "uom".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;
    
    #[test]
    fn test_config_loader() {
        let temp_dir = TempDir::new().unwrap();
        let config_dir = temp_dir.path();
        
        // Create test config files
        let network_config = r#"
[networks.testnet]
network_name = "testnet"
chain_id = "mantra-dukong-1"
rpc_url = "https://rpc.dukong.mantrachain.io"
gas_price = "0.01uom"
gas_adjustment = 1.5
native_denom = "uom"
        "#;
        
        fs::write(config_dir.join("network.toml"), network_config).unwrap();
        
        let loader = ConfigLoader::new(config_dir);
        let config = loader.load_network_config("testnet").unwrap();
        
        assert_eq!(config.network_name, "testnet");
        assert_eq!(config.chain_id, "mantra-dukong-1");
    }
}