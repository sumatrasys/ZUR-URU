#!/usr/bin/env python3
"""
Multi-Version Software Workspace Corpus Generator
-------------------------------------------------
Generates a canonical, deterministic multi-version development repository
representing 3 consecutive snapshots of a TypeScript / Rust microservices
project (source code, common utility libraries, JSON schemas, build assets).

This models real-world developer workspaces where files have 70% shared
redundancy across versions, allowing FastCDC / VectorCDC content-defined
deduplication to be empirically evaluated against traditional archivers.
"""

import os
import shutil
import hashlib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
TARGET_DIR = REPO_ROOT / "benchmarks" / "corpora" / "workspace_versions"


def generate_corpus():
    if TARGET_DIR.exists():
        shutil.rmtree(TARGET_DIR)
    TARGET_DIR.mkdir(parents=True, exist_ok=True)

    print(f"Generating Multi-Version Workspace Corpus in {TARGET_DIR}...")

    # Shared library code (identical across versions)
    shared_core_ts = """
    // Core Mathematical Utilities v1.0 - Unmodified across versions
    export class FastVectorMatrix {
        private elements: Float64Array;
        constructor(public readonly size: number) {
            this.elements = new Float64Array(size * size);
        }
        public multiply(factor: number): void {
            for (let i = 0; i < this.elements.length; i++) {
                this.elements[i] = Math.sin(i) * factor + Math.cos(i);
            }
        }
        public computeNorm(): number {
            let sum = 0;
            for (let i = 0; i < this.elements.length; i++) {
                sum += this.elements[i] * this.elements[i];
            }
            return Math.sqrt(sum);
        }
    }
    """ * 300  # ~250 KB per copy

    shared_schema_json = """
    {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "TelemetryEventBatch",
        "type": "object",
        "properties": {
            "batchId": { "type": "string", "format": "uuid" },
            "producerId": { "type": "string" },
            "records": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "timestamp": { "type": "integer" },
                        "metricKey": { "type": "string" },
                        "metricValue": { "type": "number" },
                        "tags": { "type": "array", "items": { "type": "string" } }
                    },
                    "required": ["timestamp", "metricKey", "metricValue"]
                }
            }
        },
        "required": ["batchId", "records"]
    }
    """ * 150  # ~120 KB per copy

    # Generate 3 versions
    for version_idx in [1, 2, 3]:
        v_dir = TARGET_DIR / f"v{version_idx}"
        v_dir.mkdir(parents=True, exist_ok=True)

        # 1. Identical files (present in all versions)
        (v_dir / "matrix_core.ts").write_text(shared_core_ts, encoding="utf-8")
        (v_dir / "events_schema.json").write_text(shared_schema_json, encoding="utf-8")

        # 2. Shared vendor dependency (simulating node_modules bundle)
        vendor_file = v_dir / "vendor_bundle.js"
        vendor_content = f"/* Vendor Library Bundle v{1.0} */\n" + (shared_core_ts[:15000] * 40)
        vendor_file.write_text(vendor_content, encoding="utf-8")

        # 3. Version-specific application code (evolving)
        app_file = v_dir / f"app_service_v{version_idx}.ts"
        app_content = f"""
        // Application Service logic specific to Release {version_idx}
        import {{ FastVectorMatrix }} from './matrix_core';
        export function executeReleasePipeline() {{
            const mat = new FastVectorMatrix(256);
            mat.multiply({version_idx * 1.5});
            console.log("Release {version_idx} status: operational", mat.computeNorm());
        }}
        """ * 200
        app_file.write_text(app_content, encoding="utf-8")

    total_bytes = sum(f.stat().st_size for f in TARGET_DIR.rglob("*") if f.is_file())
    file_count = sum(1 for f in TARGET_DIR.rglob("*") if f.is_file())
    print(f"✔ Workspace versions generated: {file_count} files, {total_bytes / (1024 * 1024):.2f} MB uncompressed.")


if __name__ == "__main__":
    generate_corpus()

