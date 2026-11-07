"""
Core Python PDK plugin abstractions matching URU C-ABI v2.
"""

from enum import IntEnum
from dataclasses import dataclass
from typing import Optional, List, Type


class UruDomain(IntEnum):
    GENERAL = 0
    FINTECH = 1
    HEALTHCARE = 2
    GEOSPATIAL = 3
    AI_ML = 4
    MEDIA_VFX = 5
    SECURITY_HSM = 6


@dataclass
class FileMeta:
    filename: str
    extension: str
    mime_type: str = ""
    uncompressed_size: int = 0
    stream_offset: int = 0


@dataclass
class TransformResult:
    status_code: int = 0
    data: bytes = b""

    @property
    def ok(self) -> bool:
        return self.status_code == 0


class UruPlugin:
    """Base class for authoring Python URU plugins."""

    name: str = "custom-python-plugin"
    domain: UruDomain = UruDomain.GENERAL

    def initialize(self) -> bool:
        return True

    def shutdown(self) -> None:
        pass

    def process_chunk(self, data: bytes) -> bytes:
        """Forward chunk transformation (e.g. byte shuffle, preconditioning)."""
        raise NotImplementedError("process_chunk must be implemented by plugin")

    def invert_chunk(self, data: bytes) -> bytes:
        """Inverse chunk transformation (restore original bytes)."""
        raise NotImplementedError("invert_chunk must be implemented by plugin")

    def build_domain_index(self, meta: FileMeta, data: bytes) -> bytes:
        """Builds custom index header bytes."""
        return b""

    def query_domain_index(self, query: str, index_data: bytes) -> List[int]:
        """Returns byte offsets matching query."""
        return []

    def security_redact(self, meta: FileMeta, data: bytearray) -> int:
        """In-place DLP / PII redaction hook."""
        return 0


def uru_plugin(cls: Type[UruPlugin]) -> Type[UruPlugin]:
    """Class decorator to register a Python URU plugin."""
    return cls

