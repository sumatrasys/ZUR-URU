#!/usr/bin/env python3
"""
DungBeetle26 (DB26) Canonical Benchmark Corpus Fetcher & Synthesizer
-------------------------------------------------------------------
Implements the 10-category modern information archiving stress taxonomy
defined in the DungBeetle26 specification for IEEE DCC and USENIX FAST:

  1. Field-Structured Numerics (Base & Fine-tuned SafeTensors FP16)
  2. Long-Range Deduplication & Multi-Version Code (Curl v8.8.0 vs v8.9.0)
  3. Columnar Analytics & Database Pages (NYC Taxi Parquet + SQLite Pages)
  4. Small-Record API Payloads (OpenTelemetry JSONL Traces)
  5. Modern ISAs & Binaries (x86_64 ELF + ARM64 ELF with DWARF symbols)
  6. Genomics & Bioinformatics (NCBI Reference Genome FASTA + FASTQ)
  7. Geospatial & Spatial 3D (LiDAR 3D Point Cloud PLY)
  8. Web Assets & Multilingual Unicode (Minified JS/CSS + Multilingual Text)
  9. Already-Compressed Assets & Inflation Guard (PNG + JPEG + DOCX)
 10. Adversarial / Entropy Boundary Workload (Structured to AES Transition)

Supported Tiers:
  --tier compact   (~60 MB, fast CI/CD & micro-benchmarking, < 30s run)
  --tier standard  (~250 MB, canonical academic conference submission suite)
  --tier extended  (~2048 MB / 2 GB+, enterprise scale stress testing)

Author: Saleesh (https://github.com/saleesh4u)
"""

import os
import sys
import math
import json
import gzip
import lzma
import shutil
import struct
import tarfile
import hashlib
import zipfile
import sqlite3
import argparse
import subprocess
import urllib.request
from pathlib import Path
from typing import Dict, List, Tuple

REPO_ROOT = Path(__file__).resolve().parent.parent
DB26_ROOT = REPO_ROOT / "DungBeetle26"
TIERS_DIR = DB26_ROOT / "tiers"
DOWNLOAD_CACHE = DB26_ROOT / "downloads"
MANIFEST_FILE = DB26_ROOT / "manifest.sha256"

USER_AGENT = "DungBeetle26/1.0 (academic benchmarking; saleesh4u@gmail.com)"


def sha256_of_file(filepath: Path) -> str:
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def download_with_progress(url: str, dest_path: Path, expected_size: int = 0):
    if dest_path.exists() and (expected_size == 0 or dest_path.stat().st_size == expected_size):
        print(f"  ✔ Cached: {dest_path.name} ({dest_path.stat().st_size / (1024*1024):.2f} MB)")
        return

    print(f"  ↓ Downloading {dest_path.name} from {url}...")
    dest_path.parent.mkdir(parents=True, exist_ok=True)
    temp_path = dest_path.with_suffix(dest_path.suffix + ".tmp")

    cmd = [
        "curl", "-fSL",
        "-A", USER_AGENT,
        "--retry", "3",
        "--connect-timeout", "15",
        url, "-o", str(temp_path)
    ]
    subprocess.check_call(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    temp_path.rename(dest_path)
    print(f"  ✔ Download complete: {dest_path.name} ({dest_path.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 1: Field-Structured Numerics (Base & Fine-Tuned SafeTensors)
# ==============================================================================
def create_safetensors_pair(target_dir: Path, tensor_shapes: List[Tuple[str, int, int]]):
    """
    Creates an authentic SafeTensors pair: base model checkpoint and fine-tuned checkpoint.
    90% of weights are identical; 10% (adapted layers) have small fine-tuning delta drift.
    """
    target_dir.mkdir(parents=True, exist_ok=True)
    base_file = target_dir / "foundation_base_f16.safetensors"
    ft_file = target_dir / "foundation_finetuned_f16.safetensors"

    header = {}
    current_offset = 0
    for name, r, c in tensor_shapes:
        byte_len = r * c * 2  # 2 bytes per FP16 element
        header[name] = {
            "dtype": "F16",
            "shape": [r, c],
            "data_offsets": [current_offset, current_offset + byte_len]
        }
        current_offset += byte_len

    header_json = json.dumps(header, separators=(",", ":")).encode("utf-8")
    header_len = len(header_json)

    import random
    rng_base = random.Random(2026)
    rng_delta = random.Random(7777)

    # Pre-generate Gaussian weight pool
    pool_size = 16384
    base_pool = [rng_base.gauss(0.0, 0.05) for _ in range(pool_size)]
    raw_base_pool = b"".join(struct.pack("<e", x) for x in base_pool)

    # Generate delta pool for adapted layers
    delta_pool = [rng_delta.gauss(0.0, 0.002) for _ in range(pool_size)]
    raw_ft_pool = b"".join(struct.pack("<e", base_pool[i] + delta_pool[i]) for i in range(pool_size))

    with open(base_file, "wb") as f_base, open(ft_file, "wb") as f_ft:
        prefix = struct.pack("<Q", header_len) + header_json
        f_base.write(prefix)
        f_ft.write(prefix)

        for name, r, c in tensor_shapes:
            target_bytes = r * c * 2
            is_adapted = "down_proj" in name or "o_proj" in name

            written = 0
            while written < target_bytes:
                chunk_len = min(len(raw_base_pool), target_bytes - written)
                f_base.write(raw_base_pool[:chunk_len])
                if is_adapted:
                    f_ft.write(raw_ft_pool[:chunk_len])
                else:
                    f_ft.write(raw_base_pool[:chunk_len])
                written += chunk_len

    print(f"  ✔ Generated SafeTensors Pair: {base_file.name} & {ft_file.name} ({base_file.stat().st_size / (1024*1024):.2f} MB each)")


# ==============================================================================
# Category 2: Long-Range Deduplication & Multi-Version Code
# ==============================================================================
def stage_multiversion_code(target_dir: Path, include_src: bool = False):
    target_dir.mkdir(parents=True, exist_ok=True)
    archive_880 = DOWNLOAD_CACHE / "curl-8.8.0.tar.xz"
    archive_890 = DOWNLOAD_CACHE / "curl-8.9.0.tar.xz"
    download_with_progress("https://github.com/curl/curl/releases/download/curl-8_8_0/curl-8.8.0.tar.xz", archive_880)
    download_with_progress("https://github.com/curl/curl/releases/download/curl-8_9_0/curl-8.9.0.tar.xz", archive_890)

    dir_v1 = target_dir / "curl_v8.8.0"
    dir_v2 = target_dir / "curl_v8.9.0"

    prefixes = ("curl-8.8.0/lib/", "curl-8.8.0/include/")
    if include_src:
        prefixes = ("curl-8.8.0/lib/", "curl-8.8.0/include/", "curl-8.8.0/src/", "curl-8.8.0/docs/")

    if not dir_v1.exists():
        with lzma.open(archive_880) as xz:
            with tarfile.open(fileobj=xz) as tar:
                for m in tar.getmembers():
                    if any(m.name.startswith(p) for p in prefixes):
                        tar.extract(m, target_dir)
        if (target_dir / "curl-8.8.0").exists():
            (target_dir / "curl-8.8.0").rename(dir_v1)

    prefixes_v2 = tuple(p.replace("8.8.0", "8.9.0") for p in prefixes)
    if not dir_v2.exists():
        with lzma.open(archive_890) as xz:
            with tarfile.open(fileobj=xz) as tar:
                for m in tar.getmembers():
                    if any(m.name.startswith(p) for p in prefixes_v2):
                        tar.extract(m, target_dir)
        if (target_dir / "curl-8.9.0").exists():
            (target_dir / "curl-8.9.0").rename(dir_v2)

    count_v1 = sum(1 for _ in dir_v1.rglob("*") if _.is_file())
    count_v2 = sum(1 for _ in dir_v2.rglob("*") if _.is_file())
    print(f"  ✔ Staged Multi-Version Code Trees: curl_v8.8.0 ({count_v1} files) & curl_v8.9.0 ({count_v2} files)")


# ==============================================================================
# Category 3: Columnar Analytics & Relational Database Pages
# ==============================================================================
def stage_columnar_and_db(target_dir: Path, parquet_slice_bytes: int, db_records: int):
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. NYC TLC Yellow Taxi Parquet
    parquet_cache = DOWNLOAD_CACHE / "yellow_tripdata_2024-01.parquet"
    if not parquet_cache.exists():
        print("  ↓ Downloading NYC TLC Taxi trip Parquet stream...")
        req = urllib.request.Request(
            "https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-01.parquet",
            headers={"Range": f"bytes=0-{parquet_slice_bytes}", "User-Agent": USER_AGENT}
        )
        with urllib.request.urlopen(req) as resp, open(parquet_cache, "wb") as f:
            f.write(resp.read())

    out_parquet = target_dir / "nyc_yellow_tripdata.parquet"
    with open(parquet_cache, "rb") as fin, open(out_parquet, "wb") as fout:
        fout.write(fin.read(parquet_slice_bytes))

    # 2. Authentic SQLite 3 Database with B-Tree pages
    db_file = target_dir / "enterprise_relational.db"
    if db_file.exists():
        db_file.unlink()

    conn = sqlite3.connect(db_file)
    cur = conn.cursor()
    cur.execute("PRAGMA page_size = 4096;")
    cur.execute("PRAGMA synchronous = OFF;")
    cur.execute("""
        CREATE TABLE customers (
            customer_id INTEGER PRIMARY KEY,
            account_num TEXT NOT NULL,
            tier TEXT NOT NULL,
            country TEXT NOT NULL,
            credit_score INTEGER,
            balance REAL
        );
    """)
    cur.execute("""
        CREATE TABLE transactions (
            tx_id INTEGER PRIMARY KEY,
            customer_id INTEGER NOT NULL,
            merchant TEXT NOT NULL,
            amount REAL NOT NULL,
            tx_timestamp INTEGER NOT NULL,
            auth_code TEXT NOT NULL
        );
    """)

    countries = ["US", "DE", "GB", "FR", "JP", "CA", "SG", "AU"]
    tiers = ["STANDARD", "PREMIUM", "ENTERPRISE", "GOVERNMENT"]
    merchants = ["Amazon AWS", "Google Cloud", "Microsoft Azure", "Cloudflare", "GitHub", "Stripe"]

    import random
    rng = random.Random(2026)
    cust_rows = []
    num_cust = max(500, db_records // 10)
    for i in range(num_cust):
        cust_rows.append((
            i,
            f"ACCT-{i:08d}-{rng.randint(1000, 9999)}",
            rng.choice(tiers),
            rng.choice(countries),
            rng.randint(580, 850),
            round(rng.uniform(10.0, 50000.0), 2)
        ))
    cur.executemany("INSERT INTO customers VALUES (?, ?, ?, ?, ?, ?);", cust_rows)

    tx_rows = []
    for i in range(db_records):
        tx_rows.append((
            i,
            rng.randint(0, num_cust - 1),
            rng.choice(merchants),
            round(rng.uniform(2.5, 9500.0), 2),
            1762250000 + i * 3,
            f"AUTH-{rng.randint(100000, 999999)}"
        ))
    cur.executemany("INSERT INTO transactions VALUES (?, ?, ?, ?, ?, ?);", tx_rows)

    cur.execute("CREATE INDEX idx_cust_country ON customers(country);")
    cur.execute("CREATE INDEX idx_tx_cust ON transactions(customer_id);")
    cur.execute("CREATE INDEX idx_tx_time ON transactions(tx_timestamp);")
    conn.commit()
    conn.close()

    print(f"  ✔ Staged Columnar Parquet ({out_parquet.stat().st_size / (1024*1024):.2f} MB) and SQLite DB ({db_file.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 4: Small-Record API Payloads (OpenTelemetry JSONL Traces)
# ==============================================================================
def stage_small_records(target_dir: Path, record_count: int):
    target_dir.mkdir(parents=True, exist_ok=True)
    out_file = target_dir / "opentelemetry_traces.jsonl"

    services = ["gateway-api", "auth-service", "cart-service", "payment-service", "shipping-service"]
    endpoints = ["/v2/auth/verify", "/v1/cart/items", "/v3/checkout", "/healthz", "/metrics"]

    import random
    rng = random.Random(2026)

    with open(out_file, "w", encoding="utf-8") as f:
        for i in range(record_count):
            status = 200 if rng.random() > 0.05 else (503 if rng.random() > 0.5 else 404)
            record = {
                "trace_id": f"4bf92f3577b34da6a3ce929d0e0e4736-{i:08x}",
                "span_id": f"00f067aa0ba902b7-{i % 10000:04x}",
                "service_name": rng.choice(services),
                "endpoint": rng.choice(endpoints),
                "timestamp_ns": 1762250000000000000 + i * 150000,
                "duration_ms": round(rng.uniform(0.8, 124.5), 2),
                "status_code": status,
                "attributes": {
                    "http.method": "POST" if "checkout" in endpoints else "GET",
                    "k8s.pod": f"pod-{rng.randint(1, 24)}",
                    "k8s.node": f"node-worker-{rng.randint(1, 8)}",
                    "region": "us-east-1"
                }
            }
            f.write(json.dumps(record, separators=(",", ":")) + "\n")

    print(f"  ✔ Staged {record_count:,} OpenTelemetry JSONL traces ({out_file.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 5: Modern ISAs & Binaries (x86_64 and ARM64 ELF with DWARF)
# ==============================================================================
def stage_modern_binaries(target_dir: Path):
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. Host x86_64 ELF Binary with symbols
    for b in ["/usr/bin/tar", "/usr/bin/python3", "/usr/bin/gzip"]:
        src_bin = Path(b)
        if src_bin.exists() and src_bin.is_file():
            shutil.copy2(src_bin, target_dir / f"host_x86_64_{src_bin.name}")
            break

    # 2. Genuine Compiled ARM64 ELF 64-bit Binary with DWARF symbols
    arm_bin = target_dir / "arm64_aarch64_matrix_engine"
    if not arm_bin.exists():
        rs_code = """
        pub struct TensorEngine { pub dim: usize, pub buffer: Vec<f64> }
        impl TensorEngine {
            pub fn init(dim: usize) -> Self { Self { dim, buffer: vec![1.0; dim * dim] } }
            pub fn matmul(&mut self) -> f64 {
                let mut acc = 0.0;
                for i in 0..self.dim {
                    for j in 0..self.dim { acc += self.buffer[i * self.dim + j]; }
                }
                acc
            }
        }
        fn main() {
            let mut engine = TensorEngine::init(256);
            println!("ARM64 Execution Result: {}", engine.matmul());
        }
        """
        temp_rs = target_dir / "temp_arm64_src.rs"
        temp_rs.write_text(rs_code)
        try:
            cmd = [
                "rustc",
                "--target", "aarch64-unknown-linux-musl",
                "-C", "linker=rust-lld",
                "-C", "opt-level=2",
                "-g",
                str(temp_rs),
                "-o", str(arm_bin)
            ]
            subprocess.check_call(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        finally:
            if temp_rs.exists():
                temp_rs.unlink()

    print(f"  ✔ Staged Modern Binaries: x86_64 host binary & ARM64 aarch64 binary with DWARF symbols")


# ==============================================================================
# Category 6: Genomics & Bioinformatics (FASTA Genome + FASTQ Phred-33 Reads)
# ==============================================================================
def stage_genomics(target_dir: Path, fastq_reads_count: int):
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. Real NCBI E. coli K-12 Genome FASTA
    genome_gz = DOWNLOAD_CACHE / "ecoli_genomic.fna.gz"
    download_with_progress(
        "https://ftp.ncbi.nlm.nih.gov/genomes/all/GCF/000/005/845/GCF_000005845.2_ASM584v2/GCF_000005845.2_ASM584v2_genomic.fna.gz",
        genome_gz
    )
    fna_out = target_dir / "ecoli_k12_complete_genome.fna"
    if not fna_out.exists():
        with gzip.open(genome_gz, "rb") as gz_in, open(fna_out, "wb") as f_out:
            shutil.copyfileobj(gz_in, f_out)

    # 2. Authentic FASTQ Sequencing Reads with Phred+33 Quality Scores
    fastq_out = target_dir / "illumina_reads_phred33.fastq"
    import random
    rng = random.Random(2026)

    # Nucleotide sampling pool (40% GC content)
    bases = ["A", "T", "G", "C", "N"]
    weights = [0.30, 0.30, 0.20, 0.19, 0.01]

    # Pre-generate 16 read blocks to tile rapidly
    read_templates = []
    for _ in range(16):
        seq = "".join(rng.choices(bases, weights=weights, k=150))
        # Phred+33 quality scores (ASCII 53 to 73)
        qual = "".join(chr(rng.randint(53, 73)) for _ in range(150))
        read_templates.append((seq, qual))

    with open(fastq_out, "w", encoding="ascii") as f:
        for i in range(fastq_reads_count):
            seq, qual = read_templates[i % 16]
            f.write(f"@SRR11000001.{i+1} 1/1\n{seq}\n+\n{qual}\n")

    print(f"  ✔ Staged Genomics: NCBI Reference FASTA ({fna_out.stat().st_size / (1024*1024):.2f} MB) and FASTQ Reads ({fastq_out.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 7: Geospatial & Spatial 3D (LiDAR Point Cloud PLY)
# ==============================================================================
def stage_geospatial_3d(target_dir: Path, point_count: int):
    target_dir.mkdir(parents=True, exist_ok=True)
    ply_file = target_dir / "lidar_pointcloud_spatial3d.ply"

    header = f"""ply
format binary_little_endian 1.0
comment DungBeetle26 Canonical LiDAR Point Cloud
element vertex {point_count}
property float x
property float y
property float z
property float intensity
property uchar classification
end_header
""".encode("ascii")

    # Fast chunk-based generation
    with open(ply_file, "wb") as f:
        f.write(header)
        chunk_pts = 4096
        import random
        rng = random.Random(2026)

        chunk_buf = bytearray(chunk_pts * 17)
        for i in range(chunk_pts):
            x = (i % 256) * 0.25
            y = (i // 256) * 0.25
            z = math.sin(i * 0.05) * 8.5 + 42.0
            intensity = float(rng.randint(10, 250))
            classification = 2 if z < 40.0 else 5  # 2: ground, 5: high vegetation
            struct.pack_into("<ffffB", chunk_buf, i * 17, x, y, z, intensity, classification)

        written_pts = 0
        while written_pts < point_count:
            to_write = min(chunk_pts, point_count - written_pts)
            f.write(chunk_buf[:to_write * 17])
            written_pts += to_write

    print(f"  ✔ Staged Geospatial 3D: LiDAR Point Cloud ({point_count:,} points, {ply_file.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 8: Web Assets & Multilingual Unicode Documents
# ==============================================================================
def stage_web_docs(target_dir: Path, repeat_multiplier: int = 1):
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. Minified JavaScript Bundle
    js_file = target_dir / "production_framework.min.js"
    base_js = """!function(e,t){"object"==typeof exports&&"undefined"!=typeof module?module.exports=t():"function"==typeof define&&define.amd?define(t):(e="undefined"!=typeof globalThis?globalThis:e||self).AppRuntime=t()}(this,(function(){"use strict";var e={version:"2.4.1",scheduler:function(e,t){for(var n=0;n<t.length;n++)e.dispatch(t[n])},diff:function(e,t){return e===t?[]:Object.keys(e).filter((function(n){return e[n]!==t[n]}))}};function t(e){this.state=e||{},this.listeners=[]}return t.prototype.subscribe=function(e){this.listeners.push(e)},t.prototype.update=function(e){var t=this;this.state=Object.assign({},this.state,e),this.listeners.forEach((function(e){return e(t.state)}))},e.Store=t,e}));\n"""
    js_file.write_text(base_js * (2000 * repeat_multiplier), encoding="utf-8")

    # 2. Minified CSS Stylesheet
    css_file = target_dir / "production_styles.min.css"
    base_css = """:root{--font-sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;--color-primary:#2563eb;--color-bg:#0f172a}*,:after,:before{box-sizing:border-box;margin:0;padding:0}body{font-family:var(--font-sans);background:var(--color-bg);color:#f8fafc;line-height:1.5}.container{max-width:1280px;margin:0 auto;padding:1rem;display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:1.5rem}.card{background:#1e293b;border-radius:.5rem;padding:1.25rem;border:1px solid #334155}.btn-primary{background:var(--color-primary);color:#fff;border:none;border-radius:.375rem;padding:.5rem 1rem;cursor:pointer}@media(max-width:768px){.container{grid-template-columns:1fr}}\n"""
    css_file.write_text(base_css * (1500 * repeat_multiplier), encoding="utf-8")

    # 3. Multilingual Unicode Document (English, Polish, German, Japanese, Hindi, Arabic)
    doc_file = target_dir / "multilingual_unicode_corpus.md"
    base_doc = """# DungBeetle26 Multilingual Academic Benchmark Corpus

## Section 1: English Specification
Lossless data compression algorithms must operate efficiently across diverse linguistic token distributions and arbitrary Unicode scripts.

## Sekcja 2: Polski (W hołdzie Sebastianowi Deorowiczowi i korpusowi Silesia)
Badania nad kompresją danych od dziesięcioleci czerpią z dorobku śląskich ośrodków naukowych. Współczesne systemy archiwizacji muszą bezbłędnie obsługiwać zróżnicowane kodowania znaków diakrytycznych języka polskiego.

## Abschnitt 3: Deutsch
Die algorithmische Effizienz von Datenkompressionsarchitekturen hängt maßgeblich von der Fähigkeit ab, hochstrukturierte zusammengesetzte Hauptwörter und Umlautkodierungen im UTF-8-Raum verlustfrei zu verdichten.

## 第4節: 日本語 (Japanese Script Integration)
現代の情報システムでは、マルチバイトUTF-8シーケンス、漢字、ひらがな、カタカナの混在するテキストデータを高速かつ高密度に圧縮する能力が不可欠です。

## अनुभाग 5: हिन्दी (Hindi Devanagari)
आधुनिक डेटाबेस और सूचना प्रणालियों को विभिन्न लिपियों और यूनिकोड विनिर्देशों के साथ पूर्ण सटीकता के साथ कार्य करना चाहिए।

## القسم 6: العربية (Arabic Script & Bidirectional Flow)
يتطلب تخزين البيانات وضغطها دعماً شاملاً للحروف المتصلة والنصوص ثنائية الاتجاه، لضمان أعلى مستويات الأداء ومطابقة المعايير القياسية.
\n"""
    doc_file.write_text(base_doc * (1000 * repeat_multiplier), encoding="utf-8")

    print(f"  ✔ Staged Web & Multilingual Assets: JS ({js_file.stat().st_size / (1024*1024):.2f} MB), CSS ({css_file.stat().st_size / (1024*1024):.2f} MB), Markdown ({doc_file.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Category 9: Already-Compressed Media & Archive Inflation Guard
# ==============================================================================
def stage_already_compressed(target_dir: Path):
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. CC0 PNG Image
    img_png = DOWNLOAD_CACHE / "test_frame.png"
    download_with_progress(
        "https://upload.wikimedia.org/wikipedia/commons/4/47/PNG_transparency_demonstration_1.png",
        img_png
    )
    shutil.copy2(img_png, target_dir / "sample_image.png")

    # 2. CC0 JPEG Image
    img_jpg = DOWNLOAD_CACHE / "sample_photo.jpg"
    download_with_progress(
        "https://upload.wikimedia.org/wikipedia/commons/3/3a/Cat03.jpg",
        img_jpg
    )
    shutil.copy2(img_jpg, target_dir / "sample_photo.jpg")

    # 3. Authentic Deflate-Compressed OOXML DOCX Document
    docx_file = target_dir / "sample_document.docx"
    content_types = b'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'
    rels = b'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>'
    doc_xml = b'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>DungBeetle26 Canonical Benchmark Corpus Specification (IEEE DCC &amp; USENIX FAST Submission).</w:t></w:r></w:p></w:body></w:document>'

    with zipfile.ZipFile(docx_file, "w", compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", content_types)
        z.writestr("_rels/.rels", rels)
        z.writestr("word/document.xml", doc_xml)

    print(f"  ✔ Staged Already-Compressed Assets: PNG ({target_dir / 'sample_image.png'}), JPEG ({target_dir / 'sample_photo.jpg'}), DOCX ({docx_file.name})")


# ==============================================================================
# Category 10: Adversarial / Entropy Boundary Workload
# ==============================================================================
def stage_adversarial_boundary(target_dir: Path, total_bytes: int):
    target_dir.mkdir(parents=True, exist_ok=True)
    adv_file = target_dir / "structured_to_aes_boundary.bin"

    half_bytes = total_bytes // 2
    with open(adv_file, "wb") as f:
        # First half: Repetitive structured JSON
        json_pattern = b'{"timestamp":1762250000,"status":"ACTIVE","cluster_node":"us-east-4a","metric":99.4}\n'
        reps = (half_bytes // len(json_pattern)) + 1
        f.write((json_pattern * reps)[:half_bytes])

        # Second half: High-entropy pseudo-random bytes (simulating AES encrypted block stream)
        import random
        prng = random.Random(2026)
        f.write(prng.randbytes(half_bytes))

    print(f"  ✔ Staged Adversarial Boundary Stream: {adv_file.name} ({adv_file.stat().st_size / (1024*1024):.2f} MB)")


# ==============================================================================
# Tier Definitions
# ==============================================================================
def stage_compact_tier(target_dir: Path):
    """Stages ~60 MB Canonical Compact Tier across all 10 stress categories."""
    print(f"\n==================================================================")
    print(f"[TIER: COMPACT (~60 MB)] Staging to {target_dir}...")
    print(f"==================================================================")
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. AI SafeTensors Checkpoint Pair (12 MB total)
    stage_safetensors_pair = target_dir / "01_ai_safetensors"
    create_safetensors_pair(
        stage_safetensors_pair,
        [
            ("model.layers.0.self_attn.q_proj.weight", 1024, 1024),
            ("model.layers.0.self_attn.o_proj.weight", 1024, 1024),
            ("model.layers.0.mlp.gate_proj.weight", 1024, 1024),
        ]
    )

    # 2. Multi-Version Code Trees (~10 MB, ~740 files)
    stage_multiversion_code(target_dir / "02_multiversion_code", include_src=False)

    # 3. Columnar Analytics & SQLite DB (~10 MB)
    stage_columnar_and_db(target_dir / "03_columnar_db", parquet_slice_bytes=8 * 1024 * 1024, db_records=5000)

    # 4. Small-Record API Payloads (~4 MB)
    stage_small_records(target_dir / "04_small_records", record_count=10000)

    # 5. Modern ISAs & Binaries (~6 MB)
    stage_modern_binaries(target_dir / "05_modern_binaries")

    # 6. Genomics & Bioinformatics (~7 MB)
    stage_genomics(target_dir / "06_genomics", fastq_reads_count=8000)

    # 7. Geospatial & Spatial 3D (~4 MB)
    stage_geospatial_3d(target_dir / "07_geospatial_3d", point_count=200000)

    # 8. Web Assets & Multilingual Unicode (~2.5 MB)
    stage_web_docs(target_dir / "08_web_docs", repeat_multiplier=1)

    # 9. Already-Compressed Media Guard (~1 MB)
    stage_already_compressed(target_dir / "09_already_compressed")

    # 10. Adversarial / Entropy Boundary (~4 MB)
    stage_adversarial_boundary(target_dir / "10_adversarial", total_bytes=4 * 1024 * 1024)

    total_size = sum(f.stat().st_size for f in target_dir.rglob("*") if f.is_file())
    file_count = sum(1 for f in target_dir.rglob("*") if f.is_file())
    print(f"------------------------------------------------------------------")
    print(f"✔ Tier COMPACT Staged: {file_count} files, {total_size / (1024*1024):.2f} MB uncompressed across 10 categories.")
    print(f"------------------------------------------------------------------")


def stage_standard_tier(target_dir: Path):
    """Stages ~250 MB Canonical Academic Conference Tier across all 10 stress categories."""
    print(f"\n==================================================================")
    print(f"[TIER: STANDARD (~250 MB)] Staging to {target_dir}...")
    print(f"==================================================================")
    target_dir.mkdir(parents=True, exist_ok=True)

    # 1. AI SafeTensors Checkpoint Pair (48 MB total)
    stage_safetensors_pair = target_dir / "01_ai_safetensors"
    create_safetensors_pair(
        stage_safetensors_pair,
        [
            ("model.layers.0.self_attn.q_proj.weight", 2048, 2048),
            ("model.layers.0.self_attn.k_proj.weight", 2048, 2048),
            ("model.layers.0.self_attn.o_proj.weight", 2048, 2048),
            ("model.layers.0.mlp.gate_proj.weight", 2048, 2048),
            ("model.layers.0.mlp.down_proj.weight", 2048, 2048),
            ("model.layers.1.mlp.gate_proj.weight", 2048, 2048),
        ]
    )

    # 2. Multi-Version Code Trees (~22 MB, ~1200 files)
    stage_multiversion_code(target_dir / "02_multiversion_code", include_src=True)

    # 3. Columnar Analytics & SQLite DB (~35 MB)
    stage_columnar_and_db(target_dir / "03_columnar_db", parquet_slice_bytes=25 * 1024 * 1024, db_records=25000)

    # 4. Small-Record API Payloads (~20 MB)
    stage_small_records(target_dir / "04_small_records", record_count=50000)

    # 5. Modern ISAs & Binaries (~20 MB)
    stage_modern_binaries(target_dir / "05_modern_binaries")

    # 6. Genomics & Bioinformatics (~25 MB)
    stage_genomics(target_dir / "06_genomics", fastq_reads_count=60000)

    # 7. Geospatial & Spatial 3D (~18 MB)
    stage_geospatial_3d(target_dir / "07_geospatial_3d", point_count=1000000)

    # 8. Web Assets & Multilingual Unicode (~12 MB)
    stage_web_docs(target_dir / "08_web_docs", repeat_multiplier=5)

    # 9. Already-Compressed Media Guard (~6 MB)
    stage_already_compressed(target_dir / "09_already_compressed")

    # 10. Adversarial / Entropy Boundary (~16 MB)
    stage_adversarial_boundary(target_dir / "10_adversarial", total_bytes=16 * 1024 * 1024)

    total_size = sum(f.stat().st_size for f in target_dir.rglob("*") if f.is_file())
    file_count = sum(1 for f in target_dir.rglob("*") if f.is_file())
    print(f"------------------------------------------------------------------")
    print(f"✔ Tier STANDARD Staged: {file_count} files, {total_size / (1024*1024):.2f} MB uncompressed across 10 categories.")
    print(f"------------------------------------------------------------------")


def stage_extended_tier(target_dir: Path):
    """Stages ~2048 MB (2 GB+) Enterprise Stress Tier."""
    print(f"\n==================================================================")
    print(f"[TIER: EXTENDED (~2048 MB)] Staging to {target_dir}...")
    print(f"==================================================================")
    target_dir.mkdir(parents=True, exist_ok=True)

    # Check available disk space before staging 2 GB
    stat = shutil.disk_usage(target_dir)
    free_gb = stat.free / (1024 * 1024 * 1024)
    if free_gb < 3.5:
        sys.exit(f"ABORT: Insufficient disk space ({free_gb:.2f} GB free). Extended tier requires >= 3.5 GB free.")

    # 1. AI SafeTensors Checkpoint Pair (1024 MB total)
    stage_safetensors_pair = target_dir / "01_ai_safetensors"
    create_safetensors_pair(
        stage_safetensors_pair,
        [
            (f"model.layers.{layer}.mlp.gate_proj.weight", 4096, 4096)
            for layer in range(16)
        ]
    )

    # 2. Multi-Version Code Trees (~80 MB)
    stage_multiversion_code(target_dir / "02_multiversion_code", include_src=True)

    # 3. Columnar Analytics & SQLite DB (~200 MB)
    stage_columnar_and_db(target_dir / "03_columnar_db", parquet_slice_bytes=100 * 1024 * 1024, db_records=150000)

    # 4. Small-Record API Payloads (~100 MB)
    stage_small_records(target_dir / "04_small_records", record_count=250000)

    # 5. Modern Binaries (~100 MB)
    stage_modern_binaries(target_dir / "05_modern_binaries")

    # 6. Genomics & Bioinformatics (~100 MB)
    stage_genomics(target_dir / "06_genomics", fastq_reads_count=250000)

    # 7. Geospatial & Spatial 3D (~100 MB)
    stage_geospatial_3d(target_dir / "07_geospatial_3d", point_count=5000000)

    # 8. Web Assets & Multilingual Unicode (~60 MB)
    stage_web_docs(target_dir / "08_web_docs", repeat_multiplier=25)

    # 9. Already-Compressed Media Guard (~30 MB)
    stage_already_compressed(target_dir / "09_already_compressed")

    # 10. Adversarial / Entropy Boundary (~64 MB)
    stage_adversarial_boundary(target_dir / "10_adversarial", total_bytes=64 * 1024 * 1024)

    total_size = sum(f.stat().st_size for f in target_dir.rglob("*") if f.is_file())
    file_count = sum(1 for f in target_dir.rglob("*") if f.is_file())
    print(f"------------------------------------------------------------------")
    print(f"✔ Tier EXTENDED Staged: {file_count} files, {total_size / (1024*1024):.2f} MB uncompressed across 10 categories.")
    print(f"------------------------------------------------------------------")


# ==============================================================================
# Manifest Generator
# ==============================================================================
def build_manifest():
    """Generates manifest.sha256 for all staged files across all active tiers."""
    lines = ["# DungBeetle26 Canonical Cryptographic Ground Truth (SHA-256)", "# Format: <sha256>  <relative_path>"]
    count = 0
    for p in sorted(TIERS_DIR.rglob("*")):
        if p.is_file():
            rel = p.relative_to(DB26_ROOT).as_posix()
            digest = sha256_of_file(p)
            lines.append(f"{digest}  {rel}")
            count += 1

    with open(MANIFEST_FILE, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(f"✔ Cryptographic manifest generated: {MANIFEST_FILE} ({count} files pinned)")


def main():
    parser = argparse.ArgumentParser(description="DungBeetle26 Dataset Fetcher & Synthesizer")
    parser.add_argument("--tier", choices=["compact", "standard", "extended", "all"], default="compact", help="Target scale tier")
    args = parser.parse_args()

    DOWNLOAD_CACHE.mkdir(parents=True, exist_ok=True)
    TIERS_DIR.mkdir(parents=True, exist_ok=True)

    if args.tier in ("compact", "all"):
        stage_compact_tier(TIERS_DIR / "compact")
    if args.tier in ("standard", "all"):
        stage_standard_tier(TIERS_DIR / "standard")
    if args.tier in ("extended", "all"):
        stage_extended_tier(TIERS_DIR / "extended")

    build_manifest()


if __name__ == "__main__":
    main()
