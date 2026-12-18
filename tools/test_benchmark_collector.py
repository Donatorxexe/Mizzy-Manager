import io
import json
import sys
import unittest

import benchmark_collector as bench


class BenchmarkTest(unittest.TestCase):
    def test_timing_and_warmup(self):
        for ms in bench.INTERVALS:
            rows = [(0, 9000, 99, 9000, 9999),
                    (ms * 1000000, 3, 0, 50, 80),
                    ((2 * ms + 7) * 1000000, ms + 1, 4, 60, 100)]
            result = bench.summarize(ms, rows)
            self.assertEqual(result["mean_delivery_ms"], ms + 3.5)
            self.assertEqual(result["max_absolute_jitter_ms"], 7)
            self.assertEqual(result["collection_overruns"], 1)
            self.assertEqual(result["p95_collection_ms"], ms + 1)
            self.assertEqual(result["mean_cpu_percent"], 2)
            self.assertEqual(result["max_sampled_rss_bytes"], 60)
            self.assertEqual(result["max_message_bytes"], 100)

    def test_missing_counters_and_privacy(self):
        payload = b'{"schema_version":1,"collection_duration_ms":2,"hostname":"secret"}\n'
        sample = bench.read_sample(io.BytesIO(payload))
        result = bench.summarize(500, [sample] * 3)
        self.assertIsNone(result["mean_cpu_percent"])
        self.assertIsNone(result["max_sampled_rss_bytes"])
        self.assertNotIn("secret", json.dumps(result))

    def test_bad_frames(self):
        for data in [b"", b"{}", b"[]\n", b'{"schema_version":2}\n',
                     b'{"schema_version":1,"collection_duration_ms":NaN}\n',
                     b"x" * (bench.MAX_BYTES + 1) + b"\n"]:
            with self.assertRaises(ValueError):
                bench.read_sample(io.BytesIO(data))

    def test_child_protocol(self):
        script = """
import sys
assert sys.argv[1:] == ["--watch", "--interval-ms", "500", "--samples", "3"]
for _ in range(3):
    print('{"schema_version":1,"collection_duration_ms":0.3}')
"""
        result = bench.measure([sys.executable, "-c", script], 500, 2)
        self.assertEqual(result["samples"], 2)
        self.assertEqual(result["median_collection_ms"], 0.3)

    def test_no_extra_frames_or_failed_exit(self):
        script = """print('{"schema_version":1,"collection_duration_ms":1}\\n' * 3, end='')"""
        for suffix in [";print(1)", ";raise SystemExit(1)"]:
            with self.assertRaises(RuntimeError):
                bench.measure([sys.executable, "-c", script + suffix], 500, 2)
