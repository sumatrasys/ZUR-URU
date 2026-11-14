# URU & ZUR: Distributed Computing Architecture Specification
## Wire Protocols, Cluster Mesh Topology & Pluggable Engine Abstractions

**Specification Version:** v0.1-DRAFT  
**Status:** Architecture Specification  
**Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
**Target Environments:** Rust-based Distributed Operating Systems, RDMA Clustered Supercomputers, Edge Meshes, Cloud-Native Compute Fabrics  

---

## 1. Executive Summary & Vision

As modern computing evolves beyond single-chassis hardware, next-generation **Distributed Operating Systems** pool heterogeneous CPUs, GPUs, TPUs, memory, and NVMe arrays into a unified single-system image (SSI). In these architectures, execution threads and actor processes seamlessly migrate across physical machines based on thermal load, memory pressure, and accelerator availability.

However, the primary bottleneck in distributed systems is **Data Gravity and Network Serialization Latency**:
* **Legacy Archives Are Monolithic:** Formats such as TAR, ZIP, and 7z treat archives as sequential byte streams. Distributing a 100 GB dataset to 1,000 compute nodes requires either copying 100 TB over the network fabric or relying on bloated network filesystems (NFS/Ceph) with high metadata contention.
* **Redundant Network Transfers:** When workers across nodes request container images, ML model checkpoints, or build artifacts with 95% identical files, legacy systems repeatedly transfer identical byte sequences across interconnects.
* **Node Failure Vulnerability:** When physical nodes crash, reboot, or partition, conventional filesystems stall or lose data unless costly whole-node replication ($3\times$ storage overhead) is maintained.

### The ZUR/URU Advantage
The **ZUR container substrate** and **URU utility engine** are uniquely positioned to serve as the native storage and packaging substrate for distributed operating systems:
1. **BLAKE3 Content-Addressable Storage (CAS):** Files are chunked via FastCDC into content-defined slices. Identical chunks share identical 32-byte BLAKE3 hashes cluster-wide, enabling **zero-transfer deduplication across physical machines**.
2. **Decoupled Macro-Blocks & Checkpointed Index:** The file index (`PAGE_TABLE`) is independent of data blocks (`BLOCK`), enabling instant **Demand-Paged Execution** via Distributed Ghost-Mount over high-speed networks.
3. **Cauchy Reed-Solomon Erasure Coding:** Parity blocks can be striped across physical failure domains (nodes, racks, chassis) with minimal storage overhead ($1.2\times$ vs $3\times$) and automatic mathematical self-healing.
4. **Decoupled Architecture (Microkernel & Plugin Ready):** The core wire format remains pure, static, and C99/Rust baseline, while distributed transports (RDMA, QUIC, gRPC, Arrow Flight) plug in dynamically without bloating the base runtime.

---

## 2. Distributed Architecture Layers

```
+─────────────────────────────────────────────────────────────────────────────+
|           DISTRIBUTED OS RUNTIME / DISTRIBUTED ACTOR SYSTEM                 |
|       (Process Migration, Microkernel IPC, Distributed Schedulers)          |
+─────────────────────────────────────────────────────────────────────────────+
                                       │
                    POSIX / Virtual Filesystem (VFS) Hooks
                                       │
+──────────────────────────────────────▼──────────────────────────────────────+
|              DISTRIBUTED GHOST-MOUNT (Demand-Paged VFS)                     |
|   • Instant zero-copy mount: reads B-Tree PAGE_TABLE in < 1ms               |
|   • Multilevel Tiered Cache: L1 (RAM) -> L2 (NVMe) -> L3 (Cluster RDMA)     |
+──────────────────────────────────────┬──────────────────────────────────────+
                                       │
+──────────────────────────────────────▼──────────────────────────────────────+
|          URU CLUSTER MESH & CHUNK PROVIDER (uru-plugin-cluster)             |
|   • Consistent Hash Ring (Maglev / Ketama mapping chunks to node pools)     |
|   • Zero-Transfer Wire Deduplication (Query-before-transfer)                |
|   • Inter-Node Cauchy Reed-Solomon Erasure Striping                         |
|   • Push-Compute / Near-Data Processing Engine (Wasm / eBPF Sandboxes)      |
+──────────────────────────────────────┬──────────────────────────────────────+
                                       │
                       Pluggable Interconnect Drivers
              ┌────────────────────────┼────────────────────────┐
              ▼                        ▼                        ▼
     Kernel-Bypass RDMA        QUIC / WireGuard        Shared Cluster Memory
   (RoCE v2, InfiniBand)      (Wide-Area Mesh)         (CXL, Arrow Flight)
```

---

## 3. Distributed Wire Framing Specification

To support distributed topologies natively within `.zur` files without breaking single-machine readers, we specify two optional **Ancillary Extension Frames** (`frame_types >= 0x80`):

### 3.1 Cluster Manifest Frame (`FRAME_TYPE = 0x81`)
Declares cluster node identities, shard striping parameters, and rendezvous seeds:
```rust
#[repr(C)]
pub struct ClusterManifestHeader {
    /// Identifier: 0x81
    pub frame_type: u8,
    /// Cluster topology version (e.g. 1)
    pub cluster_version: u16,
    /// Total storage nodes declared in the cluster
    pub node_count: u32,
    /// Erasure coding configuration: K data shards
    pub k_data_shards: u16,
    /// Erasure coding configuration: M parity shards
    pub m_parity_shards: u16,
    /// 32-byte Cluster UUID
    pub cluster_uuid: [u8; 32],
}
```
**Payload Wire Layout:**
* `ClusterManifestHeader` (fixed 48 bytes)
* Array of `NodeDescriptor` entries:
  * `node_id: u64`
  * `rack_id: u32`
  * `endpoint_len: u16` + `endpoint_utf8: [u8]` (e.g. `rdma://10.0.1.42:9010` or `quic://node42.local:9010`)
  * `node_public_key: [u8; 32]` (Ed25519 identity key)

### 3.2 Remote Block Locator Frame (`FRAME_TYPE = 0x82`)
Allows a distributed archive to contain virtual references to macro-blocks physically persisted on remote machines:
```rust
#[repr(C)]
pub struct RemoteBlockRef {
    /// Content-addressed BLAKE3 hash of the macro-block
    pub block_hash: [u8; 32],
    /// Primary storage node ID
    pub primary_node_id: u64,
    /// Secondary/replica storage node ID (0 if none)
    pub replica_node_id: u64,
    /// Remote byte offset within the peer's block store
    pub peer_block_offset: u64,
    /// Compressed length stored on peer
    pub stored_len: u32,
    /// Uncompressed raw block length
    pub raw_len: u32,
}
```

---

## 4. Core Distributed Mechanisms

### 4.1 Content-Addressed Global Chunk Mesh (D-CAS)
Every chunk generated by FastCDC has a deterministic BLAKE3 identifier:
$$\text{chunk\_id} = \text{BLAKE3}(D_{\text{chunk}})$$

1. **Consistent Hash Ring:** Each node in the cluster is assigned positions on a 64-bit consistent hash ring. When an archiving job slices a file into chunks, each `chunk_id` maps to a primary owner node.
2. **Query-Before-Transfer:** When Node A needs to send an archive to Node B:
   * Node A sends a compact bloom filter or array of `chunk_id` hashes.
   * Node B responds with a bitmask of missing chunks.
   * Node A transmits **only the missing chunks**.
   * Bandwidth savings on incremental builds and updates exceed **90–98%**.

### 4.2 Distributed Scatter-Gather Archiving (Map-Reduce Compression)
Archiving multi-terabyte datasets is distributed across available cluster nodes:
1. **Map Phase:** Each worker node reads a partition of the source directory tree, runs SIMD-accelerated FastCDC, and computes chunk hashes locally.
2. **Routing Phase:** Nodes exchange chunk descriptors to detect cross-node duplicates.
3. **Compression Phase:** Unique chunks are grouped into 4 MiB Macro-Blocks and compressed in parallel using the selected codec (Zstd, LZMA2).
4. **Reduce Phase:** A designated coordinator node collects all `EntryRecord` entries, sorts paths canonically, writes checkpointed `INDEX_PAGE` frames, and appends the Master Tail Footer with the global BLAKE3 `root_hash`.

### 4.3 Multi-Level Tiered Caching in Distributed Ghost-Mount
When mounting a remote ZUR archive inside a distributed OS process, the VFS executes a 4-tier cache lookup:
* **Tier 1 (Local Host RAM):** Checked in $\approx 50\text{ ns}$ (in-process LRU page cache).
* **Tier 2 (Local NVMe Storage):** Checked in $\approx 10\ \mu\text{s}$ (direct block store).
* **Tier 3 (Cluster Peer via RDMA / RoCE):** Checked in $\approx 25\ \mu\text{s}$ (kernel-bypass direct memory fetch from neighbor).
* **Tier 4 (Object Store / Cold Tier):** Checked in $\approx 5–20\text{ ms}$ (HTTP Range / S3).

---

## 5. Pluggable Abstraction: `DistributedChunkProvider`

To preserve the simplicity and zero-dependency footprint of core `zur-core`, all distributed operations are decoupled via a clean, thread-safe asynchronous trait:

```rust
#[async_trait::async_trait]
pub trait DistributedChunkProvider: Send + Sync {
    /// Query the cluster mesh to locate where a chunk or block resides
    async fn locate_chunk(&self, chunk_id: &[u8; 32]) -> Result<ChunkLocation, ClusterError>;

    /// Fetch raw or compressed block bytes from a designated peer or local store
    async fn fetch_block(
        &self,
        node_id: u64,
        block_hash: &[u8; 32],
        offset: u64,
        length: u32,
    ) -> Result<Vec<u8>, ClusterError>;

    /// Publish a newly created macro-block and replicate erasure parity shards to peers
    async fn publish_block(
        &self,
        block_hash: &[u8; 32],
        block_data: &[u8],
        parity_shards: &[Vec<u8>],
    ) -> Result<BlockPublishReport, ClusterError>;

    /// Query cluster health, active peer count, and interconnect latency stats
    async fn cluster_telemetry(&self) -> Result<ClusterTelemetry, ClusterError>;
}

/// Physical or network location of a content-addressed block
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChunkLocation {
    /// In local host memory cache (instant access)
    LocalMemory,
    /// In local NVMe block store
    LocalDisk { offset: u64, length: u32 },
    /// On a remote cluster peer accessible via RDMA/network
    RemotePeer {
        node_id: u64,
        endpoint: String,
        transport: TransportType,
        latency_micros: u32,
    },
    /// Unavailable across active cluster nodes
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportType {
    RdmaRoce,
    Quic,
    GrpcFlight,
    SharedMemory,
}
```

---

## 6. Near-Data Processing ("Push Compute to Storage")

In a distributed OS, shipping 100 GB of log or telemetry data across nodes just to run a filter or grep is anti-pattern. URU distributed clusters support **Near-Data Processing**:
1. The client dispatches a signed WebAssembly or eBPF filter kernel to the remote storage nodes holding the target ZUR blocks.
2. The remote nodes decompress the relevant blocks in RAM, execute the filter kernel directly against the byte stream, and return only the matching records or aggregated values.
3. Network traffic is reduced by up to $10,000\times$.

---

## 7. Zero-Copy Rust Microkernel Integration

For emerging bare-metal Rust operating systems (such as **Theseus OS**, **Redox**, or **Asterinas**):
* The `libzur-minimal` C99/Rust library operates with **zero heap allocations** for header and index decoding.
* The distributed chunk provider integrates with the OS's virtual memory subsystem (`vm_map`), mapping remote ZUR blocks directly into process page tables via RDMA NIC page pinning without intermediate kernel buffer copies.
