// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::fs::File;
#[cfg(target_os = "linux")]
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use tracing::debug;

pub mod reflink;
pub use reflink::{reflink, reflink_or_copy, ReflinkResult};

/// Alignment requirement for Direct I/O (typically standard 4096-byte sector/page size)
pub const DIRECT_IO_ALIGNMENT: usize = 4096;

/// High-throughput I/O engine configuration.
#[derive(Debug, Clone)]
pub struct IoEngineConfig {
    /// Enable Direct I/O (O_DIRECT / FILE_FLAG_NO_BUFFERING) to bypass OS page cache
    pub direct_io: bool,
    /// Memory buffer size for batched operations
    pub buffer_size: usize,
    /// Batch flush threshold in count of items
    pub batch_item_threshold: usize,
}

impl Default for IoEngineConfig {
    fn default() -> Self {
        Self {
            direct_io: false,
            buffer_size: 1024 * 1024, // 1 MiB default buffer
            batch_item_threshold: 64,
        }
    }
}

/// Aligned memory buffer for direct kernel I/O operations.
pub struct AlignedBuffer {
    data: Vec<u8>,
    pub alignment: usize,
    offset: usize,
}

impl AlignedBuffer {
    pub fn new(capacity: usize, alignment: usize) -> Self {
        let total_alloc = capacity + alignment;
        let raw = vec![0u8; total_alloc];
        let ptr = raw.as_ptr() as usize;
        let aligned_ptr = (ptr + alignment - 1) & !(alignment - 1);
        let offset = aligned_ptr - ptr;

        Self {
            data: raw,
            alignment,
            offset,
        }
    }

    pub fn aligned_slice(&self, len: usize) -> &[u8] {
        &self.data[self.offset..self.offset + len]
    }

    pub fn aligned_slice_mut(&mut self, len: usize) -> &mut [u8] {
        &mut self.data[self.offset..self.offset + len]
    }
}

/// Advises the operating system that file access will follow a sequential streaming pattern.
pub fn advise_sequential(file: &File) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::io::AsRawFd;
        unsafe {
            libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_SEQUENTIAL);
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = file;
    }
}

/// Advises the OS kernel to release the specified byte range from page cache (POSIX_FADV_DONTNEED).
/// This prevents streaming of large archives or extracted assets from evicting working-set memory while
/// preserving write coalescing and readahead.
pub fn advise_dontneed(file: &File, offset: i64, len: i64) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::io::AsRawFd;
        unsafe {
            libc::posix_fadvise(
                file.as_raw_fd(),
                offset as libc::off_t,
                len as libc::off_t,
                libc::POSIX_FADV_DONTNEED,
            );
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (file, offset, len);
    }
}

/// Safely preallocates disk space if the underlying filesystem supports it.
/// If preallocation is unsupported (e.g., FAT/exFAT on SD cards), gracefully falls back.
pub fn preallocate_file(file: &File, len: u64) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::io::AsRawFd;
        let res = unsafe { libc::posix_fallocate(file.as_raw_fd(), 0, len as libc::off_t) };
        if res == 0 || res == libc::EOPNOTSUPP || res == libc::ENOSYS || res == libc::EINVAL {
            return Ok(());
        }
        return Err(io::Error::from_raw_os_error(res));
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (file, len);
        Ok(())
    }
}

/// High-throughput batched filesystem writer.
pub struct BatchIoWriter {
    #[allow(dead_code)]
    config: IoEngineConfig,
}

impl BatchIoWriter {
    pub fn new(config: IoEngineConfig) -> Self {
        Self { config }
    }

    /// Write a file safely to disk using high-throughput batched streams,
    /// optionally leveraging Direct I/O if configured.
    pub fn write_file(&self, path: &Path, content: &[u8]) -> io::Result<usize> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        #[cfg(target_os = "linux")]
        {
            if self.config.direct_io
                && content.len() >= DIRECT_IO_ALIGNMENT
                && (content.len() % DIRECT_IO_ALIGNMENT == 0)
            {
                use std::os::unix::fs::OpenOptionsExt;
                let mut options = OpenOptions::new();
                options.write(true).create(true).truncate(true);
                // Set O_DIRECT (0o0040000 on Linux x86_64)
                options.custom_flags(libc_direct_flag());

                match options.open(path) {
                    Ok(mut file) => {
                        let mut aligned = AlignedBuffer::new(content.len(), DIRECT_IO_ALIGNMENT);
                        aligned
                            .aligned_slice_mut(content.len())
                            .copy_from_slice(content);
                        file.write_all(aligned.aligned_slice(content.len()))?;
                        debug!(
                            "Written {} bytes via Direct I/O to {:?}",
                            content.len(),
                            path
                        );
                        return Ok(content.len());
                    }
                    Err(e) => {
                        debug!("Direct I/O not accepted by filesystem ({}), falling back to buffered: {:?}", e, path);
                    }
                }
            }
        }

        // Standard buffered write with cache hints
        let mut file = File::create(path)?;
        advise_sequential(&file);
        file.write_all(content)?;

        // If file is large (> 4 MiB), release from cache to avoid thrashing working set
        if content.len() >= 4 * 1024 * 1024 {
            advise_dontneed(&file, 0, 0);
        }

        Ok(content.len())
    }

    /// Write multiple files in parallel across worker threads.
    pub fn write_batch_parallel(&self, files: Vec<(PathBuf, Vec<u8>)>) -> io::Result<usize> {
        use rayon::prelude::*;

        let results: Result<Vec<usize>, io::Error> = files
            .into_par_iter()
            .map(|(path, data)| self.write_file(&path, &data))
            .collect();

        let total_bytes: usize = results?.into_iter().sum();
        Ok(total_bytes)
    }
}

#[cfg(target_os = "linux")]
fn libc_direct_flag() -> i32 {
    // libc::O_DIRECT is 0x4000 on Linux x86_64/arm64
    0o040000
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_aligned_buffer() {
        let mut buf = AlignedBuffer::new(8192, DIRECT_IO_ALIGNMENT);
        let slice = buf.aligned_slice_mut(4096);
        assert_eq!(slice.len(), 4096);
        slice.fill(0xAA);
        assert_eq!(buf.aligned_slice(4096)[0], 0xAA);
    }

    #[test]
    fn test_batch_io_writer() {
        let dir = tempdir().unwrap();
        let writer = BatchIoWriter::new(IoEngineConfig::default());

        let file1 = dir.path().join("sub/dir1/test1.txt");
        let file2 = dir.path().join("sub/dir2/test2.txt");

        let batch = vec![
            (file1.clone(), b"Hello Batch 1".to_vec()),
            (file2.clone(), b"Hello Batch 2".to_vec()),
        ];

        let total = writer.write_batch_parallel(batch).unwrap();
        assert_eq!(total, 26);

        assert_eq!(std::fs::read(&file1).unwrap(), b"Hello Batch 1");
        assert_eq!(std::fs::read(&file2).unwrap(), b"Hello Batch 2");
    }
}
