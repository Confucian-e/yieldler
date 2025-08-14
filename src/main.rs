use alloy::{
    primitives::Address,
    providers::{Provider, ProviderBuilder},
    sol,
};
use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;

mod utils;

#[derive(Deserialize)]
struct NetworkConfig {
    chain_id: u64,
    rpc_url: String,
    vaults: Vec<String>,
}

#[derive(Deserialize)]
struct Config {
    #[serde(rename = "Network")]
    networks: HashMap<String, NetworkConfig>,
}

sol! {
    #[sol(rpc)]
    IEVault,
    "contracts/abi/IEVault.json"
}

#[tokio::main]
async fn main() -> Result<()> {
    let config_content = std::fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&config_content)?;

    for (network_name, network_config) in &config.networks {
        println!("=== {} Network ===", network_name.to_uppercase());

        let provider = ProviderBuilder::new().connect_http(network_config.rpc_url.parse()?);

        // Verify chain ID matches configuration
        let actual_chain_id = provider.get_chain_id().await?;
        if actual_chain_id != network_config.chain_id {
            return Err(anyhow::anyhow!(
                "Chain ID mismatch for {} network: expected {}, got {}",
                network_name,
                network_config.chain_id,
                actual_chain_id
            ));
        }
        println!("✓ Chain ID verified: {}", actual_chain_id);

        for vault_address_str in &network_config.vaults {
            let vault_address: Address = vault_address_str.parse()?;
            let vault_contract = IEVault::new(vault_address, &provider);

            // Use multicall to batch all contract calls into a single RPC request
            let multicall = provider
                .multicall()
                .add(vault_contract.totalAssets())
                .add(vault_contract.totalBorrows())
                .add(vault_contract.interestRate())
                .add(vault_contract.interestFee());

            let result = multicall.aggregate().await;
            if let Err(e) = result {
                eprintln!("Error calling vault {}: {}", vault_address, e);
                continue;
            }
            let (total_assets, total_borrows, interest_rate, interest_fee) = result.unwrap();

            let supply_apy = utils::calculate_supply_apy(
                total_assets,
                total_borrows,
                interest_rate,
                interest_fee,
            )?;

            // Print vault info
            let supply_apy_percent = supply_apy.to::<u128>() as f64 / 1e16;
            println!("Vault: {}", vault_address);
            println!("Supply APY: {:.2}%", supply_apy_percent);
            println!();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn create_test_config() -> tempfile::NamedTempFile {
        let mut temp_file = tempfile::NamedTempFile::new().unwrap();
        writeln!(
            temp_file,
            r#"
                [Network.testnet]
                chain_id = 1337
                rpc_url = "http://localhost:8545"
                vaults = ["0x1234567890123456789012345678901234567890"]

                [Network.mainnet]
                chain_id = 1
                rpc_url = "https://eth.llamarpc.com"
                vaults = ["0xabcdefabcdefabcdefabcdefabcdefabcdefabcd", "0x1111111111111111111111111111111111111111"]
            "#
        ).unwrap();
        temp_file.flush().unwrap();
        temp_file
    }

    #[test]
    fn test_config_deserialization() {
        let temp_file = create_test_config();
        let config_content = std::fs::read_to_string(temp_file.path()).unwrap();
        let config: Config = toml::from_str(&config_content).unwrap();

        assert_eq!(config.networks.len(), 2);

        let testnet = config.networks.get("testnet").unwrap();
        assert_eq!(testnet.chain_id, 1337);
        assert_eq!(testnet.rpc_url, "http://localhost:8545");
        assert_eq!(testnet.vaults.len(), 1);
        assert_eq!(
            testnet.vaults[0],
            "0x1234567890123456789012345678901234567890"
        );

        let mainnet = config.networks.get("mainnet").unwrap();
        assert_eq!(mainnet.chain_id, 1);
        assert_eq!(mainnet.rpc_url, "https://eth.llamarpc.com");
        assert_eq!(mainnet.vaults.len(), 2);
    }

    #[test]
    fn test_invalid_config_format() {
        let invalid_config = r#"
                [Network.broken]
                chain_id = "not_a_number"
                rpc_url = "http://localhost:8545"
                vaults = ["0x123"]
            "#;

        let result: Result<Config, _> = toml::from_str(invalid_config);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_required_fields() {
        let incomplete_config = r#"
                [Network.incomplete]
                chain_id = 1337
                # missing rpc_url and vaults
            "#;

        let result: Result<Config, _> = toml::from_str(incomplete_config);
        assert!(result.is_err());
    }

    #[test]
    fn test_address_parsing() {
        let valid_address = "0x69A93DbAB609266af96f05658b2e22d020de2E19";
        let result: Result<Address, _> = valid_address.parse();
        assert!(result.is_ok());

        let invalid_address = "not_an_address";
        let result: Result<Address, _> = invalid_address.parse();
        assert!(result.is_err());
    }
}
