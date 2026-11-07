"""
Example Python Plugin: Genomics FASTQ Nucleotide 2-bit Packer
Compresses DNA sequences ('A', 'C', 'G', 'T') from 8 bits per base to 2 bits per base.
"""

import sys
import os

# Add pdk/python to path
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "../../python")))

from uru_pdk import UruPlugin, UruDomain, uru_plugin, test_plugin_roundtrip, benchmark_plugin


@uru_plugin
class GenomicsFastqPlugin(UruPlugin):
    name = "uru-bio-genomics"
    domain = UruDomain.HEALTHCARE

    _BASE_MAP = {b'A'[0]: 0, b'C'[0]: 1, b'G'[0]: 2, b'T'[0]: 3}
    _REV_MAP = [b'A', b'C', b'G', b'T']

    def process_chunk(self, data: bytes) -> bytes:
        # Pack 4 nucleotides per byte
        packed = bytearray()
        for i in range(0, len(data), 4):
            chunk = data[i:i + 4]
            byte_val = 0
            for j, b in enumerate(chunk):
                code = self._BASE_MAP.get(b, 0)
                byte_val |= (code << (2 * (3 - j)))
            packed.append(byte_val)
        return bytes(packed)

    def invert_chunk(self, data: bytes) -> bytes:
        # Unpack 4 nucleotides per byte
        unpacked = bytearray()
        for b in data:
            for j in range(4):
                code = (b >> (2 * (3 - j))) & 0x03
                unpacked.append(self._REV_MAP[code][0])
        return bytes(unpacked)


if __name__ == "__main__":
    plugin = GenomicsFastqPlugin()
    sample_dna = b"ACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGT" * 1000

    print(f"Testing {plugin.name}...")
    is_valid = test_plugin_roundtrip(plugin, sample_dna)
    print(f"Roundtrip Fidelity: {'PASSED [OK]' if is_valid else 'FAILED [X]'}")

    metrics = benchmark_plugin(plugin, sample_dna)
    print("\nBenchmark Results:")
    for k, v in metrics.items():
        print(f"  {k}: {v}")

