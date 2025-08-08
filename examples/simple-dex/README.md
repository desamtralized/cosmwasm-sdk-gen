# Simple DEX Example

This example demonstrates how to use `cosmwasm-sdk-gen` to create a comprehensive SDK for a simple decentralized exchange (DEX) with pool management, swapping, and farming capabilities.

## Overview

The Simple DEX example showcases:

- **Automatic SDK Generation**: Complete client generated from contract annotations
- **Multiple Contracts**: Pool manager, farm manager, and fee collector integration
- **Type-Safe Operations**: All contract operations are type-safe and well-documented
- **On-Chain Testing**: Real blockchain integration testing capabilities
- **Configuration Management**: Network and contract address management

## Generated SDK Features

The macro system generates:

- `SimpleDexClient`: Main client with all contract operations
- `SimpleDexConfig`: Network configuration management
- `SimpleDexAddresses`: Contract address configuration
- `SimpleDexError`: Comprehensive error handling
- Testing utilities for integration tests

## Usage

### 1. Basic Setup

```rust
use simple_dex::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration
    let config = SimpleDexConfig::load_from_files("config", "testnet")?;
    
    // Create client
    let client = SimpleDexClient::new(config).await?;
    
    // Optional: Add wallet for signing transactions
    let client = client.with_wallet(wallet);
    
    Ok(())
}
```

### 2. Pool Operations

```rust
// Get pool information
let pool = client.get_pool("pool_1".to_string()).await?;
println!("Pool has {} assets", pool.assets.len());

// List all pools
let pools = client.get_pools(Some(10)).await?;
println!("Found {} pools", pools.len());

// Simulate a swap
let simulation = client.simulate_swap(
    "pool_1".to_string(),
    Coin { denom: "uom".to_string(), amount: Uint128::from(1000000u128) },
    "uusdc".to_string()
).await?;
println!("Expected return: {}", simulation.return_amount);
```

### 3. Trading Operations

```rust
// Execute a swap
let tx = client.swap(
    "pool_1".to_string(),
    Coin { denom: "uom".to_string(), amount: Uint128::from(1000000u128) },
    "uusdc".to_string(),
    Some(Decimal::percent(5)) // 5% max slippage
).await?;
println!("Swap executed: {}", tx.txhash);

// Provide liquidity
let assets = vec![
    Coin { denom: "uom".to_string(), amount: Uint128::from(1000000u128) },
    Coin { denom: "uusdc".to_string(), amount: Uint128::from(1000000u128) },
];

let tx = client.provide_liquidity(
    "pool_1".to_string(),
    assets,
    Some(Decimal::percent(1)) // 1% slippage tolerance
).await?;
println!("Liquidity provided: {}", tx.txhash);
```

### 4. Farming Operations

```rust
// Stake LP tokens
let tx = client.stake(
    "pool_1".to_string(),
    Uint128::from(1000000u128)
).await?;
println!("Staked LP tokens: {}", tx.txhash);

// Check staking position
let position = client.get_position("mantra1...".to_string()).await?;
println!("Staked amount: {}", position.amount);

// Claim rewards
let tx = client.claim_rewards().await?;
println!("Rewards claimed: {}", tx.txhash);
```

## Testing

The example includes comprehensive integration tests:

```bash
# Run unit tests
cargo test

# Run integration tests (requires test configuration)
EXECUTE_WRITES=true cargo test

# Run specific test
cargo test test_swap_integration
```

### Test Configuration

1. Copy `config/test.toml.example` to `config/test.toml`
2. Update with your test network settings
3. Set `execute_writes = true` for full integration tests
4. Configure test wallets and tokens

### Integration Tests

```rust
#[tokio::test]
async fn test_complete_trading_flow() {
    let env = TestEnvironment::new().expect("Failed to setup test");
    skip_without_writes!(env);
    
    let client = create_test_client(&env).await.expect("Failed to create client");
    
    // 1. Create or find test pool
    let pool_id = setup_test_pool(&client).await?;
    
    // 2. Execute swap
    let result = client.swap(
        pool_id.clone(),
        TestUtils::create_test_coin("uom", 100_000),
        "uusdc".to_string(),
        Some(Decimal::percent(5))
    ).await;
    
    TestAssertions::assert_tx_success(&result);
    
    // 3. Provide liquidity
    let result = client.provide_liquidity(
        pool_id,
        TestUtils::standard_test_coins(),
        Some(Decimal::percent(1))
    ).await;
    
    TestAssertions::assert_tx_success(&result);
}
```

## Configuration

### Network Configuration (`config/network.toml`)

```toml
[networks.testnet]
network_name = "testnet"
chain_id = "mantra-dukong-1"
rpc_url = "https://rpc.dukong.mantrachain.io"
gas_price = "0.01uom"
gas_adjustment = 1.5
native_denom = "uom"
```

### Contract Addresses (`config/contracts.toml`)

```toml
[networks.testnet]
pool_manager = { address = "mantra1...", code_id = 123 }
farm_manager = { address = "mantra1...", code_id = 124 }
fee_collector = { address = "mantra1...", code_id = 125 }
```

### Test Settings (`config/test.toml`)

```toml
[test]
network = "testnet"
execute_writes = false

[wallets]
primary = "your test mnemonic here"

[tokens.om]
name = "OM Token"
symbol = "OM"
decimals = 6
denom = "uom"
```

## Architecture

### Contract Structure

The example defines three contracts:

1. **Pool Manager** (required): Core DEX functionality
   - Create pools
   - Execute swaps
   - Manage liquidity
   - Query pool information

2. **Farm Manager** (optional): Staking and rewards
   - Stake LP tokens
   - Distribute rewards
   - Manage farming positions

3. **Fee Collector** (optional): Protocol fee collection
   - Collect trading fees
   - Distribute fees to stakeholders

### Generated Code Structure

```
simple-dex/
├── src/lib.rs              # Contract definitions and annotations
├── config/                 # Configuration files
│   ├── network.toml       # Network settings
│   ├── contracts.toml     # Contract addresses
│   └── test.toml          # Test configuration
└── tests/                  # Integration tests
```

The macro generates (conceptually):

```rust
// Generated client
pub struct SimpleDexClient {
    config: SimpleDexConfig,
    wallet: Option<Box<dyn Wallet>>,
    rpc_client: Arc<Mutex<HttpClient>>,
}

// Generated configuration
pub struct SimpleDexConfig {
    pub network_name: String,
    pub chain_id: String,
    pub rpc_url: String,
    pub contracts: SimpleDexAddresses,
}

// Generated contract addresses
pub struct SimpleDexAddresses {
    pub pool_manager: Option<String>,
    pub farm_manager: Option<String>,
    pub fee_collector: Option<String>,
}

// Generated error types
pub enum SimpleDexError {
    Rpc(String),
    Contract(String),
    Wallet(String),
    // ... more variants
}
```

## Comparison with Manual Implementation

| Aspect | Manual SDK | Generated SDK |
|--------|------------|---------------|
| **Development Time** | Weeks | Minutes |
| **Type Safety** | Manual implementation | Automatic |
| **Testing Infrastructure** | Custom build | Generated |
| **Error Handling** | Custom types | Comprehensive |
| **Documentation** | Manual | Auto-generated |
| **Maintenance** | High effort | Automatic |

## Next Steps

1. **Customize Contracts**: Modify the contract definitions for your use case
2. **Add Operations**: Define additional execute/query methods
3. **Configure Networks**: Update configuration files for your networks
4. **Write Tests**: Create integration tests for your specific scenarios
5. **Deploy**: Use the generated SDK in your applications

## Troubleshooting

### Common Issues

1. **Compilation Errors**: Ensure all dependencies are correctly specified
2. **Missing Contracts**: Check that required contracts are marked as `required`
3. **Network Issues**: Verify RPC URLs and network configurations
4. **Test Failures**: Ensure `EXECUTE_WRITES=true` for integration tests

### Getting Help

- Check the main [README](../../README.md) for general information
- Look at the [CONTRIBUTING](../../CONTRIBUTING.md) guide for development help
- Open an issue on GitHub for bugs or feature requests

## License

This example is licensed under the MIT License - see the [LICENSE](../../LICENSE) file for details.