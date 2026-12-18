# Collector performance

## First automated baseline

[CI #44](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50303533231) measured release binaries from `43380e598c6685c8c8d5145e01f10b487b2c82aa9f9b1d16eaa2179c24df2536` on 2026-12-18. Each platform ran one warmup plus five measured frames per setting. The collector reported zero collection overruns across the 40 measured frames.

| Runner | Target ms | Mean delivery ms | Max absolute deviation ms | Median collection ms | Mean CPU % | Max sampled RSS MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ubuntu | 500 | 500.095 | 0.225 | 2.737 | 0 | 2.98 |
| Ubuntu | 1000 | 1000.513 | 1.986 | 2.802 | 0 | 2.97 |
| Ubuntu | 2000 | 2000.134 | 0.342 | 2.999 | 0 | 2.98 |
| Ubuntu | 3000 | 3000.135 | 0.444 | 2.968 | 0 | 2.95 |
| Windows | 500 | 500 | 0 | 9.131 | 0.625 | 19.51 |
| Windows | 1000 | 1003.2 | 16 | 12.181 | 0 | 18.77 |
| Windows | 2000 | 1997 | 15 | 14.449 | 0.469 | 18.80 |
| Windows | 3000 | 3000 | 16 | 14.452 | 0.624 | 18.71 |

Timing describes the interval between consecutive complete lines at the reader. OS timer resolution, scheduling and pipe buffering affect the results. Collection duration ends inside the backend before JSON encoding and output. A collection overrun means this duration exceeded the configured interval. Late delivery is possible even with no collection overruns.

The CPU counter uses 100% per logical core. A zero reading can reflect counter precision, especially in short runs. RSS measures the collector's resident memory at refresh time and excludes the Qt UI. Missing counters produce null results and separate valid sample counts. These short measurements cannot establish hardware requirements, an improvement over an older build or a Linux versus Windows ranking.

## Repeat run

[CI #45](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50303759727) repeated the same benchmark at `1e969579a39cf36527697387022db92894b4ad0e5bcfb734fa1351e56ccb0a9d` after the UI changes. Again all 40 measured frames stayed within the collection budget. These runs used the same collector code. The different medians show why these results should not be used as hard thresholds.

| Runner | Target ms | Mean delivery ms | Max absolute deviation ms | Median collection ms | Mean CPU % | Max sampled RSS MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ubuntu | 500 | 500.126 | 0.183 | 5.004 | 0.804 | 2.97 |
| Ubuntu | 1000 | 1000.223 | 0.664 | 5.199 | 0.201 | 2.97 |
| Ubuntu | 2000 | 2000.132 | 1.008 | 5.493 | 0.1 | 2.96 |
| Ubuntu | 3000 | 3000.197 | 0.473 | 5.523 | 0.134 | 2.94 |
| Windows | 500 | 500 | 0 | 8.099 | 0.625 | 19.55 |
| Windows | 1000 | 1000 | 0 | 7.945 | 1.25 | 18.75 |
| Windows | 2000 | 2000 | 16 | 13.513 | 0.935 | 18.77 |
| Windows | 3000 | 3000 | 16 | 15.984 | 0.52 | 18.69 |

The Performance page shows the current collector CPU, memory and collection time. Its history label measures the span between accepted snapshots with a monotonic clock. The charts space samples evenly, so any stall contributes to the span without widening the gap between plotted points.

The existing bundle check in `tools/benchmark_backend.py` measures wall time and payload size at a single interval. The four-interval report measures delivery gaps and self counters independently on the release binary.

## Reproduce

From the repository root with Rust and Python 3.9+ installed, run the following commands. The benchmark uses only the Python standard library.

```sh
cargo build --release --manifest-path backend/Cargo.toml
python tools/benchmark_collector.py --samples 60 --output collector.json
```

Use `python3` if needed. Supply `--backend PATH` for an existing release executable. The default executable is under `backend/target/release`. One run with 60 samples per setting takes about 6.5 minutes plus startup time. The parser checks the 1 MiB line limit and the snapshot schema. It keeps numeric observations only and writes no raw snapshots. The report includes the runner platform and GITHUB_SHA when available.

CI publishes the reports as `collector-performance-Linux` and `collector-performance-Windows`. With five samples the nearest-rank p95 is the maximum. Use longer runs on the same machine and workload for regression decisions. Repeat after idle warmup and during a representative game, keeping power policy and display settings constant. Measure the UI separately before drawing conclusions about total resource use.
