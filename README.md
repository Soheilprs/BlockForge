# BlockForge

A Rust-based blockchain infrastructure project developed
incrementally to explore systems programming, software
architecture, networking, and distributed systems.

## Current functionality

- Confirmation-aware block scanning
- Default lookback and confirmation-depth configuration
- Safe block-height arithmetic
- Handling of insufficient confirmation depth
- Validated BlockRange domain model
- Encapsulated domain invariants
- Type-safe Ethereum and Sepolia network representation
- Network parsing and string representation
- Structured scanning configuration
- Overflow-safe inclusive block counting
- Unit tests for scanning, configuration, and validation

## Architecture

BlockForge currently consists of the following components:

- Network: supported network representation and parsing
- ScanConfig: scanning configuration and defaults
- BlockRange: validated block range and range operations
- Scanner functions: independent block-range calculations
- Application entry point: coordination and presentation

The application currently uses sample block heights and
does not connect to a live blockchain RPC provider.

## Development

```bash
cargo run
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Release build

```bash
cargo build --release
```

## Roadmap

- Rust fundamentals and domain modeling
- Software architecture and design patterns
- Structured error handling
- Concurrent block processing
- Async Rust and Tokio
- Blockchain RPC integration
- Persistent storage
- RPC failover and reorganization handling
- Observability and performance engineering
- Production reliability
