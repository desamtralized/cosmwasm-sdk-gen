//! Testing utilities and framework for generated SDKs.

use crate::config::{ConfigLoader, NetworkConfig, TestConfig};
use crate::error::{GenericSdkError, SdkResult};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Test environment manager for SDK integration tests
#[derive(Debug)]
pub struct TestEnvironment {
    pub config: TestConfig,
    pub network_config: NetworkConfig,
    config_loader: ConfigLoader,
    test_data: Arc<Mutex<HashMap<String, serde_json::Value>>>,
}

impl TestEnvironment {
    /// Create a new test environment
    pub fn new() -> SdkResult<Self> {
        let config_loader = ConfigLoader::default();
        let config = config_loader.load_test_config()
            .map_err(|e| GenericSdkError::Config(e.to_string()))?;
        
        let network_config = config_loader.load_network_config(&config.test.network)
            .map_err(|e| GenericSdkError::Config(e.to_string()))?;
        
        Ok(Self {
            config,
            network_config,
            config_loader,
            test_data: Arc::new(Mutex::new(HashMap::new())),
        })
    }
    
    /// Check if write operations should be executed
    pub fn should_execute_writes(&self) -> bool {
        self.config.test.execute_writes || 
        std::env::var("EXECUTE_WRITES")
            .unwrap_or_else(|_| "false".to_string())
            .to_lowercase() == "true"
    }
    
    /// Get test wallet mnemonic
    pub fn get_test_wallet(&self, name: &str) -> Option<&String> {
        self.config.wallets.get(name)
    }
    
    /// Store test data for sharing between tests
    pub async fn store_test_data(&self, key: String, value: serde_json::Value) {
        let mut data = self.test_data.lock().await;
        data.insert(key, value);
    }
    
    /// Retrieve test data
    pub async fn get_test_data(&self, key: &str) -> Option<serde_json::Value> {
        let data = self.test_data.lock().await;
        data.get(key).cloned()
    }
    
    /// Setup test fixtures (contracts, pools, etc.)
    pub async fn setup_fixtures(&self) -> SdkResult<TestFixtures> {
        TestFixtures::new(self).await
    }
}

/// Test fixtures for common test objects
#[derive(Debug)]
pub struct TestFixtures {
    pub test_pools: Vec<String>,
    pub test_tokens: HashMap<String, TestTokenInfo>,
    pub contract_addresses: HashMap<String, String>,
}

impl TestFixtures {
    async fn new(env: &TestEnvironment) -> SdkResult<Self> {
        let mut fixtures = Self {
            test_pools: Vec::new(),
            test_tokens: HashMap::new(),
            contract_addresses: HashMap::new(),
        };
        
        // Load contract addresses
        let addresses = env.config_loader.load_contract_addresses(&env.config.test.network)
            .map_err(|e| GenericSdkError::Config(e.to_string()))?;
        fixtures.contract_addresses = addresses;
        
        // Setup test tokens
        for (name, token_config) in &env.config.tokens {
            fixtures.test_tokens.insert(name.clone(), TestTokenInfo {
                name: token_config.name.clone(),
                symbol: token_config.symbol.clone(),
                decimals: token_config.decimals,
                denom: token_config.denom.clone().unwrap_or_else(|| format!("u{}", name)),
            });
        }
        
        Ok(fixtures)
    }
    
    /// Get test pool ID (create if needed in write mode)
    pub async fn get_or_create_test_pool<C>(&mut self, client: &C, assets: Vec<&str>) -> SdkResult<String>
    where
        C: TestClient,
    {
        // Try to find existing pool with these assets
        for pool_id in &self.test_pools {
            if client.pool_has_assets(pool_id, assets.clone()).await? {
                return Ok(pool_id.clone());
            }
        }
        
        // Create new pool if in write mode
        if client.should_execute_writes() {
            let pool_id = client.create_test_pool(assets).await?;
            self.test_pools.push(pool_id.clone());
            Ok(pool_id)
        } else {
            Err(GenericSdkError::Other("No test pool available and write mode disabled".to_string()))
        }
    }
}

#[derive(Debug, Clone)]
pub struct TestTokenInfo {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub denom: String,
}

/// Trait for test client functionality
#[async_trait::async_trait]
pub trait TestClient {
    /// Check if a pool contains the specified assets
    async fn pool_has_assets(&self, pool_id: &str, assets: Vec<&str>) -> SdkResult<bool>;
    
    /// Create a test pool with the specified assets
    async fn create_test_pool(&self, assets: Vec<&str>) -> SdkResult<String>;
    
    /// Check if write operations should be executed
    fn should_execute_writes(&self) -> bool;
    
    /// Fund test wallet with tokens
    async fn fund_test_wallet(&self, tokens: Vec<(&str, u128)>) -> SdkResult<()>;
}

/// Test utilities for common operations
pub struct TestUtils;

impl TestUtils {
    /// Create test coins for operations
    pub fn create_test_coin(denom: &str, amount: u128) -> cosmwasm_std::Coin {
        cosmwasm_std::Coin {
            denom: denom.to_string(),
            amount: cosmwasm_std::Uint128::from(amount),
        }
    }
    
    /// Create test coins with standard amounts
    pub fn standard_test_coins() -> Vec<cosmwasm_std::Coin> {
        vec![
            Self::create_test_coin("uom", 1_000_000),    // 1 OM
            Self::create_test_coin("uusdc", 1_000_000),  // 1 USDC
        ]
    }
    
    /// Generate a unique test identifier
    pub fn generate_test_id(prefix: &str) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("{}_{}", prefix, timestamp)
    }
    
    /// Wait for transaction to be processed
    pub async fn wait_for_tx(_tx_hash: &str, max_wait_seconds: u64) -> SdkResult<()> {
        let wait_duration = std::time::Duration::from_secs(max_wait_seconds);
        tokio::time::sleep(wait_duration).await;
        // In a real implementation, this would query the blockchain for tx status
        Ok(())
    }
}

/// Test assertion helpers
pub struct TestAssertions;

impl TestAssertions {
    /// Assert transaction succeeded
    pub fn assert_tx_success<T>(result: &Result<T, GenericSdkError>) {
        if let Err(e) = result {
            panic!("Transaction should have succeeded, but failed with: {}", e);
        }
    }
    
    /// Assert transaction failed with specific error type
    pub fn assert_tx_failed_with<T>(result: &Result<T, GenericSdkError>, expected_error: &str) {
        match result {
            Ok(_) => panic!("Transaction should have failed, but succeeded"),
            Err(e) => {
                let error_msg = e.to_string();
                assert!(
                    error_msg.contains(expected_error),
                    "Expected error '{}', but got '{}'", expected_error, error_msg
                );
            }
        }
    }
    
    /// Assert balance is approximately equal (for decimal precision issues)
    pub fn assert_balance_approx_equal(
        actual: &cosmwasm_std::Coin,
        expected: &cosmwasm_std::Coin,
        tolerance: u128,
    ) {
        assert_eq!(actual.denom, expected.denom);
        
        let diff = if actual.amount > expected.amount {
            actual.amount - expected.amount
        } else {
            expected.amount - actual.amount
        };
        
        assert!(
            diff.u128() <= tolerance,
            "Balance difference {} exceeds tolerance {}", diff, tolerance
        );
    }
}

/// Macros for common test patterns
#[macro_export]
macro_rules! integration_test {
    ($name:ident, $client_type:ty, $test_body:expr) => {
        #[tokio::test]
        async fn $name() {
            let env = TestEnvironment::new().expect("Failed to create test environment");
            let client: $client_type = create_test_client(&env).await.expect("Failed to create test client");
            let fixtures = env.setup_fixtures().await.expect("Failed to setup fixtures");
            
            $test_body(client, fixtures, env).await;
        }
    };
}

#[macro_export]
macro_rules! skip_without_writes {
    ($env:expr) => {
        if !$env.should_execute_writes() {
            println!("Skipping test - set EXECUTE_WRITES=true to enable");
            return;
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_utils_create_coin() {
        let coin = TestUtils::create_test_coin("uom", 1_000_000);
        assert_eq!(coin.denom, "uom");
        assert_eq!(coin.amount.u128(), 1_000_000);
    }
    
    #[test]
    fn test_generate_unique_id() {
        let id1 = TestUtils::generate_test_id("test");
        let id2 = TestUtils::generate_test_id("test");
        assert_ne!(id1, id2);
        assert!(id1.starts_with("test_"));
    }
}