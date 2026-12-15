const DEFAULT_LOOKBACK: u64 = 100;
const DEFAULT_CONFIRMATIONS: u64 = 12;

mod block_range {
    #[derive(Debug, PartialEq, Eq)]
    pub struct BlockRange {
        start: u64,
        end: u64,
    }

    impl BlockRange {
        pub fn new(start: u64, end: u64) -> Option<Self> {
            if start > end {
                return None;
            }

            Some(Self { start, end })
        }

        pub fn start(&self) -> u64 {
            self.start
        }

        pub fn end(&self) -> u64 {
            self.end
        }

        pub fn block_count(&self) -> u128 {
            u128::from(self.end) - u128::from(self.start) + 1
        }
    }
}

use block_range::BlockRange;

#[derive(Debug, PartialEq, Eq)]
enum Network {
    Ethereum,
    Sepolia,
}

impl Network {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "ethereum" => Some(Self::Ethereum),
            "sepolia" => Some(Self::Sepolia),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Ethereum => "ethereum",
            Self::Sepolia => "sepolia",
        }
    }
}

struct ScanConfig {
    network: Network,
    lookback: u64,
    confirmations: u64,
}

impl ScanConfig {
    fn with_defaults(network: Network) -> Self {
        Self {
            network,
            lookback: DEFAULT_LOOKBACK,
            confirmations: DEFAULT_CONFIRMATIONS,
        }
    }
}

fn scan_start_block(end_block: u64, lookback: u64) -> u64 {
    end_block.saturating_sub(lookback)
}

fn scan_range(latest_block: u64, lookback: u64, confirmations: u64) -> Option<BlockRange> {
    let end_block = latest_block.checked_sub(confirmations)?;

    let start_block = scan_start_block(end_block, lookback);

    BlockRange::new(start_block, end_block)
}

fn main() {
    let network = match Network::parse("ethereum") {
        Some(network) => network,
        None => {
            eprintln!("Unsupported network");
            return;
        }
    };

    let config = ScanConfig::with_defaults(network);

    let latest_block: u64 = 21_000_000;

    println!("BlockForge starting");
    println!("network: {}", config.network.as_str());
    println!("sample latest block: {latest_block}");
    println!("lookback: {}", config.lookback);
    println!("confirmation depth: {}", config.confirmations);

    match scan_range(latest_block, config.lookback, config.confirmations) {
        Some(range) => {
            println!("scan start block: {}", range.start());
            println!("scan end block: {}", range.end());
            println!("blocks to scan: {}", range.block_count());
        }
        None => {
            println!("No eligible blocks to scan");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BlockRange, Network, ScanConfig, scan_range, scan_start_block};

    #[test]
    fn calculates_scan_start_block() {
        let result = scan_start_block(21_000_000, 100);

        assert_eq!(result, 20_999_900);
    }

    #[test]
    fn does_not_underflow_below_zero() {
        let result = scan_start_block(5, 100);

        assert_eq!(result, 0);
    }

    #[test]
    fn handles_zero_lookback() {
        let result = scan_start_block(100, 0);

        assert_eq!(result, 100);
    }

    #[test]
    fn calculates_confirmation_aware_range() {
        let result = scan_range(100, 20, 12);

        let expected = BlockRange::new(68, 88).expect("Expected range must be valid");

        assert_eq!(result, Some(expected));
    }

    #[test]
    fn rejects_insufficient_confirmations() {
        let result = scan_range(5, 100, 12);

        assert_eq!(result, None);
    }

    #[test]
    fn clamps_scan_start_to_genesis() {
        let result = scan_range(15, 100, 12);

        let expected = BlockRange::new(0, 3).expect("Expected range must be valid");

        assert_eq!(result, Some(expected));
    }

    #[test]
    fn handles_zero_confirmations() {
        let result = scan_range(100, 20, 0);

        let expected = BlockRange::new(80, 100).expect("Expected range must be valid");

        assert_eq!(result, Some(expected));
    }

    #[test]
    fn handles_zero_range_lookback() {
        let result = scan_range(100, 0, 12);

        let expected = BlockRange::new(88, 88).expect("Expected range must be valid");

        assert_eq!(result, Some(expected));
    }

    #[test]
    fn handles_genesis_at_confirmation_boundary() {
        let result = scan_range(12, 100, 12);

        let expected = BlockRange::new(0, 0).expect("Expected range must be valid");

        assert_eq!(result, Some(expected));
    }

    #[test]
    fn creates_valid_block_range() {
        let range = BlockRange::new(100, 200).expect("Range should be valid");

        assert_eq!(range.start(), 100);
        assert_eq!(range.end(), 200);
    }

    #[test]
    fn rejects_reversed_block_range() {
        let range = BlockRange::new(200, 100);

        assert_eq!(range, None);
    }

    #[test]
    fn allows_single_block_range() {
        let range = BlockRange::new(100, 100).expect("Single-block range should be valid");

        assert_eq!(range.start(), 100);
        assert_eq!(range.end(), 100);
    }

    #[test]
    fn parses_ethereum_network() {
        assert_eq!(Network::parse("ethereum"), Some(Network::Ethereum));
    }

    #[test]
    fn parses_sepolia_network() {
        assert_eq!(Network::parse("sepolia"), Some(Network::Sepolia));
    }

    #[test]
    fn rejects_unsupported_network() {
        assert_eq!(Network::parse("unknown"), None);
        assert_eq!(Network::parse(""), None);
        assert_eq!(Network::parse("Ethereum"), None);
    }

    // New tests from Lesson 6

    #[test]
    fn counts_blocks_in_inclusive_range() {
        let range = BlockRange::new(100, 104).expect("Range should be valid");

        assert_eq!(range.block_count(), 5);
    }

    #[test]
    fn counts_single_block_range() {
        let range = BlockRange::new(100, 100).expect("Range should be valid");

        assert_eq!(range.block_count(), 1);
    }

    #[test]
    fn counts_maximum_range_without_overflow() {
        let range = BlockRange::new(0, u64::MAX).expect("Range should be valid");

        assert_eq!(range.block_count(), 18_446_744_073_709_551_616_u128);
    }

    #[test]
    fn returns_network_names() {
        assert_eq!(Network::Ethereum.as_str(), "ethereum");
        assert_eq!(Network::Sepolia.as_str(), "sepolia");
    }

    #[test]
    fn creates_default_scan_config() {
        let config = ScanConfig::with_defaults(Network::Ethereum);

        assert_eq!(config.network, Network::Ethereum);
        assert_eq!(config.lookback, 100);
        assert_eq!(config.confirmations, 12);
    }
}
