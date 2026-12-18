#!/usr/bin/env python3
"""Measure backend snapshot latency using a finite NDJSON capture."""
import argparse
import json
import statistics
import subprocess
import time

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backend")
    parser.add_argument("--samples", type=int, default=30)
    parser.add_argument("--interval-ms", type=int, default=1000)
    args = parser.parse_args()
    if not 1 <= args.samples <= 1000 or not 250 <= args.interval_ms <= 60000:
        parser.error("samples must be 1..1000 and interval 250..60000 ms")
    start = time.monotonic()
    result = subprocess.run(
        [args.backend, "--watch", "--samples", str(args.samples),
         "--interval-ms", str(args.interval_ms)],
        capture_output=True, text=True, check=True,
        timeout=args.samples * args.interval_ms / 1000 + 120,
    )
    snapshots = [json.loads(line) for line in result.stdout.splitlines()]
    if len(snapshots) != args.samples:
        raise ValueError("unexpected snapshot count")
    durations = sorted(float(s["collection_duration_ms"]) for s in snapshots)
    print(json.dumps({
        "samples": len(snapshots),
        "wall_seconds": time.monotonic() - start,
        "collection_median_ms": statistics.median(durations),
        "collection_max_ms": max(durations),
        "stdout_bytes": len(result.stdout.encode("utf-8")),
    }, indent=2))

if __name__ == "__main__":
    main()
