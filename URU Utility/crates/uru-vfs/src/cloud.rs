// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use zur_core::zur_spec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudArchiveSummary {
    pub url: String,
    pub total_size: u64,
    pub entry_count: u64,
    pub total_raw_bytes: u64,
    pub cdc_profile: String,
    pub encrypted: bool,
    pub has_lthash: bool,
    pub has_blind_index: bool,
    pub has_vortex_columnar: bool,
    pub entries: Vec<CloudEntrySummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudEntrySummary {
    pub entry_id: u64,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
}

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

    /// Resolves cloud URIs (s3://, gs://, az://) to standardized HTTPS endpoints
    pub fn resolve_cloud_url(url: &str) -> String {
        let trimmed = url.trim();
        if let Some(rest) = trimmed.strip_prefix("s3://") {
            if let Some((bucket, key)) = rest.split_once('/') {
                format!("https://{}.s3.amazonaws.com/{}", bucket, key)
            } else {
                format!("https://{}.s3.amazonaws.com", rest)
            }
        } else if let Some(rest) = trimmed.strip_prefix("gs://") {
            format!("https://storage.googleapis.com/{}", rest)
        } else if let Some(rest) = trimmed.strip_prefix("az://") {
            let parts: Vec<&str> = rest.splitn(3, '/').collect();
            if parts.len() == 3 {
                format!(
                    "https://{}.blob.core.windows.net/{}/{}",
                    parts[0], parts[1], parts[2]
                )
            } else {
                trimmed.to_string()
            }
        } else {
            trimmed.to_string()
        }
    }

    /// Auto-connects to a remote URL by probing Content-Length
    pub fn connect(url: &str) -> Result<Self, std::io::Error> {
        let resolved = Self::resolve_cloud_url(url);
        let total_size = Self::probe_content_length(&resolved)?;
        Ok(Self::new(resolved, total_size))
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
                format!(
                    "Failed to probe remote URL '{}': {}",
                    url,
                    String::from_utf8_lossy(&output.stderr)
                ),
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
            format!(
                "Cloud range request failed for '{}' ({}-{}): {}",
                self.url,
                start,
                end,
                String::from_utf8_lossy(&output.stderr)
            ),
        ))
    }

    /// Inspects remote cloud archive, reading only metadata pages with zero full download
    pub fn inspect_archive(&mut self) -> Result<CloudArchiveSummary, std::io::Error> {
        let dummy = HttpRangeReader::new(self.url.clone(), self.total_size);
        let active = std::mem::replace(self, dummy);
        let reader = zur_core::ZurReader::open(active)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;

        let header = reader.header().clone();
        let footer = reader.footer().clone();

        let cdc_profile = match reader.cdc_profile() {
            zur_spec::cdc_profiles::VECTORCDC_SIMD => "VectorCDC (SIMD 25-40 GB/s)".to_string(),
            zur_spec::cdc_profiles::ULTRACDC_JUMPING => "UltraCDC (Zero-run Jumping)".to_string(),
            _ => "FastCDC (Default Normalized)".to_string(),
        };

        let encrypted = (header.critical_features & zur_spec::features::CRITICAL_ENCRYPTED) != 0;
        let has_lthash = reader.lthash_seal().is_some();
        let has_blind_index = reader.blind_index().is_some();
        let has_vortex_columnar =
            (header.optional_features & zur_spec::features::FEAT_VORTEX_COLUMNAR) != 0;

        let mut entries = Vec::new();
        for entry in reader.entries() {
            let path = reader
                .get_path(entry.entry_id)
                .unwrap_or(&entry.name)
                .to_string();
            entries.push(CloudEntrySummary {
                entry_id: entry.entry_id,
                path,
                size: entry.file_size,
                is_dir: entry.entry_type == zur_spec::entry_types::DIRECTORY,
            });
        }

        let summary = CloudArchiveSummary {
            url: reader.get_ref().url.clone(),
            total_size: footer.total_raw_bytes,
            entry_count: footer.entry_count,
            total_raw_bytes: footer.total_raw_bytes,
            cdc_profile,
            encrypted,
            has_lthash,
            has_blind_index,
            has_vortex_columnar,
            entries,
        };

        *self = reader.into_inner();
        Ok(summary)
    }

    /// Fetches and decrypts a single file directly from cloud range without full download
    pub fn fetch_file(
        &mut self,
        file_path: &str,
        password: Option<&str>,
    ) -> Result<Vec<u8>, std::io::Error> {
        let dummy = HttpRangeReader::new(self.url.clone(), self.total_size);
        let active = std::mem::replace(self, dummy);
        let mut reader = zur_core::ZurReader::open(active)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;

        if let Some(pwd) = password {
            reader.unlock_with_password(pwd).map_err(|e| {
                std::io::Error::new(std::io::ErrorKind::PermissionDenied, e.to_string())
            })?;
        }

        let entry = reader.find_by_path(file_path).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("File '{}' not found in cloud archive", file_path),
            )
        })?;

        let mut out = Vec::with_capacity(entry.file_size as usize);
        reader
            .read_entry(&entry, &mut out)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;

        *self = reader.into_inner();
        Ok(out)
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
        let file_content =
            b"Cloud HTTP Range Streaming: Hydrated on-demand across WAN without full download!";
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

    #[test]
    fn test_cloud_inspect_and_selective_fetch() {
        let mut buffer = Cursor::new(Vec::new());
        let payload =
            b"Deep Cloud Ingestion Payload: Direct HTTP Range without full archive hydration!";
        {
            let mut writer = ZurWriter::new(&mut buffer)
                .unwrap()
                .with_cdc_profile(zur_spec::cdc_profiles::VECTORCDC_SIMD);
            writer
                .add_file(0, "cloud_doc.txt", 0o644, 0, &mut Cursor::new(payload))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw = buffer.into_inner();
        let mut reader = HttpRangeReader::new_mock(
            "s3://my-enterprise-bucket/datasets/deep_archive.zur".to_string(),
            raw,
        );

        let summary = reader.inspect_archive().unwrap();
        assert_eq!(summary.entry_count, 1);
        assert!(summary.cdc_profile.contains("VectorCDC"));
        assert_eq!(summary.entries[0].path, "cloud_doc.txt");

        let fetched = reader.fetch_file("cloud_doc.txt", None).unwrap();
        assert_eq!(fetched, payload);
    }
}
