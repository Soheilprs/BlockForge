# BlockForge

A Rust-based blockchain infrastructure project developed
incrementally to explore systems programming, software
architecture, networking, and distributed systems.

## Current functionality

- Confirmation-aware block scanning
- Default lookback and confirmation-depth configuration
- Safe block-height arithmetic
- Validated BlockRange domain model
- Encapsulated domain invariants
- Type-safe Ethereum and Sepolia network representation
- Network parsing and string representation
- Structured scanning configuration
- Overflow-safe inclusive block counting
- Typed application and domain errors
- Explicit distinction between absence and failure
- Standard error formatting and propagation
- Application error boundary and process exit codes
- Unit tests for scanning, configuration, and error handling

## Architecture

BlockForge currently consists of the following components:

- Network: supported network representation and parsing
- ScanConfig: scanning configuration and defaults
- BlockRange: validated block range and range operations
- BlockForgeError: structured application errors
- Scanner functions: independent block-range calculations
- run(): application orchestration
- main(): application error boundary and exit status

The application currently uses sample block heights and
does not connect to a live blockchain RPC provider.

## Error handling

BlockForge uses Result for fallible operations and Option
for legitimate absence of data.

Invalid configuration and domain values produce typed errors.
Insufficient confirmation depth is a successful empty outcome.

Fatal application errors are reported through the application
entry point and produce a nonzero process exit status.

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
- Modular application architecture
- Concurrent block processing
- Async Rust and Tokio
- Blockchain RPC integration
- Persistent storage
- RPC failover and reorganization handling
- Observability and performance engineering
- Production reliability
