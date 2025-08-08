//! Core client functionality and traits for generated SDKs.

use cosmwasm_std::Coin;
use serde::{de::DeserializeOwned, Serialize};

/// Base client functionality that all generated clients inherit
#[async_trait::async_trait]
pub trait CosmWasmClient {
    type Error: std::error::Error + Send + Sync + 'static;
    type TxResponse;
    
    /// Execute a contract message with funds
    async fn execute_contract<T: Serialize + Send + Sync>(
        &self,
        contract_addr: &str,
        msg: &T,
        funds: Vec<Coin>,
    ) -> Result<Self::TxResponse, Self::Error>;
    
    /// Query a contract
    async fn query_contract<Q: Serialize + Send + Sync, R: DeserializeOwned>(
        &self,
        contract_addr: &str,
        query: &Q,
    ) -> Result<R, Self::Error>;
    
    /// Get account balances
    async fn get_balances(&self) -> Result<Vec<Coin>, Self::Error>;
    
    /// Get balance for specific denomination
    async fn get_balance(&self, denom: &str) -> Result<Coin, Self::Error>;
}

/// Wallet functionality for signing transactions
pub trait Wallet: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;
    
    /// Get the wallet address
    fn address(&self) -> Result<String, Self::Error>;
    
    /// Check if wallet can sign transactions
    fn can_sign(&self) -> bool;
}

/// Network configuration required by all clients
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub network_name: String,
    pub chain_id: String,
    pub rpc_url: String,
    pub gas_price: String,
    pub gas_adjustment: f64,
    pub native_denom: String,
}

impl NetworkConfig {
    /// Create a new network configuration
    pub fn new(
        network_name: String,
        chain_id: String,
        rpc_url: String,
    ) -> Self {
        Self {
            network_name,
            chain_id,
            rpc_url,
            gas_price: "0.01uom".to_string(),
            gas_adjustment: 1.5,
            native_denom: "uom".to_string(),
        }
    }
    
    /// Create configuration for testnet
    pub fn testnet() -> Self {
        Self::new(
            "testnet".to_string(),
            "mantra-dukong-1".to_string(),
            "https://rpc.dukong.mantrachain.io".to_string(),
        )
    }
    
    /// Create configuration for mainnet
    pub fn mainnet() -> Self {
        Self::new(
            "mainnet".to_string(),
            "mantra-1".to_string(),
            "https://rpc.mantrachain.io".to_string(),
        )
    }
}

/// Configuration for contract addresses
#[derive(Debug, Clone, Default)]
pub struct ContractConfig {
    pub address: String,
    pub code_id: Option<u64>,
}

impl ContractConfig {
    pub fn new(address: String) -> Self {
        Self {
            address,
            code_id: None,
        }
    }
    
    pub fn with_code_id(mut self, code_id: u64) -> Self {
        self.code_id = Some(code_id);
        self
    }
}