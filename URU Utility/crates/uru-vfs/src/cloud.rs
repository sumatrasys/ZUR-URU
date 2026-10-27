// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

/// Seekable cloud stream reader backed by HTTP Range requests with LRU caching
pub struct HttpRangeReader {
    pub url: String,
    pub total_size: u64,
    pub position: u64,
    pub cache: HashMap<u64, Vec<u8>>,
    pub block_size: usize,
    pub mock_storage: Option<Vec<u8>>,
}

impl HttpRangeReader {
    /// Creates a live HTTP Range reader for any remote archive (S3, GCS, CDN)
    pub fn new(url: String, total_size: u64) -> Self {
        Self {
            url,
            total_size,
            position: 0,
            cache: HashMap::new(),
            block_size: 64 * 1024,
            mock_storage: None,
        }
    }

    /// Auto-connects to a remote URL by probing Content-Length
    pub fn connect(url: &str) -> Result<Self, std::io::Error> {
        let total_size = Self::probe_content_length(url)?;
        Ok(Self::new(url.to_string(), total_size))
    }

    /// Probe remote file size via HTTP HEAD Content-Length
    pub fn probe_content_length(url: &str) -> Result<u64, std::io::Error> {
        let output = std::process::Command::new("curl")
            .arg("-s")
            .arg("-I")
            .arg("-L")
            .arg(url)
            .output()?;

        if !output.status.success() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Failed to probe remote URL '{}': {}", url, String::from_utf8_lossy(&output.stderr)),
            ));
        }

        let headers = String::from_utf8_lossy(&output.stdout);
        for line in headers.lines().rev() {
            let lower = line.to_lowercase();
            if lower.starts_with("content-length:") {
                if let Some(val_str) = lower.split(':').nth(1) {
                    if let Ok(size) = val_str.trim().parse::<u64>() {
                        return Ok(size);
                    }
                }
            }
        }

        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("Remote endpoint '{}' did not report Content-Length", url),
        ))
    }

    /// Creates a mock HTTP Range reader with simulated remote storage (for testing and offline demo)
    pub fn new_mock(url: String, data: Vec<u8>) -> Self {
        let total_size = data.len() as u64;
        Self {
            url,
            total_size,
            position: 0,
            cache: HashMap::new(),
            block_size: 64 * 1024,
            mock_storage: Some(data),
        }
    }

    /// Fetches a byte range [start..start + len] with block caching
    pub fn fetch_range(&mut self, start: u64, len: usize) -> Result<Vec<u8>, std::io::Error> {
        if start >= self.total_size {
            return Ok(Vec::new());
        }

        let actual_len = std::cmp::min(len as u64, self.total_size - start) as usize;

        if let Some(data) = &self.mock_storage {
            let s = start as usize;
            let e = s + actual_len;
            return Ok(data[s..e].to_vec());
        }

        let block_sz = self.block_size as u64;
        let start_block = start / block_sz;
        let end_block = (start + actual_len as u64 - 1) / block_sz;

        if start_block == end_block {
            let block_offset = start_block * block_sz;
            if !self.cache.contains_key(&start_block) {
                let fetch_sz = std::cmp::min(block_sz, self.total_size - block_offset) as usize;
                let fetched = self.fetch_raw_range(block_offset, fetch_sz)?;
                if self.cache.len() > 256 {
                    self.cache.clear();
                }
                self.cache.insert(start_block, fetched);
            }

            if let Some(block) = self.cache.get(&start_block) {
                let rel_offset = (start - block_offset) as usize;
                let rel_end = std::cmp::min(rel_offset + actual_len, block.len());
                if rel_offset < block.len() {
                    return Ok(block[rel_offset..rel_end].to_vec());
                }
            }
        }

        self.fetch_raw_range(start, actual_len)
    }

    fn fetch_raw_range(&self, start: u64, len: usize) -> Result<Vec<u8>, std::io::Error> {
        let end = start + len as u64 - 1;
        let range_arg = format!("{}-{}", start, end);

        let output = std::process::Command::new("curl")
            .arg("-s")
            .arg("-L")
            .arg("--fail")
            .arg("-r")
            .arg(&range_arg)
            .arg(&self.url)
            .output()?;

        if output.status.success() {
            return Ok(output.stdout);
        }

        Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("Cloud range request failed for '{}' ({}-{}): {}", self.url, start, end, String::from_utf8_lossy(&output.stderr)),
        ))
    }
}

impl Read for HttpRangeReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.position >= self.total_size {
            return Ok(0);
        }

        let to_read = std::cmp::min(buf.len() as u64, self.total_size - self.position) as usize;
        let data = self.fetch_range(self.position, to_read)?;
        buf[..data.len()].copy_from_slice(&data);
        self.position += data.len() as u64;
        Ok(data.len())
    }
}

impl Seek for HttpRangeReader {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        let new_pos = match pos {
            SeekFrom::Start(off) => off as i64,
            SeekFrom::End(off) => self.total_size as i64 + off,
            SeekFrom::Current(off) => self.position as i64 + off,
        };

        if new_pos < 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Cannot seek to a negative position",
            ));
        }

        self.position = new_pos as u64;
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use zur_core::{ZurReader, ZurWriter};

    #[test]
    fn test_cloud_http_range_zur_mounting() {
        // 1. Create in-memory .zur archive
        let mut buffer = Cursor::new(Vec::new());
        let file_content = b"Cloud HTTP Range Streaming: Hydrated on-demand across WAN without full download!";
        {
            let mut writer = ZurWriter::new(&mut buffer).unwrap();
            let d = writer.add_directory(0, "cloud_data", 0o755, 0).unwrap();
            writer
                .add_file(d, "stream.txt", 0o644, 0, &mut Cursor::new(file_content))
                .unwrap();
            writer.finalize().unwrap();
        }

        let archive_bytes = buffer.into_inner();

        // 2. Wrap in mock HttpRangeReader simulating cloud HTTP endpoint
        let http_reader = HttpRangeReader::new_mock(
            "https://cdn.example.org/large_archive.zur".to_string(),
            archive_bytes,
        );

        // 3. Open ZurReader directly on HttpRangeReader
        let mut remote_zur = ZurReader::open(http_reader).unwrap();
        assert_eq!(remote_zur.entries().len(), 2);

        let entry = remote_zur
            .find_by_path("cloud_data/stream.txt")
            .expect("Must find remote file");

        // 4. Stream read file content
        let mut downloaded = Vec::new();
        let bytes_read = remote_zur.read_entry(&entry, &mut downloaded).unwrap();
        assert_eq!(bytes_read, file_content.len() as u64);
        assert_eq!(&downloaded[..], file_content);
    }
}
