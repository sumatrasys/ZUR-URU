"""
URU Plugin Development Kit (PDK) - Python SDK
High-level Python framework for prototyping domain preconditioning filters,
tensor transforms, and sub-second querying logic.
"""

from .plugin import (
    UruPlugin,
    UruDomain,
    TransformResult,
    uru_plugin,
    FileMeta,
)
from .runner import (
    test_plugin_roundtrip,
    benchmark_plugin,
)

__all__ = [
    "UruPlugin",
    "UruDomain",
    "TransformResult",
    "uru_plugin",
    "FileMeta",
    "test_plugin_roundtrip",
    "benchmark_plugin",
]

