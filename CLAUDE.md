# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Development Commands

### Build and Run
```bash
# Build debug version
cargo build

# Build release version
cargo build --release

# Run the application
cargo run
```

### Testing
```bash
# Run all tests
cargo test

# Run specific test
cargo test test_calculate_supply_apy_normal_case

# Run tests with output
cargo test -- --nocapture
```

### Code Quality
```bash
# Format code
cargo fmt

# Check formatting without modifying files
cargo fmt --check

# Run clippy linting
cargo clippy

# Run clippy with warnings as errors (CI standard)
cargo clippy -- -D warnings

# Check code without building
cargo check
```

## Architecture Overview

Yieldler is a Rust CLI tool for monitoring DeFi vault yields across multiple blockchain networks. The architecture is built around three main components:

### 1. Configuration Management (`main.rs`)
- **Config Structure**: Uses serde to deserialize TOML configuration into `Config` and `NetworkConfig` structs
- **Network Definition**: Each network has `chain_id`, `rpc_url`, and `vaults` array
- **Chain ID Verification**: Before processing vaults, the application verifies that the RPC endpoint's chain ID matches the configured one

### 2. Contract Interaction (`main.rs` + `contracts/abi/`)
- **Alloy Framework**: Uses Alloy for Ethereum contract interactions via the `sol!` macro
- **IEVault Contract**: Generates Rust bindings from `contracts/abi/IEVault.json` ABI
- **Multicall Pattern**: Batches multiple contract calls (`totalAssets`, `totalBorrows`, `interestRate`, `interestFee`) into single RPC requests for efficiency
- **Error Handling**: Failed vault calls are logged and skipped, allowing processing to continue

### 3. Financial Calculations (`utils.rs`)
- **APY Calculation**: Implements the core financial formula: `supplyAPY = borrowAPY × totalBorrows × (CONFIG_SCALE - interestFee) ÷ totalAssets ÷ CONFIG_SCALE` where CONFIG_SCALE = 10000
- **Compound Interest**: Calculates borrowAPY using compound interest formula: `(1 + rate_per_second)^seconds_per_year - 1`
- **U256 Arithmetic**: All calculations use U256 for precision with DeFi token amounts
- **Edge Cases**: Handles zero assets, zero borrows, and maximum interest fees

### 4. Data Flow
1. Load `config.toml` and parse into configuration structs
2. For each network: verify chain ID matches RPC endpoint
3. For each vault in network: create multicall batch with four contract methods
4. Execute multicall and extract results
5. Calculate supply APY using utils functions
6. Display formatted results

## Key Files and Dependencies

- `src/main.rs`: Configuration parsing, network iteration, contract calls, and output formatting
- `src/utils.rs`: APY calculation logic with comprehensive test coverage
- `config.toml`: Runtime configuration for networks and vault addresses
- `contracts/abi/IEVault.json`: EulerV2 vault contract ABI for code generation
- `Cargo.toml`: Dependencies include Alloy for Ethereum, serde/toml for config, anyhow for errors

## Configuration Requirements

The application requires a `config.toml` file in the project root. Copy from the example:
```bash
mv config.toml.example config.toml
```

Configuration structure:
```toml
[Network.network_name]
chain_id = 56
rpc_url = "https://rpc.endpoint.com"
vaults = ["0xVaultAddress1", "0xVaultAddress2"]
```

## Testing Strategy

- **Unit Tests**: APY calculation edge cases (zero values, high fees, normal operations)
- **Integration Tests**: Configuration parsing, invalid formats, missing fields
- **Property Tests**: Address parsing validation
- **Test Dependencies**: Uses tempfile for creating test configuration files

The test suite covers both the mathematical correctness of APY calculations and the robustness of configuration handling.