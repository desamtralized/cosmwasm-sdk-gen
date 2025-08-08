# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

CosmWasm SDK Generator is a Rust procedural macro system that automatically generates comprehensive SDKs for CosmWasm smart contracts with on-chain integration testing capabilities. The project transforms simple annotations into type-safe client interfaces, configuration management, and testing infrastructure.

## Architecture

### Core Components

- **`cosmwasm-sdk-gen`**: Main procedural macro crate providing `#[derive(CosmWasmSdk)]` and `#[contract_messages]` macros
- **`cosmwasm-sdk-gen-core`**: Code generation engine containing templates, utilities, and core logic
- **`examples/simple-dex`**: Demonstration of SDK generation patterns

### Generated Code Structure
The macros generate:
- Type-safe client interfaces for contract operations
- Configuration management for networks and contract addresses  
- On-chain integration testing infrastructure
- Comprehensive error handling and response parsing
- Test utilities for real blockchain testing

### Key Dependencies
- **Proc Macros**: `syn`, `quote`, `proc-macro2` for code generation
- **CosmWasm**: `cosmwasm-std` for contract types and interfaces
- **Blockchain**: `cosmrs` for RPC client functionality
- **Async**: `tokio`, `async-trait` for async operations
- **Config**: `toml`, `serde` for configuration management

## Development Commands

### Build and Test
```bash
cargo build                    # Build all workspace crates
cargo test                     # Run all tests
cargo check                    # Quick compile check
cargo fmt                      # Format code
cargo clippy                   # Run linter
```

### Testing Individual Crates
```bash
cargo test -p cosmwasm-sdk-gen      # Test macro crate only
cargo test -p cosmwasm-sdk-gen-core # Test core logic only
cargo check -p simple-dex           # Check example compilation
```

### Example Development
```bash
cd examples/simple-dex         # Navigate to example
cargo check                    # Verify example compiles
cargo test                     # Run example tests (when implemented)
```

### Macro Development Testing
```bash
cargo test --test trybuild     # Test macro expansion (if trybuild tests exist)
```

## Development Status

**Current State**: The project has solid architectural foundations (~70-80% complete) but requires implementation of core code generation logic.

### ✅ Completed Components
- Workspace architecture and project structure
- Configuration management system foundation
- Error handling framework structure
- Procedural macro framework structure
- Template system architecture

### 🚧 Critical Missing Components (see DEVELOPMENT_PLAN.md)
- Actual code generation logic in macros (`expand_sdk_derive`, `expand_contract_messages`)
- Client struct and method generation
- Blockchain integration (cosmrs client setup)
- Complete testing framework implementation

## Key Files and Locations

### Core Macro Implementation
- `cosmwasm-sdk-gen/src/lib.rs`: Main macro entry points
- `cosmwasm-sdk-gen/src/sdk_derive.rs`: `#[derive(CosmWasmSdk)]` implementation (needs completion)
- `cosmwasm-sdk-gen/src/contract_messages.rs`: `#[contract_messages]` implementation (needs completion)

### Code Generation Logic
- `cosmwasm-sdk-gen-core/src/codegen.rs`: Core code generation utilities
- `cosmwasm-sdk-gen-core/src/templates.rs`: Code generation templates
- `cosmwasm-sdk-gen-core/src/client.rs`: Client generation logic

### Configuration
- `cosmwasm-sdk-gen-core/src/config.rs`: Configuration management
- `examples/simple-dex/config/`: Example configuration files

## Usage Pattern

The intended usage follows this pattern:

```rust
// 1. Define contract structure
#[derive(CosmWasmSdk)]
#[sdk(name = "MyDexSdk", client = "MyDexClient")]
pub struct MyDexContracts {
    #[contract(name = "pool_manager", required)]
    pub pool_manager: ContractConfig,
}

// 2. Define contract operations
#[contract_messages(contract = "pool_manager")]
impl PoolManagerOps {
    #[execute]
    pub async fn swap(&self, pool_id: String, offer_asset: Coin) -> TxResponse;
    
    #[query]
    pub async fn get_pool(&self, pool_id: String) -> PoolInfo;
}

// 3. Use generated client
let client = MyDexClient::new(config).await?;
let pool = client.get_pool("pool_1").await?;
let tx = client.swap("pool_1", offer_asset, None).await?;
```

## Testing Strategy

- **Unit Tests**: Test individual code generation components
- **Macro Expansion Tests**: Verify correct code generation using `trybuild`
- **Integration Tests**: Test generated SDKs with real blockchain interactions
- **Example Validation**: Ensure examples compile and demonstrate functionality

## Configuration Files

- `Cargo.toml`: Workspace configuration with shared dependencies
- Individual crate `Cargo.toml` files for specific dependencies
- `examples/simple-dex/config/`: Network and contract configuration examples

## Security Considerations

- Generated code must handle private keys securely
- Configuration should support multiple networks (testnet/mainnet)
- Error handling must not expose sensitive information
- Transaction signing requires proper wallet integration