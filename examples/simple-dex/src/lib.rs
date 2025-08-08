//! # Simple DEX SDK Example
//! 
//! This example demonstrates how to use cosmwasm-sdk-gen to create a complete
//! SDK for a simple DEX with pool management and swap operations.

use cosmwasm_sdk_gen::{CosmWasmSdk, contract_messages, prelude::*};
use cosmwasm_std::{Coin, Decimal, Uint128};
use serde::{Deserialize, Serialize};

// Define the contract structure and generate the SDK
#[derive(CosmWasmSdk)]
#[sdk(name = "SimpleDexSdk", client = "SimpleDexClient")]
pub struct SimpleDexContracts {
    /// Pool manager contract handles pool operations
    #[contract(name = "pool_manager", required)]
    pub pool_manager: ContractConfig,
    
    /// Farm manager contract handles staking rewards (optional)
    #[contract(name = "farm_manager")]
    pub farm_manager: Option<ContractConfig>,
    
    /// Fee collector contract collects protocol fees (optional)
    #[contract(name = "fee_collector")]
    pub fee_collector: Option<ContractConfig>,
}

// Define pool manager operations
#[contract_messages(contract = "pool_manager")]
impl PoolManagerOps {
    /// Execute a token swap in a pool
    #[execute]
    pub async fn swap(
        &self,
        pool_id: String,
        offer_asset: Coin,
        ask_asset_denom: String,
        max_slippage: Option<Decimal>,
    ) -> TxResponse;
    
    /// Provide liquidity to a pool
    #[execute]  
    pub async fn provide_liquidity(
        &self,
        pool_id: String,
        assets: Vec<Coin>,
        slippage_tolerance: Option<Decimal>,
    ) -> TxResponse;
    
    /// Withdraw liquidity from a pool
    #[execute]
    pub async fn withdraw_liquidity(
        &self,
        pool_id: String,
        lp_amount: Uint128,
    ) -> TxResponse;
    
    /// Create a new trading pool
    #[execute]
    pub async fn create_pool(
        &self,
        asset_denoms: Vec<String>,
        asset_decimals: Vec<u8>,
        pool_fees: PoolFeeConfig,
    ) -> TxResponse;
    
    /// Get pool information
    #[query]
    pub async fn get_pool(&self, pool_id: String) -> PoolInfo;
    
    /// List all pools
    #[query]
    pub async fn get_pools(&self, limit: Option<u32>) -> Vec<PoolInfo>;
    
    /// Simulate a swap to preview results
    #[query]
    pub async fn simulate_swap(
        &self,
        pool_id: String,
        offer_asset: Coin,
        ask_asset_denom: String,
    ) -> SimulationResponse;
}

// Define farm manager operations (optional contract)
#[contract_messages(contract = "farm_manager")]
impl FarmManagerOps {
    /// Stake LP tokens to earn rewards
    #[execute]
    pub async fn stake(
        &self,
        pool_id: String,
        amount: Uint128,
    ) -> TxResponse;
    
    /// Unstake LP tokens
    #[execute]
    pub async fn unstake(
        &self,
        pool_id: String,
        amount: Uint128,
    ) -> TxResponse;
    
    /// Claim staking rewards
    #[execute]
    pub async fn claim_rewards(&self) -> TxResponse;
    
    /// Get staking position info
    #[query]
    pub async fn get_position(&self, address: String) -> StakingPosition;
    
    /// Get available rewards
    #[query]
    pub async fn get_rewards(&self, address: String) -> Vec<Coin>;
}

// Define response types that the queries return
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolInfo {
    pub pool_id: String,
    pub assets: Vec<PoolAsset>,
    pub total_share: Coin,
    pub pool_type: PoolType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolAsset {
    pub denom: String,
    pub amount: Uint128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PoolType {
    ConstantProduct,
    StableSwap { amplifier: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolFeeConfig {
    pub protocol_fee: Decimal,
    pub swap_fee: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResponse {
    pub return_amount: Uint128,
    pub spread_amount: Uint128,
    pub commission_amount: Uint128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingPosition {
    pub pool_id: String,
    pub amount: Uint128,
    pub rewards_debt: Uint128,
}

// Generated types will be available as:
// - SimpleDexClient: Main client with all methods
// - SimpleDexError: Comprehensive error type  
// - NetworkConfig: Network configuration
// - ContractAddresses: Contract address management
// - testing module: Test utilities

// The generated code provides methods like:
// ```rust
// let client = SimpleDexClient::new(network_config).await?
//     .with_wallet(wallet);
//
// // Type-safe method calls
// let pool = client.get_pool("pool_1".to_string()).await?;
// let simulation = client.simulate_swap(
//     "pool_1".to_string(),
//     offer_asset,
//     "uusdc".to_string()
// ).await?;
// let tx = client.swap(
//     "pool_1".to_string(),
//     offer_asset,
//     "uusdc".to_string(),
//     Some(Decimal::percent(5))
// ).await?;
// ```

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_sdk_gen_core::testing::*;
    
    // Integration tests would be generated/provided by the testing framework
    #[tokio::test]
    async fn test_swap_integration() {
        let env = TestEnvironment::new().expect("Failed to setup test environment");
        
        // Skip test if writes are not enabled
        skip_without_writes!(env);
        
        let client = create_test_client(&env).await.expect("Failed to create client");
        let mut fixtures = env.setup_fixtures().await.expect("Failed to setup fixtures");
        
        // Get or create test pool
        let pool_id = fixtures.get_or_create_test_pool(&client, vec!["uom", "uusdc"])
            .await
            .expect("Failed to setup test pool");
        
        // Execute swap
        let offer_asset = TestUtils::create_test_coin("uom", 100_000);
        let result = client.swap(
            pool_id,
            offer_asset,
            "uusdc".to_string(),
            Some(Decimal::percent(5))
        ).await;
        
        TestAssertions::assert_tx_success(&result);
    }
    
    #[tokio::test] 
    async fn test_provide_liquidity() {
        let env = TestEnvironment::new().expect("Failed to setup test environment");
        skip_without_writes!(env);
        
        let client = create_test_client(&env).await.expect("Failed to create client");
        let mut fixtures = env.setup_fixtures().await.expect("Failed to setup fixtures");
        
        let pool_id = fixtures.get_or_create_test_pool(&client, vec!["uom", "uusdc"])
            .await
            .expect("Failed to setup test pool");
        
        let assets = vec![
            TestUtils::create_test_coin("uom", 1_000_000),
            TestUtils::create_test_coin("uusdc", 1_000_000),
        ];
        
        let result = client.provide_liquidity(
            pool_id,
            assets,
            Some(Decimal::percent(1))
        ).await;
        
        TestAssertions::assert_tx_success(&result);
    }
}

// Helper function that would be generated by the testing framework
async fn create_test_client(env: &TestEnvironment) -> Result<SimpleDexClient, Box<dyn std::error::Error>> {
    // This would be generated to:
    // 1. Load test configuration
    // 2. Create network config
    // 3. Setup test wallet
    // 4. Return configured client
    todo!("Generated by testing framework")
}