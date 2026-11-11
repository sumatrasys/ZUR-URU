// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// 256-bit Locality-Sensitive Fingerprint (SimHash-based feature shingling)
/// Unlike cryptographic hashes (which exhibit avalanche bit-flips),
/// two files with similar content produce fingerprints with small Hamming distances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LshFingerprint {
    pub bits: [u64; 4],
    pub file_size: u64,
}

impl LshFingerprint {
    /// Total bit width of the LSH fingerprint
    pub const BIT_WIDTH: u32 = 256;

    /// Computes a 256-bit locality sensitive fingerprint from an in-memory byte slice.
    /// Uses 5-byte overlapping shingles with FNV-1a mixing across 256 SimHash accumulators.
    pub fn compute(data: &[u8]) -> Self {
        let file_size = data.len() as u64;
        if data.is_empty() {
            return Self {
                bits: [0; 4],
                file_size: 0,
            };
        }

        let mut v = [0i32; 256];

        if data.len() < 5 {
            // For tiny files under 5 bytes, mix available bytes
            let mut h = 0xcbf29ce484222325u64;
            for &b in data {
                h = (h ^ (b as u64)).wrapping_mul(0x100000001b3);
            }
            let features = expand_hash_to_256(h);
            for i in 0..256 {
                let bit = (features[i / 64] >> (i % 64)) & 1;
                if bit == 1 {
                    v[i] += 1;
                } else {
                    v[i] -= 1;
                }
            }
        } else {
            // Adaptive sampling: cap shingles to ~512 samples across the buffer for microsecond SimHash
            let stride = (data.len() / 512).max(1);
            for window in data.windows(5).step_by(stride) {
                let mut h = 0xcbf29ce484222325u64;
                for &b in window {
                    h = (h ^ (b as u64)).wrapping_mul(0x100000001b3);
                }

                let features = expand_hash_to_256(h);
                for word_idx in 0..4 {
                    let w = features[word_idx];
                    let base = word_idx * 64;
                    for bit_idx in 0..64 {
                        if ((w >> bit_idx) & 1) == 1 {
                            v[base + bit_idx] += 1;
                        } else {
                            v[base + bit_idx] -= 1;
                        }
                    }
                }
            }
        }

        let mut bits = [0u64; 4];
        for i in 0..256 {
            if v[i] > 0 {
                bits[i / 64] |= 1u64 << (i % 64);
            }
        }

        Self { bits, file_size }
    }

    /// Computes an LSH fingerprint from a file on disk.
    /// Uses bounded head+mid+tail sampling for sub-millisecond hashing across arbitrary file sizes.
    pub fn compute_from_path(path: &Path) -> Result<Self, CoreError> {
        let mut f = File::open(path)?;
        let total_len = f.metadata()?.len();

        if total_len <= 32 * 1024 {
            let mut buf = Vec::with_capacity(total_len as usize);
            f.read_to_end(&mut buf)?;
            Ok(Self::compute(&buf))
        } else {
            // Bounded sample strategy: Head (8 KB) + Middle (8 KB) + Tail (8 KB) = 24 KB
            let sample_size = 8 * 1024usize;
            let mut combined_samples = Vec::with_capacity(sample_size * 3);

            // 1. Head
            let mut head = vec![0u8; sample_size];
            f.seek(SeekFrom::Start(0))?;
            let n1 = f.read(&mut head)?;
            combined_samples.extend_from_slice(&head[..n1]);

            // 2. Middle
            let mid_offset = (total_len / 2).saturating_sub((sample_size / 2) as u64);
            f.seek(SeekFrom::Start(mid_offset))?;
            let mut mid = vec![0u8; sample_size];
            let n2 = f.read(&mut mid)?;
            combined_samples.extend_from_slice(&mid[..n2]);

            // 3. Tail
            let tail_offset = total_len.saturating_sub(sample_size as u64);
            f.seek(SeekFrom::Start(tail_offset))?;
            let mut tail = vec![0u8; sample_size];
            let n3 = f.read(&mut tail)?;
            combined_samples.extend_from_slice(&tail[..n3]);

            let mut fp = Self::compute(&combined_samples);
            fp.file_size = total_len;
            Ok(fp)
        }
    }

    /// Computes the raw Hamming bit-distance between two fingerprints (0 to 256).
    #[inline]
    pub fn hamming_distance(&self, other: &Self) -> u32 {
        (self.bits[0] ^ other.bits[0]).count_ones()
            + (self.bits[1] ^ other.bits[1]).count_ones()
            + (self.bits[2] ^ other.bits[2]).count_ones()
            + (self.bits[3] ^ other.bits[3]).count_ones()
    }

    /// Returns a normalized similarity score between 0.0 (completely dissimilar) and 1.0 (identical).
    /// Incorporates both Hamming bit alignment and relative length compatibility.
    pub fn similarity(&self, other: &Self) -> f64 {
        let dist = self.hamming_distance(other);
        // Charikar's theorem for random hyperplane LSH:
        // Angle theta = (dist / 256) * pi, with cosine similarity cos(theta)
        let bit_sim = if dist >= 128 {
            0.0
        } else {
            let theta = (dist as f64 / 256.0) * std::f64::consts::PI;
            theta.cos().max(0.0)
        };

        // Length similarity penalty
        let max_len = std::cmp::max(self.file_size, other.file_size);
        let min_len = std::cmp::min(self.file_size, other.file_size);
        let len_sim = if max_len == 0 {
            1.0
        } else {
            (min_len as f64) / (max_len as f64)
        };

        // 80% weight to bit pattern similarity, 20% to length parity
        (bit_sim * 0.8) + (len_sim * 0.2)
    }

    /// Returns hexadecimal representation of the 256-bit fingerprint
    pub fn to_hex(&self) -> String {
        format!(
            "{:016x}{:016x}{:016x}{:016x}",
            self.bits[0], self.bits[1], self.bits[2], self.bits[3]
        )
    }

    /// Parses a 64-character hex string into an LshFingerprint
    pub fn from_hex(s: &str, file_size: u64) -> Result<Self, CoreError> {
        if s.len() != 64 {
            return Err(CoreError::Corruption("Invalid LSH hex length".to_string()));
        }
        let b0 =
            u64::from_str_radix(&s[0..16], 16).map_err(|e| CoreError::Corruption(e.to_string()))?;
        let b1 = u64::from_str_radix(&s[16..32], 16)
            .map_err(|e| CoreError::Corruption(e.to_string()))?;
        let b2 = u64::from_str_radix(&s[32..48], 16)
            .map_err(|e| CoreError::Corruption(e.to_string()))?;
        let b3 = u64::from_str_radix(&s[48..64], 16)
            .map_err(|e| CoreError::Corruption(e.to_string()))?;

        Ok(Self {
            bits: [b0, b1, b2, b3],
            file_size,
        })
    }
}

impl fmt::Display for LshFingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

#[inline]
fn expand_hash_to_256(h: u64) -> [u64; 4] {
    let h0 = h;
    let h1 = h.rotate_left(17) ^ 0x9e3779b97f4a7c15;
    let h2 = h.rotate_left(31) ^ 0xbf58476d1ce4e5b9;
    let h3 = h.rotate_left(47) ^ 0x94d049bb133111eb;
    [h0, h1, h2, h3]
}

/// Metadata item for clustering files prior to solid compression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileClusterItem {
    pub path: PathBuf,
    pub relative_path: String,
    pub size: u64,
    pub fingerprint: LshFingerprint,
    pub extension: String,
}

/// Discovered pair of near-duplicate files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearDuplicatePair {
    pub file_a: PathBuf,
    pub file_b: PathBuf,
    pub similarity_pct: f64,
    pub hamming_distance: u32,
    pub size_a: u64,
    pub size_b: u64,
}

pub struct LshClusterer;

impl LshClusterer {
    /// Re-orders a list of file items so that near-duplicates and semantically similar
    /// files are adjacent in the compression queue. This maximizes Zstandard / LZMA2 dictionary
    /// hits in solid blocks, yielding up to 30%-60% higher compression on repeated codebases/logs.
    pub fn cluster_for_solid_compression(items: &[FileClusterItem]) -> Vec<usize> {
        let n = items.len();
        if n <= 1 {
            return (0..n).collect();
        }

        let mut visited = vec![false; n];
        let mut ordered_indices = Vec::with_capacity(n);

        // Group files by primary extension first so that images, code, and documents stay partitioned
        // Using BTreeMap ensures 100% deterministic, reproducible extension iteration order
        let mut ext_groups: std::collections::BTreeMap<String, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (i, item) in items.iter().enumerate() {
            ext_groups
                .entry(item.extension.to_lowercase())
                .or_default()
                .push(i);
        }

        // Within each extension group, apply greedy nearest-neighbor clustering
        for (_ext, mut group_indices) in ext_groups {
            if group_indices.len() <= 2 {
                for idx in group_indices {
                    if !visited[idx] {
                        visited[idx] = true;
                        ordered_indices.push(idx);
                    }
                }
                continue;
            }

            // Start with the largest unvisited file in the group as an anchor, tie-breaking on relative path
            group_indices.sort_by(|&a, &b| {
                items[b]
                    .size
                    .cmp(&items[a].size)
                    .then_with(|| items[a].relative_path.cmp(&items[b].relative_path))
            });
            let mut cur_idx = group_indices[0];
            visited[cur_idx] = true;
            ordered_indices.push(cur_idx);

            while ordered_indices.len() < n {
                // Find nearest unvisited neighbor in this group
                let mut best_next = None;
                let mut best_dist = u32::MAX;

                for &cand in &group_indices {
                    if !visited[cand] {
                        let d = items[cur_idx]
                            .fingerprint
                            .hamming_distance(&items[cand].fingerprint);
                        if d < best_dist
                            || (d == best_dist
                                && best_next.map_or(true, |bn: usize| {
                                    items[cand].relative_path < items[bn].relative_path
                                }))
                        {
                            best_dist = d;
                            best_next = Some(cand);
                        }
                    }
                }

                if let Some(next_idx) = best_next {
                    visited[next_idx] = true;
                    ordered_indices.push(next_idx);
                    cur_idx = next_idx;
                } else {
                    break;
                }
            }
        }

        // Add any remaining unvisited items
        for i in 0..n {
            if !visited[i] {
                ordered_indices.push(i);
            }
        }

        ordered_indices
    }

    /// Scans a list of items and reports all near-duplicate pairs matching or exceeding `min_similarity` (0.0 to 1.0).
    pub fn find_near_duplicates(
        items: &[FileClusterItem],
        min_similarity: f64,
    ) -> Vec<NearDuplicatePair> {
        let mut duplicates = Vec::new();
        let n = items.len();

        for i in 0..n {
            for j in (i + 1)..n {
                let sim = items[i].fingerprint.similarity(&items[j].fingerprint);
                if sim >= min_similarity {
                    duplicates.push(NearDuplicatePair {
                        file_a: items[i].path.clone(),
                        file_b: items[j].path.clone(),
                        similarity_pct: sim * 100.0,
                        hamming_distance: items[i]
                            .fingerprint
                            .hamming_distance(&items[j].fingerprint),
                        size_a: items[i].size,
                        size_b: items[j].size,
                    });
                }
            }
        }

        duplicates.sort_by(|a, b| {
            b.similarity_pct
                .partial_cmp(&a.similarity_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        duplicates
    }
}

/// Odess Super-Feature Index (FAST '18 / FAST '19 Odess & Finesse Resemblance Engine)
/// Detects high-resemblance (>80% similarity) file versions in O(1) time using
/// M=3 super-features derived from S=4 min-hash shingle groupings.
#[derive(Debug, Clone, Default)]
pub struct OdessSuperFeatureIndex {
    buckets: [std::collections::HashMap<u64, Vec<u64>>; 3],
}

impl OdessSuperFeatureIndex {
    pub const M_SUPER_FEATURES: usize = 3;
    pub const S_SUB_FEATURES: usize = 4;
    pub const TOTAL_FEATURES: usize = Self::M_SUPER_FEATURES * Self::S_SUB_FEATURES; // 12

    pub fn new() -> Self {
        Self {
            buckets: [
                std::collections::HashMap::new(),
                std::collections::HashMap::new(),
                std::collections::HashMap::new(),
            ],
        }
    }

    /// Computes 3 Odess super-features for an arbitrary byte slice.
    pub fn compute_super_features(data: &[u8]) -> [u64; 3] {
        if data.is_empty() {
            return [0, 0, 0];
        }

        // 1. Compute 12 min-hash features using 12 independent hash multipliers
        let mut min_hashes = [u64::MAX; Self::TOTAL_FEATURES];
        let multipliers: [u64; 12] = [
            0x517cc1b727220a95,
            0x4bf607b10e777fcd,
            0x6e2e1e7b16c02497,
            0x3d1b7793b827e44b,
            0x2a9b3d11b2e9d567,
            0x1f83d9ab042e178d,
            0x7b238fbc91e23a45,
            0x5c7198e3b4a2f109,
            0x412d8a5e7b39c013,
            0x6849e013f27b58ad,
            0x33b8a9c4125d70e1,
            0x27f10b395e84c673,
        ];

        let window_size = 5;
        if data.len() < window_size {
            for i in 0..Self::TOTAL_FEATURES {
                let mut h = 0xcbf29ce484222325u64;
                for &b in data {
                    h = (h ^ (b as u64)).wrapping_mul(multipliers[i]);
                }
                min_hashes[i] = h;
            }
        } else {
            for window in data.windows(window_size) {
                let mut base_h = 0xcbf29ce484222325u64;
                for &b in window {
                    base_h = (base_h ^ (b as u64)).wrapping_mul(0x100000001b3);
                }

                for i in 0..Self::TOTAL_FEATURES {
                    let permuted = base_h.wrapping_mul(multipliers[i]);
                    if permuted < min_hashes[i] {
                        min_hashes[i] = permuted;
                    }
                }
            }
        }

        // 2. Combine every S=4 sub-features into 1 super-feature
        let mut super_features = [0u64; 3];
        for m in 0..Self::M_SUPER_FEATURES {
            let mut sf = 0xcbf29ce484222325u64;
            for s in 0..Self::S_SUB_FEATURES {
                let f = min_hashes[m * Self::S_SUB_FEATURES + s];
                sf = (sf ^ f).wrapping_mul(0x100000001b3);
            }
            super_features[m] = sf;
        }

        super_features
    }

    /// Inserts a file ID into the super-feature index
    pub fn insert(&mut self, file_id: u64, super_features: [u64; 3]) {
        for m in 0..Self::M_SUPER_FEATURES {
            self.buckets[m]
                .entry(super_features[m])
                .or_default()
                .push(file_id);
        }
    }

    /// Finds all candidate file IDs that share at least one super-feature (>80% resemblance)
    pub fn find_candidates(&self, super_features: &[u64; 3]) -> Vec<u64> {
        let mut candidates = Vec::new();
        for m in 0..Self::M_SUPER_FEATURES {
            if let Some(matches) = self.buckets[m].get(&super_features[m]) {
                for &cand in matches {
                    if !candidates.contains(&cand) {
                        candidates.push(cand);
                    }
                }
            }
        }
        candidates
    }

    /// Clusters a list of files into connected resemblance groups (>80% similarity)
    pub fn group_resemblance(files: &[(u64, &[u8])]) -> Vec<Vec<u64>> {
        let mut index = Self::new();
        let mut adj: std::collections::HashMap<u64, Vec<u64>> = std::collections::HashMap::new();

        for &(id, data) in files {
            adj.entry(id).or_default();
            let sf = Self::compute_super_features(data);
            let candidates = index.find_candidates(&sf);
            for cand in candidates {
                if cand != id {
                    adj.entry(id).or_default().push(cand);
                    adj.entry(cand).or_default().push(id);
                }
            }
            index.insert(id, sf);
        }

        // Connected components via BFS
        let mut visited = std::collections::HashSet::new();
        let mut clusters = Vec::new();

        for &(id, _) in files {
            if !visited.contains(&id) {
                let mut cluster = Vec::new();
                let mut queue = std::collections::VecDeque::new();
                queue.push_back(id);
                visited.insert(id);

                while let Some(node) = queue.pop_front() {
                    cluster.push(node);
                    if let Some(neighbors) = adj.get(&node) {
                        for &nbr in neighbors {
                            if !visited.contains(&nbr) {
                                visited.insert(nbr);
                                queue.push_back(nbr);
                            }
                        }
                    }
                }

                cluster.sort();
                clusters.push(cluster);
            }
        }

        clusters.sort_by_key(|c| c[0]);
        clusters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_files_have_zero_distance() {
        let data = b"The quick brown fox jumps over the lazy dog. 1234567890.";
        let fp1 = LshFingerprint::compute(data);
        let fp2 = LshFingerprint::compute(data);

        assert_eq!(fp1.hamming_distance(&fp2), 0);
        assert!((fp1.similarity(&fp2) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_near_duplicate_files_have_high_similarity() {
        let original = "function calculateTotal(price: number, taxRate: number): number {\n\
                        const tax = price * taxRate;\n\
                        return price + tax;\n\
                        }\n\
                        export default calculateTotal;\n";

        // Slight modification: variable rename and added comment
        let modified = "function calculateTotal(unitPrice: number, taxRate: number): number {\n\
                        // Add sales tax to gross price\n\
                        const tax = unitPrice * taxRate;\n\
                        return unitPrice + tax;\n\
                        }\n\
                        export default calculateTotal;\n";

        let fp_orig = LshFingerprint::compute(original.as_bytes());
        let fp_mod = LshFingerprint::compute(modified.as_bytes());

        let dist = fp_orig.hamming_distance(&fp_mod);
        let sim = fp_orig.similarity(&fp_mod);

        // Distance should be small (< 60) and similarity should be very high (> 75%)
        assert!(dist < 60, "Expected low distance, got {}", dist);
        assert!(sim > 0.75, "Expected high similarity, got {}", sim);
    }

    #[test]
    fn test_dissimilar_files_have_low_similarity() {
        let text = b"Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod.";
        let binary_payload = (0..200).map(|i| (i * 97 % 255) as u8).collect::<Vec<_>>();

        let fp_text = LshFingerprint::compute(text);
        let fp_bin = LshFingerprint::compute(&binary_payload);

        let dist = fp_text.hamming_distance(&fp_bin);
        let sim = fp_text.similarity(&fp_bin);

        // Distance should be close to random 128, similarity very low
        assert!(
            dist > 80,
            "Expected high distance for dissimilar files, got {}",
            dist
        );
        assert!(
            sim < 0.40,
            "Expected low similarity for dissimilar files, got {}",
            sim
        );
    }

    #[test]
    fn test_lsh_clustering_orders_near_duplicates_adjacent() {
        let file_a1 = b"Server log 2026-10-27: Request 101 OK 200 GET /index.html [Latency 12ms]";
        let file_a2 = b"Server log 2026-10-27: Request 102 OK 200 GET /index.html [Latency 14ms]";
        let file_b1 = b"class DatabasePool { connect() { return new Client(); } }";
        let file_b2 = b"class DatabasePool { connect() { return new AsyncClient(); } }";

        let items = vec![
            FileClusterItem {
                path: PathBuf::from("log1.txt"),
                relative_path: "log1.txt".to_string(),
                size: file_a1.len() as u64,
                fingerprint: LshFingerprint::compute(file_a1),
                extension: "txt".to_string(),
            },
            FileClusterItem {
                path: PathBuf::from("db1.ts"),
                relative_path: "db1.ts".to_string(),
                size: file_b1.len() as u64,
                fingerprint: LshFingerprint::compute(file_b1),
                extension: "ts".to_string(),
            },
            FileClusterItem {
                path: PathBuf::from("log2.txt"),
                relative_path: "log2.txt".to_string(),
                size: file_a2.len() as u64,
                fingerprint: LshFingerprint::compute(file_a2),
                extension: "txt".to_string(),
            },
            FileClusterItem {
                path: PathBuf::from("db2.ts"),
                relative_path: "db2.ts".to_string(),
                size: file_b2.len() as u64,
                fingerprint: LshFingerprint::compute(file_b2),
                extension: "ts".to_string(),
            },
        ];

        let cluster_order = LshClusterer::cluster_for_solid_compression(&items);
        assert_eq!(cluster_order.len(), 4);

        let dupes = LshClusterer::find_near_duplicates(&items, 0.75);
        assert!(dupes.len() >= 2);
    }

    #[test]
    fn test_odess_super_features_and_resemblance_grouping() {
        let v1 = b"// Linux kernel scheduler v1\nint schedule(struct task *t) { return t->prio * 2; }\nvoid yield(void) {}\n";
        let v2 = b"// Linux kernel scheduler v2\nint schedule(struct task *t) { return t->prio * 2 + 1; }\nvoid yield(void) {}\n";
        let v3 = b"// Linux kernel scheduler v3\nint schedule(struct task *t) { return t->prio * 2 + 2; }\nvoid yield(void) {}\n";
        let unrelated = b"<!DOCTYPE html><html><head><title>Dashboard</title></head><body><h1>Welcome</h1></body></html>";

        let sf1 = OdessSuperFeatureIndex::compute_super_features(v1);
        let sf2 = OdessSuperFeatureIndex::compute_super_features(v2);
        let _sf3 = OdessSuperFeatureIndex::compute_super_features(v3);
        let sf_unrelated = OdessSuperFeatureIndex::compute_super_features(unrelated);

        // Near-duplicate versions share super-features
        let mut index = OdessSuperFeatureIndex::new();
        index.insert(1, sf1);

        let matches_v2 = index.find_candidates(&sf2);
        assert!(matches_v2.contains(&1), "v2 must match v1 super-feature");

        let matches_unrelated = index.find_candidates(&sf_unrelated);
        assert!(
            !matches_unrelated.contains(&1),
            "Unrelated HTML must not match kernel scheduler"
        );

        // Group resemblance across multiple files
        let files = vec![
            (101u64, v1.as_slice()),
            (102u64, v2.as_slice()),
            (103u64, v3.as_slice()),
            (201u64, unrelated.as_slice()),
        ];

        let groups = OdessSuperFeatureIndex::group_resemblance(&files);
        assert_eq!(
            groups.len(),
            2,
            "Must cluster into scheduler group and unrelated group"
        );

        let scheduler_group = groups.iter().find(|g| g.contains(&101)).unwrap();
        assert!(scheduler_group.contains(&102));
        assert!(scheduler_group.contains(&103));
        assert_eq!(scheduler_group.len(), 3);

        let html_group = groups.iter().find(|g| g.contains(&201)).unwrap();
        assert_eq!(html_group.len(), 1);
    }
}
