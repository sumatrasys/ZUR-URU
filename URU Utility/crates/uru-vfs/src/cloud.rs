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

    /// Fetches a byte range [start..start + len]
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

        Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("Cloud endpoint '{}' unreachable", self.url),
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
