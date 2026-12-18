# Evolution 2.0 — Prototype 0.3

A cross-platform Rust system-information backend with a native Qt 6/QML dashboard, targeting Windows and Linux.

## Backend

The Rust backend emits versioned JSON snapshots containing OS identity, CPU usage, RAM and process count. The collector keeps its sysinfo cache alive between samples and requests only the process identity needed for counting.

One-shot:
```sh
cd backend
cargo run
```

Continuous newline-delimited JSON:
```sh
cargo run -- --watch
cargo run -- --watch --interval-ms 2000
```

## Frontend

The Qt Quick UI launches the backend as a child process using `QProcess`, reads newline-delimited JSON, validates the schema and displays live CPU, memory, process count, OS and hostname values. The dashboard uses a Catppuccin Mocha visual system with a navigation rail, live-status indicator, metric cards and usage bars. Unimplemented navigation destinations are clearly marked as roadmap modules rather than presenting fake data.

Build the backend in release mode:
```sh
cd backend
cargo build --release
```

Build the UI:
```sh
cd frontend
cmake -S . -B build
cmake --build build
```

For automatic discovery, place the backend executable beside the UI executable:
- Linux: `mizzy-manager-backend`
- Windows: `mizzy-manager-backend.exe`

Alternatively, the `SystemMonitor::start(path)` API accepts an explicit backend executable path; command-line configuration for this path is a follow-up task.

## Validation

Backend:
```sh
cd backend
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
```

The GitHub Actions workflow runs formatting, tests, Clippy and release builds on Ubuntu and Windows.

## Current limitations

- Backend/UI communication currently uses a child process and JSON Lines on stdout. This is a prototype transport, not the final IPC/security design.
- Backend discovery currently checks beside the UI executable; installers and deployment layouts are not implemented.
- No privileged operations, service management, fan control, disk writes or remote access.
- GPU metrics, detailed process inspection, storage health and platform-specific hardware adapters remain future modules. The current QML layout has not yet been built or runtime-tested on native Windows and Linux.
- Rust is not assumed to outperform Go until equivalent workloads are benchmarked.
- Windows/Linux support remains unvalidated until CI and native runtime tests pass.
