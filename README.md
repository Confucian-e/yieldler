# Yieldler

A Rust CLI tool for monitoring DeFi vault yields across multiple blockchain networks. Yieldler fetches real-time data from EulerV2 vault contracts and calculates supply APY rates.

## Features

- 🌐 **Multi-chain Support**: Monitor vaults across different blockchain networks
- ⚡ **Efficient RPC Calls**: Uses multicall to batch contract calls into single requests
- 🔒 **Chain ID Verification**: Ensures RPC endpoints match expected network configurations
- 📊 **Accurate APY Calculations**: Computes supply APY based on borrow rates and vault utilization
- ⚙️ **Configurable**: Easy TOML-based configuration for networks and vault addresses
- 🧪 **Well Tested**: Comprehensive unit and integration tests

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) 1.70.0 or later
- Access to RPC endpoints for supported networks

### Build from source

```bash
git clone https://github.com/your-username/yieldler.git
cd yieldler
cargo build --release
```

The compiled binary will be available at `target/release/yieldler`.

## Configuration

Copy the example configuration file and edit it:

```bash
mv config.toml.example config.toml
# Edit config.toml with your preferred networks and vault addresses
```

The configuration file structure:

```toml
[Network.bsc]
chain_id = 56
rpc_url = "https://bsc.therpc.io"
vaults = ["0x69A93DbAB609266af96f05658b2e22d020de2E19"]

[Network.avax]
chain_id = 43114
rpc_url = "https://avalanche-c-chain-rpc.publicnode.com"
vaults = ["0x39dE0f00189306062D79eDEC6DcA5bb6bFd108f9"]
```

### Configuration Fields

- `chain_id`: The expected chain ID for network verification
- `rpc_url`: HTTP RPC endpoint URL for the blockchain network
- `vaults`: Array of vault contract addresses to monitor

## Usage

Run the tool to fetch and display current supply APY rates:

```bash
cargo run
```

### Example Output

```
=== BSC Network ===
✓ Chain ID verified: 56
Vault: 0x69A93DbAB609266af96f05658b2e22d020de2E19
Supply APY: 15.21%

=== AVAX Network ===
✓ Chain ID verified: 43114
Vault: 0x39dE0f00189306062D79eDEC6DcA5bb6bFd108f9
Supply APY: 13.12%
```

## How It Works

1. **Configuration Loading**: Reads network and vault configurations from `config.toml`
2. **Network Verification**: Connects to each RPC endpoint and verifies the chain ID matches configuration
3. **Contract Interaction**: Uses multicall to efficiently batch these contract calls per vault:
   - `totalAssets()` - Total assets in the vault
   - `totalBorrows()` - Total borrowed amount
   - `interestRate()` - Current borrow interest rate per second
   - `interestFee()` - Protocol fee percentage
4. **APY Calculation**: Computes supply APY using the formula:
   ```
   borrowAPY = (1 + interestRate)^secondsPerYear - 1
   supplyAPY = borrowAPY × totalBorrows × (CONFIG_SCALE - interestFee) ÷ totalAssets ÷ CONFIG_SCALE
   ```
   Where `CONFIG_SCALE = 10000` and `interestFee` is a basis points value (e.g., 1000 = 10%)

## Development

### Running Tests

```bash
cargo test
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

### Development Dependencies

The project includes comprehensive tests covering:
- APY calculation logic with various scenarios
- Configuration file parsing and validation
- Network chain ID verification
- Address parsing and validation

## Architecture

```
src/
├── main.rs          # Main application logic and CLI
├── utils.rs         # APY calculation utilities
└── contracts/       # Contract files
    └── abi/
        └── IEVault.json
```

### Key Components

- **Config Management**: TOML-based configuration with serde deserialization
- **Contract Integration**: Alloy framework for Ethereum contract interactions
- **Network Handling**: Multi-chain support with chain ID validation
- **APY Calculations**: Precise financial calculations using U256 arithmetic

## Error Handling

The application includes robust error handling for:
- Network connectivity issues
- Invalid vault addresses
- Chain ID mismatches
- Contract call failures
- Configuration parsing errors

Failed vault calls are logged and skipped, allowing the application to continue processing other vaults.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Commit your changes
4. Push to the branch
5. Open a Pull Request

### Development Guidelines

- Ensure all tests pass before submitting PRs
- Follow Rust formatting conventions (`cargo fmt`)
- Address all clippy warnings (`cargo clippy`)
- Add tests for new functionality

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Alloy](https://github.com/alloy-rs/alloy) for Ethereum interactions
- Uses [Tokio](https://tokio.rs/) for async runtime
- Configuration parsing with [serde](https://serde.rs/) and [toml](https://github.com/toml-rs/toml)