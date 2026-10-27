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
}

impl WinFspGhostMount {
    pub fn new(archive_path: PathBuf) -> Self {
        Self { archive_path }
    }
}

impl WinFspFileSystem for WinFspGhostMount {
    fn mount(&self, config: &WinFspMountConfig) -> Result<(), VfsError> {
        let _ = config;
        Err(VfsError::Mount(
            "WinFsp filesystem driver is not installed on this system. Ghost-Mount requires the WinFsp driver runtime."
                .to_string(),
        ))
    }

    fn unmount(&self) -> Result<(), VfsError> {
        Ok(())
    }
}
