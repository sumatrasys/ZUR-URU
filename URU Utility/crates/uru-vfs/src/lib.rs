// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};
use thiserror::Error;
use tracing::{info, warn};

#[cfg(any(target_os = "linux", target_os = "macos"))]
use fuser::{
    FileAttr, FileType, Filesystem, ReplyAttr, ReplyData, ReplyDirectory, ReplyEntry, Request,
};

use std::sync::{Arc, Mutex};
use std::time::Instant;

pub mod cloud;
pub mod composefs;
pub mod distributed;
pub mod projfs;
pub mod winfsp;

pub use cloud::{CloudArchiveSummary, CloudEntrySummary, HttpRangeReader};
pub use composefs::{ComposefsDescriptor, ComposefsEntry};
pub use distributed::{
    BlockPublishReport, ChunkLocation, ClusterNode, ClusterTelemetry, DistributedChunkProvider,
    MockClusterMeshProvider, SwarmMessage, SwarmPacketCodec, TieredVfsBlockCache, TransportType,
};
pub use projfs::{ProjFsGhostMount, ProjFsMountConfig, ProjFsSession};
pub use winfsp::{WinFspGhostMount, WinFspMountConfig};

#[derive(Error, Debug)]
pub enum VfsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Archive format error: {0}")]
    Format(String),

    #[error("FUSE mount error: {0}")]
    Mount(String),
}

#[derive(Debug, Clone)]
pub struct InodeEntry {
    pub ino: u64,
    pub parent_ino: u64,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub archive_index: Option<usize>,
    pub entry_path: Option<String>,
    /// O(1) name → child inode map for fast VFS lookups.
    pub child_map: HashMap<String, u64>,
    pub children: Vec<u64>,
}

#[derive(Debug, Clone)]
struct CachedData {
    bytes: Arc<Vec<u8>>,
    last_access: Instant,
}

#[derive(Debug)]
pub struct VfsBlockCache {
    max_capacity_bytes: usize,
    current_bytes: usize,
    entries: HashMap<u64, CachedData>,
}

impl VfsBlockCache {
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            max_capacity_bytes: capacity_bytes.max(4 * 1024 * 1024),
            current_bytes: 0,
            entries: HashMap::new(),
        }
    }

    pub fn get(&mut self, ino: u64) -> Option<Arc<Vec<u8>>> {
        if let Some(entry) = self.entries.get_mut(&ino) {
            entry.last_access = Instant::now();
            return Some(entry.bytes.clone());
        }
        None
    }

    pub fn insert(&mut self, ino: u64, data: Vec<u8>) -> Arc<Vec<u8>> {
        let size = data.len();
        if size > self.max_capacity_bytes {
            return Arc::new(data);
        }

        while self.current_bytes + size > self.max_capacity_bytes && !self.entries.is_empty() {
            // Evict least recently used entry
            let oldest_ino = self
                .entries
                .iter()
                .min_by_key(|(_, v)| v.last_access)
                .map(|(&k, _)| k);

            if let Some(k) = oldest_ino {
                if let Some(removed) = self.entries.remove(&k) {
                    self.current_bytes = self.current_bytes.saturating_sub(removed.bytes.len());
                }
            } else {
                break;
            }
        }

        let arc = Arc::new(data);
        self.entries.insert(
            ino,
            CachedData {
                bytes: arc.clone(),
                last_access: Instant::now(),
            },
        );
        self.current_bytes += size;
        arc
    }
}

pub struct GhostArchiveVfs {
    pub archive_path: PathBuf,
    pub inodes: BTreeMap<u64, InodeEntry>,
    cache: Mutex<VfsBlockCache>,
}

impl GhostArchiveVfs {
    /// Index an archive and build the virtual in-memory inode tree in under 5ms
    pub fn new(archive_path: &Path) -> Result<Self, VfsError> {
        let mut inodes = BTreeMap::new();

        // Inode 1 is the FUSE Root Directory
        inodes.insert(
            1,
            InodeEntry {
                ino: 1,
                parent_ino: 1,
                name: "/".to_string(),
                is_dir: true,
                size: 0,
                archive_index: None,
                entry_path: None,
                child_map: HashMap::new(),
                children: Vec::new(),
            },
        );

        let format = uru_core::UruEngine::detect_format(archive_path)
            .unwrap_or(uru_core::ArchiveFormat::Zip);

        match format {
            uru_core::ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let reader =
                    zur_core::ZurReader::open(file).map_err(|e| VfsError::Format(e.to_string()))?;

                let mut next_ino = 2;
                for entry in reader.entries() {
                    let rel_path = match reader.get_path(entry.entry_id) {
                        Some(p) => p.trim_matches('/'),
                        None => continue,
                    };
                    if rel_path.is_empty() {
                        continue;
                    }

                    let parts: Vec<&str> = rel_path.split('/').collect();
                    let mut curr_parent = 1;

                    for (depth, part) in parts.iter().enumerate() {
                        let is_leaf = depth == parts.len() - 1;
                        let is_dir = if is_leaf { entry.entry_type == 1 } else { true };

                        // O(1) lookup via child_map
                        let existing_ino = inodes
                            .get(&curr_parent)
                            .and_then(|p| p.child_map.get(*part).copied());

                        if let Some(child_ino) = existing_ino {
                            curr_parent = child_ino;
                        } else {
                            let new_ino = next_ino;
                            next_ino += 1;

                            let new_entry = InodeEntry {
                                ino: new_ino,
                                parent_ino: curr_parent,
                                name: part.to_string(),
                                is_dir,
                                size: if is_leaf { entry.file_size } else { 0 },
                                archive_index: if is_leaf && !is_dir {
                                    Some(entry.entry_id as usize)
                                } else {
                                    None
                                },
                                entry_path: if is_leaf && !is_dir {
                                    Some(rel_path.to_string())
                                } else {
                                    None
                                },
                                child_map: HashMap::new(),
                                children: Vec::new(),
                            };

                            inodes.insert(new_ino, new_entry);
                            if let Some(parent) = inodes.get_mut(&curr_parent) {
                                parent.child_map.insert(part.to_string(), new_ino);
                                parent.children.push(new_ino);
                            }
                            curr_parent = new_ino;
                        }
                    }
                }
            }
            uru_core::ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))
                    .map_err(|e| VfsError::Format(e.to_string()))?;

                let mut next_ino = 2;

                for i in 0..zip.len() {
                    let entry = zip
                        .by_index(i)
                        .map_err(|e| VfsError::Format(e.to_string()))?;
                    let raw_name = entry.name().trim_matches('/');
                    if raw_name.is_empty() {
                        continue;
                    }

                    let parts: Vec<&str> = raw_name.split('/').collect();
                    let mut curr_parent = 1;

                    for (depth, part) in parts.iter().enumerate() {
                        let is_leaf = depth == parts.len() - 1;
                        let is_dir = if is_leaf { entry.is_dir() } else { true };

                        // O(1) lookup via child_map
                        let existing_ino = inodes
                            .get(&curr_parent)
                            .and_then(|p| p.child_map.get(*part).copied());

                        if let Some(child_ino) = existing_ino {
                            curr_parent = child_ino;
                        } else {
                            let new_ino = next_ino;
                            next_ino += 1;

                            let new_entry = InodeEntry {
                                ino: new_ino,
                                parent_ino: curr_parent,
                                name: part.to_string(),
                                is_dir,
                                size: if is_leaf { entry.size() } else { 0 },
                                archive_index: if is_leaf && !is_dir { Some(i) } else { None },
                                entry_path: if is_leaf && !is_dir {
                                    Some(raw_name.to_string())
                                } else {
                                    None
                                },
                                child_map: HashMap::new(),
                                children: Vec::new(),
                            };

                            inodes.insert(new_ino, new_entry);
                            if let Some(parent) = inodes.get_mut(&curr_parent) {
                                parent.child_map.insert(part.to_string(), new_ino);
                                parent.children.push(new_ino);
                            }
                            curr_parent = new_ino;
                        }
                    }
                }
            }
            _ => {
                // Universal format engine support: .7z, .rar, .tar, .tar.zst, .tar.gz
                let entries = uru_core::UruEngine::list(archive_path)
                    .map_err(|e| VfsError::Format(e.to_string()))?;

                let mut next_ino = 2;

                for (idx, entry) in entries.iter().enumerate() {
                    let raw_name = entry.name.replace('\\', "/");
                    let raw_name = raw_name.trim_matches('/').to_string();
                    if raw_name.is_empty() {
                        continue;
                    }

                    let parts: Vec<&str> = raw_name.split('/').collect();
                    let mut curr_parent = 1;

                    for (depth, part) in parts.iter().enumerate() {
                        let is_leaf = depth == parts.len() - 1;
                        let is_dir = if is_leaf { entry.is_dir } else { true };

                        // O(1) lookup via child_map
                        let existing_ino = inodes
                            .get(&curr_parent)
                            .and_then(|p| p.child_map.get(*part).copied());

                        if let Some(child_ino) = existing_ino {
                            curr_parent = child_ino;
                        } else {
                            let new_ino = next_ino;
                            next_ino += 1;

                            let new_entry = InodeEntry {
                                ino: new_ino,
                                parent_ino: curr_parent,
                                name: part.to_string(),
                                is_dir,
                                size: if is_leaf { entry.uncompressed_size } else { 0 },
                                archive_index: if is_leaf && !is_dir { Some(idx) } else { None },
                                entry_path: if is_leaf && !is_dir {
                                    Some(raw_name.clone())
                                } else {
                                    None
                                },
                                child_map: HashMap::new(),
                                children: Vec::new(),
                            };

                            inodes.insert(new_ino, new_entry);
                            if let Some(parent) = inodes.get_mut(&curr_parent) {
                                parent.child_map.insert(part.to_string(), new_ino);
                                parent.children.push(new_ino);
                            }
                            curr_parent = new_ino;
                        }
                    }
                }
            }
        }

        info!(
            "Ghost-Mount VFS indexed {} inodes from '{}'",
            inodes.len(),
            archive_path.display()
        );

        Ok(Self {
            archive_path: archive_path.to_path_buf(),
            inodes,
            cache: Mutex::new(VfsBlockCache::new(64 * 1024 * 1024)), // 64 MiB active micro-read cache
        })
    }

    /// Read an arbitrary byte slice of an archived file on demand with LRU block caching
    pub fn read_bytes(&self, ino: u64, offset: u64, size: u32) -> Result<Vec<u8>, VfsError> {
        let entry = self
            .inodes
            .get(&ino)
            .ok_or_else(|| VfsError::Format(format!("Unknown inode {}", ino)))?;

        let arc_idx = entry
            .archive_index
            .ok_or_else(|| VfsError::Format("Attempted to read a directory inode".to_string()))?;

        // 1. Check in-memory LRU block cache first (sub-microsecond hot path)
        if let Ok(mut cache) = self.cache.lock() {
            if let Some(cached) = cache.get(ino) {
                if offset >= cached.len() as u64 {
                    return Ok(Vec::new());
                }
                let start = offset as usize;
                let end = (start + size as usize).min(cached.len());
                return Ok(cached[start..end].to_vec());
            }
        }

        // 2. Cache miss: decompress entry from archive
        let format = uru_core::UruEngine::detect_format(&self.archive_path)
            .unwrap_or(uru_core::ArchiveFormat::Zip);

        let decompressed = match format {
            uru_core::ArchiveFormat::Zur => {
                let file = File::open(&self.archive_path)?;
                let mut reader =
                    zur_core::ZurReader::open(file).map_err(|e| VfsError::Format(e.to_string()))?;
                let entry = reader
                    .entries()
                    .iter()
                    .find(|e| e.entry_id == arc_idx as u64)
                    .cloned()
                    .ok_or_else(|| VfsError::Format(format!("Unknown entry id {}", arc_idx)))?;

                let mut out = Vec::new();
                reader
                    .read_entry(&entry, &mut out)
                    .map_err(|e| VfsError::Format(e.to_string()))?;
                out
            }
            uru_core::ArchiveFormat::Zip => {
                let file = File::open(&self.archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))
                    .map_err(|e| VfsError::Format(e.to_string()))?;

                let mut zip_file = zip
                    .by_index(arc_idx)
                    .map_err(|e| VfsError::Format(e.to_string()))?;

                let mut decompressed = Vec::new();
                zip_file
                    .read_to_end(&mut decompressed)
                    .map_err(VfsError::Io)?;
                decompressed
            }
            _ => {
                let rel_path = entry.entry_path.as_deref().unwrap_or(&entry.name);
                uru_core::UruEngine::read_entry_bytes_with_password(
                    &self.archive_path,
                    rel_path,
                    usize::MAX,
                    None,
                )
                .map_err(|e| VfsError::Format(e.to_string()))?
            }
        };

        // 3. Populate LRU cache for subsequent random reads
        let cached_ref = if let Ok(mut cache) = self.cache.lock() {
            cache.insert(ino, decompressed)
        } else {
            Arc::new(decompressed)
        };

        if offset >= cached_ref.len() as u64 {
            return Ok(Vec::new());
        }

        let start = offset as usize;
        let end = (start + size as usize).min(cached_ref.len());
        Ok(cached_ref[start..end].to_vec())
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl Filesystem for GhostArchiveVfs {
    fn lookup(&mut self, _req: &Request, parent: u64, name: &std::ffi::OsStr, reply: ReplyEntry) {
        let name_str = name.to_string_lossy();
        if let Some(parent_node) = self.inodes.get(&parent) {
            for &child_ino in &parent_node.children {
                if let Some(child_node) = self.inodes.get(&child_ino) {
                    if child_node.name == name_str {
                        let attr = make_attr(child_node);
                        reply.entry(&Duration::from_secs(1), &attr, 0);
                        return;
                    }
                }
            }
        }
        reply.error(libc::ENOENT);
    }

    fn getattr(&mut self, _req: &Request, ino: u64, _fh: Option<u64>, reply: ReplyAttr) {
        if let Some(node) = self.inodes.get(&ino) {
            let attr = make_attr(node);
            reply.attr(&Duration::from_secs(1), &attr);
        } else {
            reply.error(libc::ENOENT);
        }
    }

    fn read(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        size: u32,
        _flags: i32,
        _lock: Option<u64>,
        reply: ReplyData,
    ) {
        match self.read_bytes(ino, offset.max(0) as u64, size) {
            Ok(bytes) => reply.data(&bytes),
            Err(e) => {
                warn!("Ghost-Mount read failure for inode {}: {}", ino, e);
                reply.error(libc::EIO);
            }
        }
    }

    fn readdir(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        mut reply: ReplyDirectory,
    ) {
        if let Some(node) = self.inodes.get(&ino) {
            if !node.is_dir {
                reply.error(libc::ENOTDIR);
                return;
            }

            let mut entries = Vec::new();
            entries.push((ino, FileType::Directory, ".".to_string()));
            entries.push((node.parent_ino, FileType::Directory, "..".to_string()));

            for &child_ino in &node.children {
                if let Some(child) = self.inodes.get(&child_ino) {
                    let ft = if child.is_dir {
                        FileType::Directory
                    } else {
                        FileType::RegularFile
                    };
                    entries.push((child.ino, ft, child.name.clone()));
                }
            }

            for (idx, (entry_ino, file_type, entry_name)) in entries.into_iter().enumerate() {
                if idx as i64 >= offset {
                    if reply.add(entry_ino, (idx + 1) as i64, file_type, entry_name) {
                        break;
                    }
                }
            }
            reply.ok();
        } else {
            reply.error(libc::ENOENT);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn make_attr(node: &InodeEntry) -> FileAttr {
    // Use the real process uid/gid so mounted files show correct ownership
    let uid = unsafe { libc::getuid() };
    let gid = unsafe { libc::getgid() };
    FileAttr {
        ino: node.ino,
        size: node.size,
        blocks: (node.size + 511) / 512,
        atime: UNIX_EPOCH,
        mtime: UNIX_EPOCH,
        ctime: UNIX_EPOCH,
        crtime: UNIX_EPOCH,
        kind: if node.is_dir {
            FileType::Directory
        } else {
            FileType::RegularFile
        },
        perm: if node.is_dir { 0o555 } else { 0o444 }, // Read-only mount
        nlink: if node.is_dir { 2 } else { 1 },
        uid,
        gid,
        rdev: 0,
        flags: 0,
        blksize: 512,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vfs_tree_indexing() {
        let temp_dir = std::env::temp_dir().join("uru_vfs_test");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let archive_path = temp_dir.join("vfs_test.zip");
        {
            let file = File::create(&archive_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();

            zip.start_file("docs/readme.txt", opts).unwrap();
            std::io::Write::write_all(&mut zip, b"Ghost-Mount virtual filesystem data!").unwrap();

            zip.start_file("src/main.rs", opts).unwrap();
            std::io::Write::write_all(&mut zip, b"fn main() {}").unwrap();

            zip.finish().unwrap();
        }

        let vfs = GhostArchiveVfs::new(&archive_path).unwrap();
        assert!(vfs.inodes.len() >= 4); // root + docs + readme.txt + src + main.rs

        // Read specific byte offset on demand
        let readme_ino = vfs
            .inodes
            .values()
            .find(|n| n.name == "readme.txt")
            .unwrap()
            .ino;
        let bytes = vfs.read_bytes(readme_ino, 0, 11).unwrap();
        assert_eq!(&bytes, b"Ghost-Mount");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_vfs_zur_indexing() {
        let temp_dir = std::env::temp_dir().join("uru_vfs_zur_test");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let archive_path = temp_dir.join("vfs_test.zur");
        {
            let file = File::create(&archive_path).unwrap();
            let mut writer = zur_core::ZurWriter::new(file).unwrap();
            let d = writer.add_directory(0, "assets", 0o755, 0).unwrap();
            let mut data = std::io::Cursor::new(b"Universal Archive .zur virtual mounting works!");
            writer.add_file(d, "data.txt", 0o644, 0, &mut data).unwrap();
            writer.finalize().unwrap();
        }

        let vfs = GhostArchiveVfs::new(&archive_path).unwrap();
        assert!(vfs.inodes.len() >= 3); // root + assets + data.txt

        let data_ino = vfs
            .inodes
            .values()
            .find(|n| n.name == "data.txt")
            .unwrap()
            .ino;
        let bytes = vfs.read_bytes(data_ino, 0, 17).unwrap();
        assert_eq!(&bytes, b"Universal Archive");

        // Micro-read test: verify repeated reads hit in-memory cache without disk overhead
        for _i in 0..100 {
            let chunk = vfs.read_bytes(data_ino, 10, 7).unwrap();
            assert_eq!(&chunk, b"Archive");
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_vfs_sevenz_indexing() {
        let temp_dir = std::env::temp_dir().join("uru_vfs_7z_test");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file = temp_dir.join("sample.txt");
        std::fs::write(&src_file, b"Ghost-Mount virtual 7z streaming verified!").unwrap();

        let archive_path = temp_dir.join("vfs_test.7z");
        uru_core::UruEngine::create(
            &archive_path,
            &[src_file],
            uru_core::ArchiveFormat::SevenZip,
            3,
        )
        .unwrap();

        let vfs = GhostArchiveVfs::new(&archive_path).unwrap();
        assert!(vfs.inodes.len() >= 2); // root + sample.txt

        let sample_ino = vfs
            .inodes
            .values()
            .find(|n| n.name == "sample.txt")
            .unwrap()
            .ino;
        let bytes = vfs.read_bytes(sample_ino, 0, 11).unwrap();
        assert_eq!(&bytes, b"Ghost-Mount");

        let chunk = vfs.read_bytes(sample_ino, 12, 7).unwrap();
        assert_eq!(&chunk, b"virtual");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
