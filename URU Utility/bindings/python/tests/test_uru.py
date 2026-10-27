# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u

import os
import sys
import tempfile
import unittest

# Ensure the python binding package is on sys.path
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..")))

import uru


class TestUruPythonBindings(unittest.TestCase):

    def test_version(self):
        v = uru.version()
        self.assertEqual(v, "0.3.0")

    def test_hardware_prober(self):
        topo = uru.probe_hardware()
        self.assertIn("logical_cores", topo)
        self.assertIn("total_ram_bytes", topo)
        self.assertGreater(topo["logical_cores"], 0)
        self.assertGreater(topo["total_ram_bytes"], 0)

    def test_roundtrip_archive_and_entropy(self):
        with tempfile.TemporaryDirectory() as tmp_dir:
            # 1. Create dummy files
            f1 = os.path.join(tmp_dir, "file1.txt")
            with open(f1, "w") as f:
                f.write("Hello from URU High-Performance Python Bindings!\n" * 50)

            # 2. Package into .zur archive
            arc_path = os.path.join(tmp_dir, "test.zur")
            uru.create(arc_path, [f1], codec="zstd", level=3)
            self.assertTrue(os.path.exists(arc_path))
            self.assertGreater(os.path.getsize(arc_path), 0)

            # 3. Analyze Shannon Entropy
            entropy, buckets = uru.entropy_analysis(arc_path, bucket_count=8)
            self.assertGreater(entropy, 0.0)
            self.assertEqual(len(buckets), 8)

            # 4. Verify Archive
            root_hash = uru.verify(arc_path)
            self.assertEqual(len(root_hash), 64)

            # 5. Extract Archive with memory governor
            out_dir = os.path.join(tmp_dir, "extracted")
            uru.extract(arc_path, out_dir, max_memory="256MB")

            # Check extracted file
            extracted_file = os.path.join(out_dir, "file1.txt")
            self.assertTrue(os.path.exists(extracted_file))
            with open(extracted_file, "r") as f:
                content = f.read()
            self.assertIn("Hello from URU High-Performance Python Bindings!", content)


if __name__ == "__main__":
    unittest.main()
