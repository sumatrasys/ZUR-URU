"""
Testing and benchmarking harness for Python URU plugins.
"""

import time
import zlib
from typing import Dict, Any
from .plugin import UruPlugin


def test_plugin_roundtrip(plugin: UruPlugin, sample_data: bytes) -> bool:
    """Verifies that invert_chunk(process_chunk(x)) == x exactly."""
    processed = plugin.process_chunk(sample_data)
    restored = plugin.invert_chunk(processed)
    return restored == sample_data


def benchmark_plugin(plugin: UruPlugin, sample_data: bytes) -> Dict[str, Any]:
    """
    Measures processing throughput (MB/s) and comparative compression ratio
    when combining the plugin's preconditioning with standard zlib/deflate.
    """
    orig_len = len(sample_data)
    if orig_len == 0:
        return {"error": "Sample data is empty"}

    # 1. Measure transformation speed
    start_time = time.perf_counter()
    transformed = plugin.process_chunk(sample_data)
    forward_duration = time.perf_counter() - start_time

    start_time = time.perf_counter()
    restored = plugin.invert_chunk(transformed)
    inverse_duration = time.perf_counter() - start_time

    if restored != sample_data:
        raise ValueError("Roundtrip integrity check failed! Inverted bytes do not match original.")

    # 2. Measure compression gains
    raw_compressed = zlib.compress(sample_data, level=6)
    plugin_compressed = zlib.compress(transformed, level=6)

    raw_ratio = orig_len / max(len(raw_compressed), 1)
    plugin_ratio = orig_len / max(len(plugin_compressed), 1)

    forward_mb_s = (orig_len / (1024 * 1024)) / max(forward_duration, 1e-6)
    inverse_mb_s = (orig_len / (1024 * 1024)) / max(inverse_duration, 1e-6)

    return {
        "plugin_name": plugin.name,
        "input_bytes": orig_len,
        "forward_speed_mb_s": round(forward_mb_s, 2),
        "inverse_speed_mb_s": round(inverse_mb_s, 2),
        "standard_compression_ratio": round(raw_ratio, 3),
        "uru_plugin_compression_ratio": round(plugin_ratio, 3),
        "ratio_improvement_pct": round(((plugin_ratio - raw_ratio) / raw_ratio) * 100.0, 2),
    }

