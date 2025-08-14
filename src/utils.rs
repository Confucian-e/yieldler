use alloy::primitives::U256;
use anyhow::Result;

const CONFIG_SCALE: u64 = 10_000;

/// Calculate supply APY from contract call results
pub fn calculate_supply_apy(
    total_assets: U256,
    total_borrows: U256,
    interest_rate: U256,
    interest_fee: u16,
) -> Result<U256> {
    if total_assets.is_zero() {
        return Ok(U256::ZERO);
    }

    // borrowAPY calculation
    // APY = (1 + rate_per_second)^seconds_per_year - 1

    let seconds_per_year = 365 * 24 * 60 * 60; // 31,536,000 seconds per year
    let rate_scale = 10u128.pow(27);

    // Convert to floating point for accurate calculation
    let rate_per_second_decimal = interest_rate.to::<u128>() as f64 / rate_scale as f64;

    // Calculate APY = (1 + rate_per_second)^seconds_per_year - 1
    let apy_decimal = (1.0 + rate_per_second_decimal).powf(seconds_per_year as f64) - 1.0;

    // Convert back to U256 scaled by 10^18 (1e18 = 100% in 18 decimal precision)
    let borrow_apy = U256::from((apy_decimal * 1e18) as u128);

    // supplyAPY = borrowAPY * borrows * (CONFIG_SCALE - interestFee) / totalAssets / CONFIG_SCALE
    let config_scale_u256 = U256::from(CONFIG_SCALE);
    let interest_fee_u256 = U256::from(interest_fee);

    let supply_apy = borrow_apy * total_borrows * (config_scale_u256 - interest_fee_u256)
        / total_assets
        / config_scale_u256;

    Ok(supply_apy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_supply_apy_zero_assets() {
        let result =
            calculate_supply_apy(U256::ZERO, U256::from(1000), U256::from(1000000000), 100);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), U256::ZERO);
    }

    #[test]
    fn test_calculate_supply_apy_zero_borrows() {
        let total_assets = U256::from(1000000000000000000u128); // 1 ETH in wei
        let total_borrows = U256::ZERO;
        let interest_rate = U256::from(1000000000); // Some interest rate
        let interest_fee = 100; // 1%

        let result = calculate_supply_apy(total_assets, total_borrows, interest_rate, interest_fee);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), U256::ZERO);
    }

    #[test]
    fn test_calculate_supply_apy_normal_case() {
        let total_assets = U256::from(1000000000000000000u128); // 1 ETH in wei
        let total_borrows = U256::from(500000000000000000u128); // 0.5 ETH in wei
        let interest_rate = U256::from(1585489599188229325u128); // ~5% APY rate per second
        let interest_fee = 1000; // 10%

        let result = calculate_supply_apy(total_assets, total_borrows, interest_rate, interest_fee);
        assert!(result.is_ok());

        let supply_apy = result.unwrap();
        // Should be positive and reasonable (less than total borrow APY)
        assert!(supply_apy > U256::ZERO);
        assert!(supply_apy < U256::from(10000000000000000000u128)); // Less than 1000% APY
    }

    #[test]
    fn test_calculate_supply_apy_high_interest_fee() {
        let total_assets = U256::from(1000000000000000000u128); // 1 ETH
        let total_borrows = U256::from(500000000000000000u128); // 0.5 ETH
        let interest_rate = U256::from(1585489599188229325u128); // ~5% APY
        let interest_fee = 9000; // 90% fee

        let result = calculate_supply_apy(total_assets, total_borrows, interest_rate, interest_fee);
        assert!(result.is_ok());

        let supply_apy = result.unwrap();
        // Should still be positive but much lower due to high fees
        assert!(supply_apy > U256::ZERO);
    }

    #[test]
    fn test_calculate_supply_apy_max_interest_fee() {
        let total_assets = U256::from(1000000000000000000u128); // 1 ETH
        let total_borrows = U256::from(500000000000000000u128); // 0.5 ETH
        let interest_rate = U256::from(1585489599188229325u128); // ~5% APY
        let interest_fee = 10000; // 100% fee (edge case)

        let result = calculate_supply_apy(total_assets, total_borrows, interest_rate, interest_fee);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), U256::ZERO);
    }
}
