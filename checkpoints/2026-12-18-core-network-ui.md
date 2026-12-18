
## CPU core visualization and network rate formatting

Added per-logical-CPU utilization bars, clamped to 0–100, and reused validated rate formatter for network throughput (MiB/s, unavailable for invalid or missing values). CI #33 Linux Qt and both Rust jobs passed; Windows Qt and newer runs pending. New revision not validated.
