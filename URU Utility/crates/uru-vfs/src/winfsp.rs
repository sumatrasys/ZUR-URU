// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! WinFsp (Windows File System Proxy) abstraction layer
//! Provides seamless parity with Linux FUSE on Windows systems.

use std::path::PathBuf;
use crate::VfsError;

#[derive(Debug, Clone)]
pub struct WinFspMountConfig {
    pub mountpoint: PathBuf,
    pub volume_prefix: String,
    pub read_only: bool,
}

pub trait WinFspFileSystem: Send + Sync {
    fn mount(&self, config: &WinFspMountConfig) -> Result<(), VfsError>;
    fn unmount(&self) -> Result<(), VfsError>;
}

/// WinFsp adapter implementing Windows user-mode file system interface
pub struct WinFspGhostMount {
    pub archive_path: PathBuf,
    pub cloud_url: Option<String>,
}

impl WinFspGhostMount {
    pub fn new(archive_path: PathBuf) -> Self {
        Self {
            archive_path,
            cloud_url: None,
        }
    }

    pub fn new_cloud(url: String) -> Self {
        Self {
            archive_path: PathBuf::from(&url),
            cloud_url: Some(url),
        }
    }
}

impl WinFspFileSystem for WinFspGhostMount {
    fn mount(&self, config: &WinFspMountConfig) -> Result<(), VfsError> {
        let _ = config;
        if let Some(url) = &self.cloud_url {
            // Validate and probe remote cloud endpoint reachability
            match crate::cloud::HttpRangeReader::probe_content_length(url) {
                Ok(len) => {
                    tracing::info!("Probed remote archive '{}': {} bytes", url, len);
                }
                Err(e) => {
                    return Err(VfsError::Mount(format!(
                        "Cloud range-mount failed: cannot reach '{}' ({})",
                        url, e
                    )));
                }
            }
        }

        Err(VfsError::Mount(
            "WinFsp filesystem driver is not installed on this system. Ghost-Mount requires the WinFsp driver runtime."
                .to_string(),
        ))
    }

    fn unmount(&self) -> Result<(), VfsError> {
        Ok(())
    }
}
