use std::fmt;
use std::process::ExitCode;

const DEFAULT_LOOKBACK: u64 = 100;
const DEFAULT_CONFIRMATIONS: u64 = 12;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BlockForgeError {
    UnsupportedNetwork { name: String },
    InvalidBlockRange { start: u64, end: u64 },
}

impl fmt::Display for BlockForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedNetwork { name } => {
                write!(f, "unsupported network: {name:?}")
            }
            Self::InvalidBlockRange { start, end } => {
                write!(f, "invalid block range: start {start} exceeds end {end}")
            }
        }
    }
}

impl std::error::Error for BlockForgeError {}

mod block_range {
    use super::BlockForgeError;

    #[derive(Debug, PartialEq, Eq)]
    pub struct BlockRange {
        start: u64,
        end: u64,
    }

    impl BlockRange {
        pub fn new(start: u64, end: u64) -> Result<Self, BlockForgeError> {
            if start > end {
                return Err(BlockForgeError::InvalidBlockRange { start, end });
            }

            Ok(Self { start, end })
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
    fn parse(name: &str) -> Result<Self, BlockForgeError> {
        match name {
            "ethereum" => Ok(Self::Ethereum),
            "sepolia" => Ok(Self::Sepolia),
            _ => Err(BlockForgeError::UnsupportedNetwork {
                name: String::from(name),
            }),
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

fn scan_range(
    latest_block: u64,
    lookback: u64,
    confirmations: u64,
) -> Result<Option<BlockRange>, BlockForgeError> {
    let Some(end_block) = latest_block.checked_sub(confirmations) else {
        return Ok(None);
    };

    let start_block = scan_start_block(end_block, lookback);

    let range = BlockRange::new(start_block, end_block)?;

    Ok(Some(range))
}

fn run(network_name: &str, latest_block: u64) -> Result<(), BlockForgeError> {
    let network = Network::parse(network_name)?;

    let config = ScanConfig::with_defaults(network);

    println!("BlockForge starting");
    println!("network: {}", config.network.as_str());
    println!("sample latest block: {latest_block}");
    println!("lookback: {}", config.lookback);
    println!("confirmation depth: {}", config.confirmations);

    match scan_range(latest_block, config.lookback, config.confirmations)? {
        Some(range) => {
            println!("scan start block: {}", range.start());
            println!("scan end block: {}", range.end());
            println!("blocks to scan: {}", range.block_count());
        }
        None => {
            println!("No eligible blocks to scan");
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run("ethereum", 21_000_000) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("BlockForge error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BlockForgeError, BlockRange, Network, ScanConfig, run, scan_range, scan_start_block,
    };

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

        assert_eq!(result, Ok(Some(expected)));
    }

    #[test]
    fn rejects_insufficient_confirmations() {
        let result = scan_range(5, 100, 12);

        assert_eq!(result, Ok(None));
    }

    #[test]
    fn clamps_scan_start_to_genesis() {
        let result = scan_range(15, 100, 12);

        let expected = BlockRange::new(0, 3).expect("Expected range must be valid");

        assert_eq!(result, Ok(Some(expected)));
    }

    #[test]
    fn handles_zero_confirmations() {
        let result = scan_range(100, 20, 0);

        let expected = BlockRange::new(80, 100).expect("Expected range must be valid");

        assert_eq!(result, Ok(Some(expected)));
    }

    #[test]
    fn handles_zero_range_lookback() {
        let result = scan_range(100, 0, 12);

        let expected = BlockRange::new(88, 88).expect("Expected range must be valid");

        assert_eq!(result, Ok(Some(expected)));
    }

    #[test]
    fn handles_genesis_at_confirmation_boundary() {
        let result = scan_range(12, 100, 12);

        let expected = BlockRange::new(0, 0).expect("Expected range must be valid");

        assert_eq!(result, Ok(Some(expected)));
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

        assert_eq!(
            range,
            Err(BlockForgeError::InvalidBlockRange {
                start: 200,
                end: 100,
            })
        );
    }

    #[test]
    fn allows_single_block_range() {
        let range = BlockRange::new(100, 100).expect("Single-block range should be valid");

        assert_eq!(range.start(), 100);
        assert_eq!(range.end(), 100);
    }

    #[test]
    fn parses_ethereum_network() {
        assert_eq!(Network::parse("ethereum"), Ok(Network::Ethereum));
    }

    #[test]
    fn parses_sepolia_network() {
        assert_eq!(Network::parse("sepolia"), Ok(Network::Sepolia));
    }

    #[test]
    fn rejects_unsupported_network() {
        assert_eq!(
            Network::parse("unknown"),
            Err(BlockForgeError::UnsupportedNetwork {
                name: String::from("unknown"),
            })
        );

        assert_eq!(
            Network::parse(""),
            Err(BlockForgeError::UnsupportedNetwork {
                name: String::new(),
            })
        );

        assert_eq!(
            Network::parse("Ethereum"),
            Err(BlockForgeError::UnsupportedNetwork {
                name: String::from("Ethereum"),
            })
        );
    }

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

    // New tests from Lesson 7

    #[test]
    fn formats_unsupported_network_error() {
        let error = BlockForgeError::UnsupportedNetwork {
            name: String::from("bitcoin"),
        };

        assert_eq!(error.to_string(), "unsupported network: \"bitcoin\"");
    }

    #[test]
    fn formats_invalid_block_range_error() {
        let error = BlockForgeError::InvalidBlockRange {
            start: 200,
            end: 100,
        };

        assert_eq!(
            error.to_string(),
            "invalid block range: start 200 exceeds end 100"
        );
    }

    #[test]
    fn run_rejects_unsupported_network() {
        let result = run("bitcoin", 100);

        assert_eq!(
            result,
            Err(BlockForgeError::UnsupportedNetwork {
                name: String::from("bitcoin"),
            })
        );
    }

    #[test]
    fn run_accepts_no_eligible_blocks() {
        let result = run("ethereum", 5);

        assert_eq!(result, Ok(()));
    }
}
