"""Measure release collector delivery without saving raw telemetry."""
import argparse
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import sys
import threading
import time

INTERVALS = (500, 1000, 2000, 3000)
MAX_BYTES = 1024 * 1024


def metric(frame, key, optional=False):
    value = frame.get(key)
    if optional and value is None:
        return None
    if type(value) not in (int, float) or not math.isfinite(value) or value < 0:
        raise ValueError(f"invalid {key}")
    return value


def read_sample(stream, clock=time.monotonic_ns):
    line = stream.readline(MAX_BYTES + 2)
    received = clock()
    if not line.endswith(b"\n") or len(line) > MAX_BYTES + 1:
        raise ValueError("missing, incomplete or oversized frame")
    frame = json.loads(line)
    if not isinstance(frame, dict) or frame.get("schema_version") != 1:
        raise ValueError("unexpected snapshot schema")
    return (received, metric(frame, "collection_duration_ms"),
            metric(frame, "collector_cpu_percent", True),
            metric(frame, "collector_memory_bytes", True), len(line))


def summarize(interval, samples):
    if len(samples) < 3:
        raise ValueError("need a warmup and at least two measured frames")
    # Use the warmup arrival only as a timing baseline.
    gaps = [(b[0] - a[0]) / 1e6 for a, b in zip(samples, samples[1:])]
    measured = samples[1:]
    costs = sorted(row[1] for row in measured)
    cpu = [row[2] for row in measured if row[2] is not None]
    rss = [row[3] for row in measured if row[3] is not None]
    return {
        "interval_ms": interval,
        "samples": len(measured),
        "mean_delivery_ms": round(statistics.mean(gaps), 3),
        "max_absolute_jitter_ms": round(max(abs(g - interval) for g in gaps), 3),
        "median_collection_ms": round(statistics.median(costs), 3),
        "p95_collection_ms": round(costs[math.ceil(0.95 * len(costs)) - 1], 3),
        "collection_overruns": sum(cost > interval for cost in costs),
        "cpu_samples": len(cpu),
        "mean_cpu_percent": round(statistics.mean(cpu), 3) if cpu else None,
        "rss_samples": len(rss),
        "max_sampled_rss_bytes": max(rss, default=None),
        "max_message_bytes": max(row[4] for row in measured),
    }


def measure(command, interval, count):
    args = [*command, "--watch", "--interval-ms", str(interval), "--samples", str(count + 1)]
    with subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL) as child:
        timer = threading.Timer(30 + 2 * count * interval / 1000, child.kill)
        timer.start()
        try:
            samples = [read_sample(child.stdout) for _ in range(count + 1)]
            if child.stdout.read(1) or child.wait() != 0:
                raise RuntimeError("unexpected collector output or exit status")
        finally:
            timer.cancel()
            if child.poll() is None:
                child.kill()
    return summarize(interval, samples)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--backend", type=Path)
    parser.add_argument("--samples", type=int, default=20)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if not 2 <= args.samples <= 600:
        parser.error("--samples must be between 2 and 600")
    name = "mizzy-manager-backend" + (".exe" if os.name == "nt" else "")
    default = Path(__file__).resolve().parents[1] / "backend" / "target" / "release" / name
    binary = (args.backend or default).resolve(strict=True)
    results = [measure([str(binary)], ms, args.samples) for ms in INTERVALS]
    report = json.dumps({"platform": sys.platform, "revision": os.getenv("GITHUB_SHA"),
                         "results": results}, indent=2, allow_nan=False)
    print(report)
    if args.output:
        args.output.write_text(report + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
