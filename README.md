# CosmWasm SDK Generator

A powerful Rust procedural macro system that automatically generates comprehensive SDKs for CosmWasm smart contracts, complete with on-chain integration testing capabilities.

## Overview

This project provides a generic solution for creating type-safe, feature-rich SDKs for any CosmWasm project. Instead of manually writing client code, developers can use simple annotations to generate:

- **Type-safe client interfaces** for all contract operations
- **Configuration management** for networks and contract addresses
- **On-chain integration testing** infrastructure
- **Comprehensive error handling** and response parsing
- **Test utilities** for real blockchain testing

## Key Features

### 🚀 **Automatic Code Generation**
- Generate complete SDK clients from contract annotations
- Type-safe method signatures based on contract messages
- Automatic serialization/deserialization handling

### 🧪 **On-Chain Integration Testing** 
- Built-in testing framework for real blockchain interactions
- Automated test client creation and configuration
- Support for testnet and mainnet testing environments

### ⚙️ **Configuration Management**
- Network configuration with multiple environment support
- Contract address management per network
- Test environment setup and teardown

### 🛡️ **Error Handling**
- Comprehensive error types for all failure scenarios
- Detailed error messages and context
- Graceful handling of blockchain-specific errors

### 📦 **Developer Experience**
- Simple macro annotations for contract definitions
- Generated documentation and examples
- Extensible architecture for custom functionality

## Quick Start

### 1. Define Your Contracts

```rust
use cosmwasm_sdk_gen::*;

#[derive(CosmWasmSdk)]
#[sdk(name = "MyDexSdk", client = "MyDexClient")]
pub struct MyDexContracts {
    #[contract(name = "pool_manager", required)]
    pub pool_manager: ContractConfig,
    
    #[contract(name = "farm_manager")]
    pub farm_manager: Option<ContractConfig>,
}
```

### 2. Define Contract Messages

```rust
#[contract_messages(contract = "pool_manager")]
impl PoolManagerOps {
    #[execute]
    pub async fn swap(
        &self, 
        pool_id: String, 
        offer_asset: Coin, 
        max_slippage: Option<Decimal>
    ) -> Result<TxResponse, MyDexError>;
    
    #[query]
    pub async fn get_pool(&self, pool_id: String) -> Result<PoolInfo, MyDexError>;
    
    #[query] 
    pub async fn simulate_swap(
        &self,
        pool_id: String,
        offer_asset: Coin
    ) -> Result<SimulationResponse, MyDexError>;
}
```

### 3. Use Generated SDK

```rust
// The SDK generates this client automatically
let client = MyDexClient::new(network_config)
    .await?
    .with_wallet(wallet);

// Type-safe method calls
let pool = client.get_pool("pool_1").await?;
let simulation = client.simulate_swap("pool_1", offer_asset).await?;
let tx = client.swap("pool_1", offer_asset, Some(slippage)).await?;
```

### 4. Integration Testing

```rust
#[tokio::test]
async fn test_swap_integration() {
    let client = create_test_client().await;
    
    // Real on-chain test
    let result = client.swap(
        "test_pool",
        test_asset(),
        Some(Decimal::percent(5))
    ).await;
    
    assert!(result.is_ok());
}
```

## Architecture

### Core Components

- **`cosmwasm-sdk-gen`**: Main procedural macro crate
- **`cosmwasm-sdk-gen-core`**: Code generation engine and templates  
- **Examples**: Demonstration of usage patterns

### Generated Code Structure

```
generated_sdk/
├── client.rs          # Main client with all contract methods
├── config.rs          # Network and contract configuration
├── error.rs           # Comprehensive error types
├── types.rs           # Generated message and response types
└── testing/
    ├── utils.rs       # Test utilities and helpers
    ├── fixtures.rs    # Test data and fixtures
    └── integration.rs # Integration test templates
```

## Comparison to Manual SDK Development

| Aspect | Manual Development | cosmwasm-sdk-gen |
|--------|-------------------|-------------------|
| **Setup Time** | Days/Weeks | Minutes |
| **Type Safety** | Manual implementation | Automatic generation |
| **Testing Infrastructure** | Custom build | Generated with best practices |
| **Maintenance** | High ongoing effort | Automatic updates |
| **Error Handling** | Custom implementation | Comprehensive built-in |
| **Documentation** | Manual writing | Auto-generated |

## Inspiration

This project was inspired by the [mantra-dex-sdk](../mantra-dex-sdk) which demonstrates excellent patterns for CosmWasm SDK development and on-chain integration testing. The goal is to make these patterns accessible to any CosmWasm project without manual implementation.

## Examples

See the [examples](./examples/) directory for complete working examples:

- **[simple-dex](./examples/simple-dex/)**: Basic DEX SDK generation
- More examples coming soon...

## Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.