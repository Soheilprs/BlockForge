fn scan_start_block(latest_block: u64, lookback: u64) -> u64 {
    latest_block.saturating_sub(lookback)
}

fn print_network(network: &str) {
    println!("network: {network}");
}

fn main() {
    let network = String::from("ethereum");

    let latest_block: u64 = 21_000_000;
    let lookback: u64 = 100;

    let start_block = scan_start_block(latest_block, lookback);

    println!("ChainWatch starting");

    print_network(&network);

    println!("sample latest block: {latest_block}");
    println!("lookback: {lookback}");
    println!("scan start block: {start_block}");
}

#[cfg(test)]
mod tests {
    use super::scan_start_block;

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
}
