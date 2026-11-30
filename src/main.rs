const DEFAULT_LOOKBACK: u64 = 100;
const DEFAULT_CONFIRMATIONS: u64 = 12;

fn scan_start_block(end_block: u64, lookback: u64) -> u64 {
    end_block.saturating_sub(lookback)
}

fn scan_range(latest_block: u64, lookback: u64, confirmations: u64) -> Option<(u64, u64)> {
    let end_block = latest_block.checked_sub(confirmations)?;

    let start_block = scan_start_block(end_block, lookback);

    Some((start_block, end_block))
}

fn print_network(network: &str) {
    println!("network: {network}");
}

fn main() {
    let network = String::from("ethereum");
    let latest_block: u64 = 21_000_000;

    println!("BlockForge starting");

    print_network(&network);

    println!("sample latest block: {latest_block}");
    println!("lookback: {DEFAULT_LOOKBACK}");
    println!("confirmation depth: {DEFAULT_CONFIRMATIONS}");

    match scan_range(latest_block, DEFAULT_LOOKBACK, DEFAULT_CONFIRMATIONS) {
        Some((start, end)) => {
            println!("scan start block: {start}");
            println!("scan end block: {end}");
        }
        None => {
            println!("No eligible blocks to scan");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{scan_range, scan_start_block};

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

        assert_eq!(result, Some((68, 88)));
    }

    #[test]
    fn rejects_insufficient_confirmations() {
        let result = scan_range(5, 100, 12);

        assert_eq!(result, None);
    }

    #[test]
    fn clamps_scan_start_to_genesis() {
        let result = scan_range(15, 100, 12);

        assert_eq!(result, Some((0, 3)));
    }

    #[test]
    fn handles_zero_confirmations() {
        let result = scan_range(100, 20, 0);

        assert_eq!(result, Some((80, 100)));
    }

    #[test]
    fn handles_zero_range_lookback() {
        let result = scan_range(100, 0, 12);

        assert_eq!(result, Some((88, 88)));
    }

    #[test]
    fn handles_genesis_at_confirmation_boundary() {
        let result = scan_range(12, 100, 12);

        assert_eq!(result, Some((0, 0)));
    }
}
