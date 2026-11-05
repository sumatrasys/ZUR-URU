// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::VfsError;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

/// Interconnect transport protocol used by distributed cluster nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransportType {
    /// Remote Direct Memory Access over Converged Ethernet (RoCE v2) or InfiniBand
    RdmaRoce,
    /// Multiplexed encrypted stream transport over UDP
    Quic,
    /// Cloud RPC and Apache Arrow Flight streaming
    GrpcFlight,
    /// High-performance shared physical memory / CXL pooling
    SharedMemory,
    /// Cloud Object Store range provider (S3 / R2 / GCS)
    HttpRange,
}

/// Location of a content-addressed chunk or macro-block across the cluster
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ChunkLocation {
    /// Resides in the local node's in-memory page cache (L1)
    LocalMemory,
    /// Resides on the local node's NVMe / block device (L2)
    LocalDisk { offset: u64, length: u32 },
    /// Resides on a remote peer node accessible via cluster fabric (L3)
    RemotePeer {
        node_id: u64,
        endpoint: String,
        transport: TransportType,
        latency_micros: u32,
    },
    /// Not present on any active cluster node
    NotFound,
}

/// Node descriptor in the distributed compute cluster
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClusterNode {
    pub node_id: u64,
    pub rack_id: u32,
    pub endpoint: String,
    pub transport: TransportType,
    pub is_healthy: bool,
}

/// Runtime cluster telemetry and cache hit statistics
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ClusterTelemetry {
    pub active_nodes: usize,
    pub total_cached_bytes: u64,
    pub local_cache_hits: u64,
    pub remote_transfers: u64,
    pub avg_latency_micros: u32,
}

/// Publication and replication report for newly committed macro-blocks
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockPublishReport {
    pub block_hash: [u8; 32],
    pub replicated_nodes: Vec<u64>,
    pub parity_nodes: Vec<u64>,
}

/// Pluggable provider interface for distributed chunk retrieval and cluster-wide deduplication.
pub trait DistributedChunkProvider: Send + Sync {
    /// Locate where a content-addressed chunk resides across the cluster
    fn locate_chunk(&self, chunk_id: &[u8; 32]) -> Result<ChunkLocation, VfsError>;

    /// Fetch macro-block bytes from a specific cluster node or peer
    fn fetch_block(
        &self,
        node_id: u64,
        block_hash: &[u8; 32],
        offset: u64,
        length: u32,
    ) -> Result<Vec<u8>, VfsError>;

    /// Publish a newly created macro-block and replicate parity shards to peers
    fn publish_block(
        &self,
        block_hash: &[u8; 32],
        block_data: &[u8],
        parity_shards: &[Vec<u8>],
    ) -> Result<BlockPublishReport, VfsError>;

    /// Return telemetry and cluster mesh health metrics
    fn cluster_telemetry(&self) -> Result<ClusterTelemetry, VfsError>;
}

/// In-memory cluster mesh provider for tests, local cluster emulation, and offline deployment
pub struct MockClusterMeshProvider {
    pub local_node_id: u64,
    nodes: RwLock<HashMap<u64, ClusterNode>>,
    // (node_id, block_hash) -> block_data
    store: RwLock<HashMap<(u64, [u8; 32]), Vec<u8>>>,
    // chunk_id -> ChunkLocation
    location_index: RwLock<HashMap<[u8; 32], ChunkLocation>>,
    telemetry: Mutex<ClusterTelemetry>,
}

impl MockClusterMeshProvider {
    pub fn new(local_node_id: u64) -> Self {
        let mut nodes = HashMap::new();
        nodes.insert(
            local_node_id,
            ClusterNode {
                node_id: local_node_id,
                rack_id: 1,
                endpoint: "shm://local".to_string(),
                transport: TransportType::SharedMemory,
                is_healthy: true,
            },
        );

        Self {
            local_node_id,
            nodes: RwLock::new(nodes),
            store: RwLock::new(HashMap::new()),
            location_index: RwLock::new(HashMap::new()),
            telemetry: Mutex::new(ClusterTelemetry {
                active_nodes: 1,
                ..Default::default()
            }),
        }
    }

    /// Register a peer node into the mock cluster topology
    pub fn register_peer(&self, node: ClusterNode) {
        let mut nodes = self.nodes.write().unwrap();
        nodes.insert(node.node_id, node);
        let mut telem = self.telemetry.lock().unwrap();
        telem.active_nodes = nodes.len();
    }

    /// Store a macro-block on a specific node and index its chunks
    pub fn store_peer_block(
        &self,
        node_id: u64,
        block_hash: [u8; 32],
        data: Vec<u8>,
        chunk_ids: &[[u8; 32]],
    ) {
        let len = data.len();
        {
            let mut store = self.store.write().unwrap();
            store.insert((node_id, block_hash), data);
        }

        let mut locs = self.location_index.write().unwrap();
        let loc = if node_id == self.local_node_id {
            ChunkLocation::LocalMemory
        } else {
            let nodes = self.nodes.read().unwrap();
            let peer = nodes.get(&node_id);
            let endpoint = peer
                .map(|p| p.endpoint.clone())
                .unwrap_or_else(|| "mock://peer".to_string());
            let transport = peer.map(|p| p.transport).unwrap_or(TransportType::RdmaRoce);
            ChunkLocation::RemotePeer {
                node_id,
                endpoint,
                transport,
                latency_micros: 25,
            }
        };

        for chunk_id in chunk_ids {
            locs.insert(*chunk_id, loc.clone());
        }

        let mut telem = self.telemetry.lock().unwrap();
        telem.total_cached_bytes += len as u64;
    }
}

impl DistributedChunkProvider for MockClusterMeshProvider {
    fn locate_chunk(&self, chunk_id: &[u8; 32]) -> Result<ChunkLocation, VfsError> {
        let locs = self.location_index.read().unwrap();
        Ok(locs
            .get(chunk_id)
            .cloned()
            .unwrap_or(ChunkLocation::NotFound))
    }

    fn fetch_block(
        &self,
        node_id: u64,
        block_hash: &[u8; 32],
        offset: u64,
        length: u32,
    ) -> Result<Vec<u8>, VfsError> {
        let store = self.store.read().unwrap();
        let block = store.get(&(node_id, *block_hash)).ok_or_else(|| {
            VfsError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "Block {:02x?} not found on node {}",
                    &block_hash[..4],
                    node_id
                ),
            ))
        })?;

        let off = offset as usize;
        let len = length as usize;
        if off + len > block.len() {
            return Err(VfsError::Format(format!(
                "Requested range {}..{} out of bounds for block of size {}",
                off,
                off + len,
                block.len()
            )));
        }

        let mut telem = self.telemetry.lock().unwrap();
        if node_id == self.local_node_id {
            telem.local_cache_hits += 1;
        } else {
            telem.remote_transfers += 1;
        }

        Ok(block[off..off + len].to_vec())
    }

    fn publish_block(
        &self,
        block_hash: &[u8; 32],
        block_data: &[u8],
        parity_shards: &[Vec<u8>],
    ) -> Result<BlockPublishReport, VfsError> {
        let nodes = self.nodes.read().unwrap();
        let mut peer_ids: Vec<u64> = nodes.keys().copied().collect();
        peer_ids.sort();

        // Store primary replica locally
        {
            let mut store = self.store.write().unwrap();
            store.insert((self.local_node_id, *block_hash), block_data.to_vec());
        }

        let replicated_nodes = vec![self.local_node_id];
        let mut parity_nodes = Vec::new();

        // Striping parity across remaining nodes
        for (i, shard) in parity_shards.iter().enumerate() {
            if let Some(&peer_id) = peer_ids.get((i + 1) % peer_ids.len()) {
                let mut store = self.store.write().unwrap();
                // Synthesize parity block hash
                let mut parity_hash = *block_hash;
                parity_hash[0] ^= (i + 1) as u8;
                store.insert((peer_id, parity_hash), shard.clone());
                parity_nodes.push(peer_id);
            }
        }

        let mut telem = self.telemetry.lock().unwrap();
        telem.total_cached_bytes += block_data.len() as u64;

        Ok(BlockPublishReport {
            block_hash: *block_hash,
            replicated_nodes,
            parity_nodes,
        })
    }

    fn cluster_telemetry(&self) -> Result<ClusterTelemetry, VfsError> {
        let telem = self.telemetry.lock().unwrap();
        Ok(telem.clone())
    }
}

/// Multi-tiered VFS block cache that coordinates between local RAM (L1)
/// and the distributed cluster mesh (L2/L3).
pub struct TieredVfsBlockCache {
    local_cache: Mutex<crate::VfsBlockCache>,
    distributed_provider: Option<Arc<dyn DistributedChunkProvider>>,
    // synthetic ino to block_hash mapping
    hash_to_ino: RwLock<HashMap<[u8; 32], u64>>,
    next_synthetic_ino: Mutex<u64>,
}

impl TieredVfsBlockCache {
    pub fn new(
        local_capacity_bytes: usize,
        provider: Option<Arc<dyn DistributedChunkProvider>>,
    ) -> Self {
        Self {
            local_cache: Mutex::new(crate::VfsBlockCache::new(local_capacity_bytes)),
            distributed_provider: provider,
            hash_to_ino: RwLock::new(HashMap::new()),
            next_synthetic_ino: Mutex::new(100_000),
        }
    }

    /// Retrieve a block from L1 local RAM cache, or fetch it on demand from L2/L3 cluster peers
    pub fn get_or_fetch(
        &self,
        block_hash: &[u8; 32],
        node_id: u64,
        offset: u64,
        length: u32,
    ) -> Result<Arc<Vec<u8>>, VfsError> {
        let ino = self.get_or_create_synthetic_ino(block_hash);

        // Tier 1: Local RAM cache check
        {
            let mut cache = self.local_cache.lock().unwrap();
            if let Some(cached) = cache.get(ino) {
                return Ok(cached);
            }
        }

        // Tier 2/3: Distributed peer fetch
        if let Some(ref provider) = self.distributed_provider {
            let remote_data = provider.fetch_block(node_id, block_hash, offset, length)?;
            let mut cache = self.local_cache.lock().unwrap();
            let arc = cache.insert(ino, remote_data);
            return Ok(arc);
        }

        Err(VfsError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Block not found in local cache and no distributed provider is configured",
        )))
    }

    fn get_or_create_synthetic_ino(&self, block_hash: &[u8; 32]) -> u64 {
        {
            let map = self.hash_to_ino.read().unwrap();
            if let Some(&ino) = map.get(block_hash) {
                return ino;
            }
        }
        let mut map = self.hash_to_ino.write().unwrap();
        if let Some(&ino) = map.get(block_hash) {
            return ino;
        }
        let mut next = self.next_synthetic_ino.lock().unwrap();
        let ino = *next;
        *next += 1;
        map.insert(*block_hash, ino);
        ino
    }
}

pub const SWARM_MAGIC: &[u8; 4] = b"URUS"; // URU Swarm Protocol v1

/// P2P Cluster Swarm Protocol Message for inter-node communication
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SwarmMessage {
    Ping {
        sender_node_id: u64,
    },
    Pong {
        responder_node_id: u64,
        is_healthy: bool,
    },
    LocateChunk {
        chunk_id: [u8; 32],
    },
    ChunkLocationReport {
        chunk_id: [u8; 32],
        location: ChunkLocation,
    },
    FetchBlockRequest {
        block_hash: [u8; 32],
        offset: u64,
        length: u32,
    },
    FetchBlockResponse {
        block_hash: [u8; 32],
        data: Vec<u8>,
    },
}

/// Serializer and validator for P2P Swarm wire frames
pub struct SwarmPacketCodec;

impl SwarmPacketCodec {
    /// Encodes a SwarmMessage into a framed byte packet:
    /// [MAGIC: 4B][PAYLOAD_LEN: 4B LE][JSON_PAYLOAD][CRC32: 4B LE]
    pub fn encode_packet(msg: &SwarmMessage) -> Result<Vec<u8>, VfsError> {
        let payload = serde_json::to_vec(msg)
            .map_err(|e| VfsError::Format(format!("Swarm serialization failure: {}", e)))?;
        let len = payload.len() as u32;

        let mut out = Vec::with_capacity(4 + 4 + payload.len() + 4);
        out.extend_from_slice(SWARM_MAGIC);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&payload);

        let mut hasher = blake3::Hasher::new();
        hasher.update(&payload);
        let checksum = u32::from_le_bytes(hasher.finalize().as_bytes()[0..4].try_into().unwrap());
        out.extend_from_slice(&checksum.to_le_bytes());

        Ok(out)
    }

    /// Decodes a framed byte packet back into a SwarmMessage
    pub fn decode_packet(bytes: &[u8]) -> Result<SwarmMessage, VfsError> {
        if bytes.len() < 12 || &bytes[0..4] != SWARM_MAGIC {
            return Err(VfsError::Format("Invalid Swarm packet magic".into()));
        }

        let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        if bytes.len() < 8 + len + 4 {
            return Err(VfsError::Format("Truncated Swarm packet".into()));
        }

        let payload = &bytes[8..8 + len];
        let expected_crc = u32::from_le_bytes(bytes[8 + len..8 + len + 4].try_into().unwrap());

        let mut hasher = blake3::Hasher::new();
        hasher.update(payload);
        let actual_crc = u32::from_le_bytes(hasher.finalize().as_bytes()[0..4].try_into().unwrap());

        if expected_crc != actual_crc {
            return Err(VfsError::Format("Swarm packet checksum mismatch".into()));
        }

        serde_json::from_slice(payload)
            .map_err(|e| VfsError::Format(format!("Swarm deserialization failure: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_cluster_mesh_provider_locate_and_fetch() {
        let provider = MockClusterMeshProvider::new(1);
        provider.register_peer(ClusterNode {
            node_id: 2,
            rack_id: 1,
            endpoint: "rdma://10.0.1.2:9000".to_string(),
            transport: TransportType::RdmaRoce,
            is_healthy: true,
        });

        let block_hash = [0xabu8; 32];
        let chunk1_hash = [0x01u8; 32];
        let chunk2_hash = [0x02u8; 32];
        let payload = b"Distributed computing block for URU/ZUR cluster mesh".to_vec();

        provider.store_peer_block(2, block_hash, payload.clone(), &[chunk1_hash, chunk2_hash]);

        // 1. Locate chunk
        let loc = provider.locate_chunk(&chunk1_hash).unwrap();
        match loc {
            ChunkLocation::RemotePeer {
                node_id,
                endpoint,
                transport,
                ..
            } => {
                assert_eq!(node_id, 2);
                assert_eq!(endpoint, "rdma://10.0.1.2:9000");
                assert_eq!(transport, TransportType::RdmaRoce);
            }
            _ => panic!("Expected RemotePeer location"),
        }

        // 2. Fetch block slice
        let fetched = provider
            .fetch_block(2, &block_hash, 0, payload.len() as u32)
            .unwrap();
        assert_eq!(fetched, payload);

        // 3. Telemetry
        let telem = provider.cluster_telemetry().unwrap();
        assert_eq!(telem.active_nodes, 2);
        assert_eq!(telem.remote_transfers, 1);
        assert_eq!(telem.local_cache_hits, 0);
    }

    #[test]
    fn test_mock_cluster_mesh_publish_block() {
        let provider = MockClusterMeshProvider::new(10);
        provider.register_peer(ClusterNode {
            node_id: 20,
            rack_id: 2,
            endpoint: "quic://node20.internal:9000".to_string(),
            transport: TransportType::Quic,
            is_healthy: true,
        });

        let block_hash = [0x42u8; 32];
        let block_data = b"Master chunk data replicated across nodes".to_vec();
        let parity_shard = vec![0xffu8; 32];

        let report = provider
            .publish_block(&block_hash, &block_data, &[parity_shard])
            .unwrap();

        assert_eq!(report.block_hash, block_hash);
        assert!(report.replicated_nodes.contains(&10));
        assert!(report.parity_nodes.contains(&20));
    }

    #[test]
    fn test_tiered_vfs_block_cache_roundtrip() {
        let provider = Arc::new(MockClusterMeshProvider::new(1));
        provider.register_peer(ClusterNode {
            node_id: 5,
            rack_id: 1,
            endpoint: "shm://node5".to_string(),
            transport: TransportType::SharedMemory,
            is_healthy: true,
        });

        let block_hash = [0x77u8; 32];
        let payload = b"Ultra-low latency RDMA block payload".to_vec();
        provider.store_peer_block(5, block_hash, payload.clone(), &[]);

        let tiered_cache = TieredVfsBlockCache::new(4 * 1024 * 1024, Some(provider.clone()));

        // First read: miss in L1, fetch from L3 cluster provider
        let data1 = tiered_cache
            .get_or_fetch(&block_hash, 5, 0, payload.len() as u32)
            .unwrap();
        assert_eq!(&*data1, &payload);

        let telem1 = provider.cluster_telemetry().unwrap();
        assert_eq!(telem1.remote_transfers, 1);

        // Second read: hit in L1 local RAM cache (zero network calls)
        let data2 = tiered_cache
            .get_or_fetch(&block_hash, 5, 0, payload.len() as u32)
            .unwrap();
        assert_eq!(&*data2, &payload);

        let telem2 = provider.cluster_telemetry().unwrap();
        // remote_transfers remains 1 because second read was a local L1 hit!
        assert_eq!(telem2.remote_transfers, 1);
    }

    #[test]
    fn test_chunk_location_not_found() {
        let provider = MockClusterMeshProvider::new(1);
        let unknown_chunk = [0x99u8; 32];
        let loc = provider.locate_chunk(&unknown_chunk).unwrap();
        assert_eq!(loc, ChunkLocation::NotFound);
    }

    #[test]
    fn test_swarm_packet_codec_roundtrip() {
        let msg = SwarmMessage::LocateChunk {
            chunk_id: [0x55u8; 32],
        };

        let packet = SwarmPacketCodec::encode_packet(&msg).expect("encode packet");
        assert!(packet.starts_with(SWARM_MAGIC));

        let decoded = SwarmPacketCodec::decode_packet(&packet).expect("decode packet");
        assert_eq!(decoded, msg);

        // Tamper with checksum
        let mut tampered = packet.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(SwarmPacketCodec::decode_packet(&tampered).is_err());
    }
}
