name: "CosmWasm SDK Generator - Core Macro Implementation"
description: |

## Purpose
Implement the missing core code generation logic for the CosmWasm SDK Generator procedural macros to transform the current framework (70-80% complete) into a fully functional SDK generation system.

## Core Principles
1. **Context is King**: Include ALL necessary documentation, examples, and caveats
2. **Validation Loops**: Provide executable tests/lints the AI can run and fix
3. **Information Dense**: Use keywords and patterns from the codebase
4. **Progressive Success**: Start simple, validate, then enhance
5. **Global rules**: Be sure to follow all rules in CLAUDE.md

---

## Goal
Implement the missing code generation logic in the CosmWasm SDK Generator procedural macros so that the `examples/simple-dex` project compiles successfully and generates working type-safe client interfaces for CosmWasm smart contracts.

## Why
- **Business Value**: Enable rapid SDK development for CosmWasm projects, reducing time-to-market from weeks to minutes
- **Developer Experience**: Provide type-safe client interfaces that prevent runtime errors and improve code quality
- **Ecosystem Growth**: Lower the barrier to entry for CosmWasm dApp development
- **Integration Benefits**: Works with existing MANTRA ecosystem contracts (DEX, farms, claimdrop, etc.)

## What
Complete the implementation of two critical procedural macros:

1. `#[derive(CosmWasmSdk)]` - Generates main SDK structure with client, configuration, and error types
2. `#[contract_messages(contract = "name")]` - Generates contract message enums and client method implementations

### Success Criteria
- [ ] `cargo build` succeeds in `examples/simple-dex` 
- [ ] Generated client provides type-safe methods for all contract operations
- [ ] Integration with cosmrs for blockchain communication works
- [ ] Error handling provides clear, actionable error messages
- [ ] Testing framework enables real blockchain integration tests
- [ ] Documentation is auto-generated and comprehensive

## All Needed Context

### Documentation & References
```yaml
# MUST READ - Include these in your context window
- url: https://docs.rs/syn
  why: Core parsing library for procedural macros - DeriveInput, parsing attributes, TokenStream manipulation
  
- url: https://docs.rs/quote  
  why: Code generation library - quote! macro for generating Rust code from templates

- url: https://docs.rs/cosmwasm-std
  why: Core CosmWasm types - ExecuteMsg, QueryMsg, Response patterns, Coin, Decimal types
  
- url: https://docs.rs/cosmrs
  why: Cosmos blockchain client library - RPC client, transaction construction, wallet integration

- file: cosmwasm-sdk-gen/src/sdk_derive.rs
  why: Current derive macro implementation - shows structure but needs actual code generation logic
  critical: The expand_sdk_derive function is a stub that needs complete implementation

- file: cosmwasm-sdk-gen/src/contract_messages.rs  
  why: Current attribute macro implementation - partially implemented, needs message enum generation
  critical: Missing actual message enum generation and client method implementation

- file: cosmwasm-sdk-gen-core/src/templates.rs
  why: Existing templates for code generation - shows patterns for client generation, error types, testing utilities

- file: examples/simple-dex/src/lib.rs
  why: Target example that should compile - shows expected usage patterns and generated API

- file: cosmwasm-sdk-gen/src/attributes.rs
  why: Attribute parsing logic that works - shows how to parse #[sdk(...)] and #[contract(...)] attributes

- url: https://github.com/CosmWasm/ts-codegen
  why: TypeScript client generator for CosmWasm - similar concept, different language
  critical: Reference implementation for contract client generation patterns
```

### Current Codebase Structure
```bash
cosmwasm-sdk-gen/
├── Cargo.toml                    # Workspace configuration
├── DEVELOPMENT_PLAN.md           # Detailed implementation plan
├── cosmwasm-sdk-gen/             # Main proc macro crate
│   ├── src/
│   │   ├── lib.rs               # Proc macro entry points
│   │   ├── sdk_derive.rs        # #[derive(CosmWasmSdk)] implementation (NEEDS WORK)
│   │   ├── contract_messages.rs # #[contract_messages] implementation (NEEDS WORK)
│   │   ├── attributes.rs        # Attribute parsing (WORKS)
│   │   └── validation.rs        # Input validation (WORKS)
├── cosmwasm-sdk-gen-core/        # Core logic and utilities
│   ├── src/
│   │   ├── client.rs            # Client traits and types (PARTIAL)
│   │   ├── config.rs            # Configuration management (WORKS)
│   │   ├── error.rs             # Error handling (WORKS)
│   │   ├── templates.rs         # Code generation templates (WORKS)
│   │   ├── testing.rs           # Test utilities (PARTIAL)
│   │   └── codegen.rs           # Code generation utilities (WORKS)
└── examples/simple-dex/          # Target example (FAILS TO COMPILE)
    ├── src/lib.rs               # Shows expected usage pattern
    └── config/                  # Configuration examples
```

### Desired Codebase Impact (files to be modified)
```bash
cosmwasm-sdk-gen/src/sdk_derive.rs        # COMPLETE: expand_sdk_derive function
cosmwasm-sdk-gen/src/contract_messages.rs # COMPLETE: expand_contract_messages function  
cosmwasm-sdk-gen-core/src/client.rs       # ADD: blockchain integration traits
cosmwasm-sdk-gen-core/src/codegen.rs      # ADD: method generation utilities
examples/simple-dex/                      # RESULT: Should compile successfully
```

### Known Gotchas & Library Quirks
```rust
// CRITICAL: syn v2.0 parsing patterns
// Example: Use parse_macro_input! not manual parsing
let input = parse_macro_input!(input as DeriveInput);

// CRITICAL: quote! macro escaping for field names
// Example: Use #field_name not #{field_name}
quote! { pub #field_name: String }

// CRITICAL: cosmrs client requires async context
// Example: All blockchain operations must be async
async fn create_client(rpc_url: &str) -> Result<HttpClient, Error>

// CRITICAL: CosmWasm message serialization uses snake_case
// Example: All message enums need serde rename attribute
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg { ... }

// CRITICAL: TokenStream vs TokenStream2 distinction
// Example: proc_macro::TokenStream for macro returns, proc_macro2::TokenStream for quote!
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;

// CRITICAL: Error propagation in proc macros
// Example: Use syn::Result and .to_compile_error() for proper error display
match expand_sdk_derive(input) {
    Ok(tokens) => tokens.into(),
    Err(err) => err.to_compile_error().into(),
}

// GOTCHA: cosmwasm-std types are re-exported, use full paths in generated code
// Example: Use cosmwasm_std::Coin not Coin to avoid import issues
quote! { pub fn swap(&self, offer_asset: cosmwasm_std::Coin) -> ... }

// GOTCHA: Generated async methods need proper return types
// Example: All execute methods should return Result<TxResponse, SdkError>
pub async fn swap(&self, pool_id: String) -> Result<cosmrs::proto::cosmos::base::abci::v1beta1::TxResponse, crate::Error>
```

## Implementation Blueprint

### Data Models and Core Types
The code generation must create these core structures:
```rust
// Generated by #[derive(CosmWasmSdk)]
pub struct SimpleDexClient {
    config: NetworkConfig,
    wallet: Option<Wallet>, 
    rpc_client: Arc<Mutex<cosmrs::rpc::HttpClient>>,
}

// Generated configuration types
pub struct NetworkConfig {
    pub network_name: String,
    pub chain_id: String, 
    pub rpc_url: String,
    pub contracts: ContractAddresses,
}

// Generated error types
pub enum SimpleDexError {
    Rpc(String),
    Contract(String),
    Wallet(String),
    // ... more variants
}

// Generated by #[contract_messages]
pub mod pool_manager {
    pub enum ExecuteMsg {
        Swap { pool_id: String, offer_asset: Coin, ask_asset_denom: String, max_slippage: Option<Decimal> },
        // ... more variants
    }
    
    pub enum QueryMsg {
        GetPool { pool_id: String },
        // ... more variants  
    }
}
```

### Implementation Tasks (in order of completion)

```yaml
Task 1: Complete expand_sdk_derive Function
MODIFY cosmwasm-sdk-gen/src/sdk_derive.rs:
  - FIND: "pub fn expand_sdk_derive(input: DeriveInput) -> Result<TokenStream>"
  - REPLACE: stub implementation with actual code generation logic
  - IMPLEMENT: Client struct generation using existing template patterns
  - IMPLEMENT: Configuration type generation  
  - IMPLEMENT: Error type generation
  - PRESERVE: existing attribute parsing logic
  - PATTERN: Use templates from cosmwasm-sdk-gen-core/src/templates.rs

Task 2: Complete expand_contract_messages Function  
MODIFY cosmwasm-sdk-gen/src/contract_messages.rs:
  - FIND: "pub fn expand_contract_messages(args: TokenStream, input: TokenStream)"
  - ENHANCE: message enum generation (currently stub)
  - IMPLEMENT: client method generation for execute operations
  - IMPLEMENT: client method generation for query operations
  - IMPLEMENT: proper parameter extraction and method signature generation
  - PATTERN: Follow existing method parsing logic, extend with actual code generation

Task 3: Add Blockchain Integration Support
MODIFY cosmwasm-sdk-gen-core/src/client.rs:
  - ADD: Wallet trait definition for transaction signing
  - ADD: blockchain communication utilities using cosmrs
  - ADD: transaction construction and broadcasting logic
  - PATTERN: Mirror patterns from MANTRA DEX SDK client.rs

Task 4: Enhance Code Generation Utilities
MODIFY cosmwasm-sdk-gen-core/src/codegen.rs:
  - ADD: method signature extraction utilities
  - ADD: parameter type processing for complex CosmWasm types
  - ADD: response type handling and deserialization
  - PATTERN: Use syn parsing utilities, quote generation

Task 5: Complete Client Implementation Methods
ENHANCE generated client implementation:
  - IMPLEMENT: execute_contract method for transaction execution
  - IMPLEMENT: query_contract method for blockchain queries  
  - IMPLEMENT: wallet integration and transaction signing
  - ADD: proper error handling and response parsing
  - PATTERN: Follow cosmrs client patterns
```

### Per Task Implementation Details

```rust
// Task 1: expand_sdk_derive pseudocode
pub fn expand_sdk_derive(input: DeriveInput) -> Result<TokenStream> {
    // PATTERN: Parse attributes using existing parse_sdk_attributes
    let sdk_attrs = parse_sdk_attributes(&input.attrs)?;
    
    // PATTERN: Extract contract fields using existing logic
    let contracts = extract_contract_fields(&input)?;
    
    // KEY IMPLEMENTATION: Use existing templates to generate code
    let client_code = generate_client_struct(&sdk_attrs.client_name, &contracts)?;
    let config_code = generate_config_types(&sdk_attrs.name, &contracts)?;  
    let error_code = generate_error_types(&sdk_attrs.name)?;
    
    // CRITICAL: Combine all generated code with original struct
    Ok(quote! {
        #input  // Original struct unchanged
        #client_code
        #config_code
        #error_code
    })
}

// Task 2: expand_contract_messages pseudocode  
pub fn expand_contract_messages(args: TokenStream, input: TokenStream) -> Result<TokenStream2> {
    // PATTERN: Use existing ContractMessageArgs parsing
    let contract_args = syn::parse(args)?;
    let impl_block: ItemImpl = syn::parse(input)?;
    
    // KEY IMPLEMENTATION: Generate message enums from method signatures
    let execute_variants = generate_execute_variants(&impl_block)?;
    let query_variants = generate_query_variants(&impl_block)?;
    
    // KEY IMPLEMENTATION: Generate client methods that call the generated messages
    let client_methods = generate_client_methods(&contract_args, &impl_block)?;
    
    Ok(quote! {
        #impl_block  // Keep original
        
        pub mod #contract_name {
            #[derive(serde::Serialize, serde::Deserialize)]
            #[serde(rename_all = "snake_case")]
            pub enum ExecuteMsg { #(#execute_variants),* }
            
            #[derive(serde::Serialize, serde::Deserialize)]  
            #[serde(rename_all = "snake_case")]
            pub enum QueryMsg { #(#query_variants),* }
        }
        
        #client_methods
    })
}

// Task 3: Blockchain integration pseudocode
impl GeneratedClient {
    async fn execute_contract<T>(&self, contract_addr: &str, msg: &T, funds: Vec<Coin>) -> Result<TxResponse> 
    where T: serde::Serialize 
    {
        // PATTERN: Use cosmrs for transaction construction
        let wallet = self.wallet.as_ref().ok_or(Error::Wallet("No wallet configured"))?;
        let msg_bytes = serde_json::to_vec(msg)?;
        
        // CRITICAL: Proper cosmrs transaction building
        let execute_msg = cosmrs::proto::cosmwasm::wasm::v1::MsgExecuteContract {
            sender: wallet.address()?,
            contract: contract_addr.to_string(),
            msg: msg_bytes,
            funds: funds.into_iter().map(|coin| coin.into()).collect(),
        };
        
        // CRITICAL: Async transaction broadcasting
        self.rpc_client.lock().await.broadcast_tx_commit(execute_msg).await
    }
}
```

### Integration Points
```yaml
DEPENDENCIES:
  - Add to Cargo.toml: cosmrs = "0.16" for blockchain communication
  - Ensure: tokio async runtime integration
  - Require: serde_json for message serialization

GENERATED_CODE_STRUCTURE:
  - Client methods: async fn method_name(&self, params) -> Result<ReturnType, Error>
  - Execute methods: return TxResponse for transaction results
  - Query methods: return specific response types (PoolInfo, etc.)

ERROR_HANDLING:
  - Chain errors: cosmrs::Error -> SdkError::Rpc
  - Serialization errors: serde_json::Error -> SdkError::Serialization  
  - Contract errors: CosmWasm error responses -> SdkError::Contract

CONFIGURATION:
  - Network config: loaded from TOML files or environment variables
  - Contract addresses: validated at runtime, clear errors if missing
  - RPC endpoints: connection pooling and retry logic
```

## Validation Loop

### Level 1: Syntax & Build
```bash
# Run these FIRST - fix any errors before proceeding
cd examples/simple-dex
cargo check                                    # Basic syntax checking
cargo clippy -- -D warnings                   # Linting with zero warnings
cargo build                                    # Full compilation

# Expected: No errors. If errors, READ the error messages and fix in macro implementation.
# Common errors: missing types, incorrect TokenStream generation, attribute parsing issues
```

### Level 2: Macro Expansion Testing
```bash
# Test macro expansion without full compilation
cd cosmwasm-sdk-gen
cargo expand --bin simple-dex                 # Shows generated code
cargo test --test macro_expansion             # Unit tests for macro logic

# Expected: Generated code looks correct, follows Rust conventions
# If failing: Check quote! macro usage, ensure proper TokenStream structure
```

### Level 3: Integration Compilation 
```bash
# Full workspace build
cargo build --workspace                       # All crates compile
cargo test --workspace --no-run               # Test compilation only

# Expected: All crates build successfully
# If failing: Check cross-crate dependencies, ensure proper re-exports
```

### Level 4: Generated API Testing
```rust
// CREATE test_generated_api.rs with these test cases:
#[tokio::test] 
async fn test_client_creation() {
    let config = NetworkConfig::load_from_env().expect("Config loading failed");
    let client = SimpleDexClient::new(config).await.expect("Client creation failed");
    assert!(!client.has_wallet()); // No wallet initially
}

#[tokio::test]
async fn test_method_generation() {
    // Test that generated methods have correct signatures
    let client = create_test_client().await;
    
    // This should compile (type safety test)  
    let _: Result<PoolInfo, SimpleDexError> = client.get_pool("test".to_string()).await;
    let _: Result<TxResponse, SimpleDexError> = client.swap(
        "pool1".to_string(), 
        Coin::new(1000u128, "uom"), 
        "uusdc".to_string(),
        Some(Decimal::percent(5))
    ).await;
}
```

```bash  
# Run and iterate until passing:
cd examples/simple-dex
cargo test test_generated_api --no-run        # Compilation test only

# If failing: Check generated method signatures, return types, parameter types
# Never mock just to pass - fix the underlying code generation
```

## Final Validation Checklist
- [ ] All tests pass: `cargo test --workspace`
- [ ] No linting errors: `cargo clippy --workspace -- -D warnings`  
- [ ] No type errors: `cargo check --workspace`
- [ ] Simple-dex example compiles: `cargo build -p simple-dex`
- [ ] Generated code follows Rust conventions (cargo expand output)
- [ ] Error messages are clear and actionable
- [ ] Documentation comments generated properly
- [ ] Integration with existing MANTRA ecosystem patterns

---

## Anti-Patterns to Avoid
- ❌ Don't create new patterns when existing templates work
- ❌ Don't skip validation because "it should work"  
- ❌ Don't ignore failing tests - fix the macro logic
- ❌ Don't use sync functions in async client context
- ❌ Don't hardcode contract addresses - use configuration
- ❌ Don't catch all exceptions - propagate specific error types
- ❌ Don't generate code without proper error handling
- ❌ Don't ignore TokenStream vs TokenStream2 distinctions
- ❌ Don't skip serde annotations on generated message enums

## Confidence Score: 9/10

**High Confidence Because:**
- Clear, specific implementation requirements with existing framework
- Comprehensive context including working examples and templates  
- Progressive validation strategy from syntax to integration
- Well-defined success criteria (simple-dex compilation)
- Extensive external research on procedural macro patterns
- Existing attribute parsing and template systems work

**Slight Uncertainty Due To:**
- Complex integration between syn/quote and cosmrs libraries
- Potential edge cases in CosmWasm message type generation
- Need to handle arbitrary user-defined types in generated code

**Mitigation Strategy:**
- Start with basic types, add complexity incrementally
- Use existing template patterns extensively  
- Validate at each step before proceeding to next level