# Mizzy Manager backend

Rust system-information collector for Evolution 2.0.

## Requirements
- Rust stable (MSRV declared in Cargo.toml).
- Cargo.

## Run
```sh
cargo run
cargo run -- --watch
cargo run -- --watch --interval-ms 2000
```

The backend writes one JSON object per line to stdout. In watch mode it reuses a single collector so CPU usage can be calculated from consecutive samples.

## Validate
```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

The JSON snapshot is versioned with `schema_version`. Consumers must reject unknown schema versions and treat optional OS metadata as nullable.
