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
    }
}

use block_range::BlockRange;

#[derive(Debug, PartialEq, Eq)]
enum Network {
    Ethereum,
    Sepolia,
}

struct ScanConfig {
    network: Network,
    lookback: u64,
    confirmations: u64,
}

fn parse_network(name: &str) -> Option<Network> {
    match name {
        "ethereum" => Some(Network::Ethereum),
        "sepolia" => Some(Network::Sepolia),
        _ => None,
    }
}

fn print_network(network: &Network) {
    let name = match network {
        Network::Ethereum => "ethereum",
        Network::Sepolia => "sepolia",
    };

    println!("network: {name}")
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
    let network = match parse_network("ethereum") {
        Some(network) => network,
        None => {
            eprintln!("Unsupported network");
            return;
        }
    };

    let config = ScanConfig {
        network,
        lookback: DEFAULT_LOOKBACK,
        confirmations: DEFAULT_CONFIRMATIONS,
    };

    let latest_block: u64 = 21_000_000;

    println!("BlockForge starting");

    print_network(&config.network);

    println!("sample latest block: {latest_block}");
    println!("lookback: {}", config.lookback);
    println!("confirmation depth: {}", config.confirmations);

    match scan_range(latest_block, config.lookback, config.confirmations) {
        Some(range) => {
            println!("scan start block: {}", range.start());
            println!("scan end block: {}", range.end());
        }
        None => {
            println!("No eligible blocks to scan");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BlockRange, Network, parse_network, scan_range, scan_start_block};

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
        assert_eq!(parse_network("ethereum"), Some(Network::Ethereum));
    }

    #[test]
    fn parses_sepolia_network() {
        assert_eq!(parse_network("sepolia"), Some(Network::Sepolia));
    }

    #[test]
    fn rejects_unsupported_network() {
        assert_eq!(parse_network("unknown"), None);
        assert_eq!(parse_network(""), None);
        assert_eq!(parse_network("Ethereum"), None);
    }
}
