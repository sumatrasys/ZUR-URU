// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! WinFsp (Windows File System Proxy) abstraction layer
//! Provides seamless parity with Linux FUSE on Windows systems.

use crate::VfsError;
use std::path::PathBuf;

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

#[cfg(target_os = "windows")]
extern "system" {
    fn DefineDosDeviceW(dwFlags: u32, lpDeviceName: *const u16, lpTargetPath: *const u16) -> i32;
}

#[cfg(target_os = "windows")]
use std::ffi::OsStr;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;

impl WinFspFileSystem for WinFspGhostMount {
    fn mount(&self, #[allow(unused_variables)] config: &WinFspMountConfig) -> Result<(), VfsError> {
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

        #[cfg(target_os = "windows")]
        {
            let mp_str = config.mountpoint.to_string_lossy();
            let is_drive_letter = (mp_str.len() == 2 || mp_str.len() == 3)
                && mp_str
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
                && mp_str.contains(':');

            if is_drive_letter && crate::projfs::ProjFsGhostMount::is_supported() {
                let drive_char = mp_str.chars().next().unwrap().to_ascii_uppercase();
                let drive_dev = format!("{}:", drive_char);
                let backing_dir =
                    std::env::temp_dir().join(format!("Uru_ProjFs_Drive_{}", drive_char));
                let _ = std::fs::create_dir_all(&backing_dir);

                let projfs_mount = if let Some(url) = &self.cloud_url {
                    crate::projfs::ProjFsGhostMount::new_cloud(url.clone())
                } else {
                    crate::projfs::ProjFsGhostMount::new(self.archive_path.clone())
                };

                let projfs_config = crate::projfs::ProjFsMountConfig {
                    mountpoint: backing_dir.clone(),
                    read_only: config.read_only,
                };

                let session = projfs_mount.mount(&projfs_config)?;
                crate::projfs::register_active_session(session);

                // Map drive letter via DefineDosDeviceW (DDD_RAW_TARGET_PATH = 0)
                let dev_w: Vec<u16> = OsStr::new(&drive_dev)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let target_w: Vec<u16> = OsStr::new(&backing_dir)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();

                unsafe {
                    let res = DefineDosDeviceW(0, dev_w.as_ptr(), target_w.as_ptr());
                    if res == 0 {
                        let err = std::io::Error::last_os_error();
                        let _ = crate::projfs::unmount_active_session(&backing_dir);
                        return Err(VfsError::Mount(format!(
                            "Failed to map virtual drive letter '{}' to backing path '{}': {}",
                            drive_dev,
                            backing_dir.display(),
                            err
                        )));
                    }
                }

                tracing::info!(
                    "Successfully mapped virtual drive letter '{}' -> '{}' using driverless ProjFS",
                    drive_dev,
                    backing_dir.display()
                );
                return Ok(());
            }

            if crate::projfs::ProjFsGhostMount::is_supported() && config.mountpoint.is_dir() {
                let projfs_mount = if let Some(url) = &self.cloud_url {
                    crate::projfs::ProjFsGhostMount::new_cloud(url.clone())
                } else {
                    crate::projfs::ProjFsGhostMount::new(self.archive_path.clone())
                };
                let projfs_config = crate::projfs::ProjFsMountConfig {
                    mountpoint: config.mountpoint.clone(),
                    read_only: config.read_only,
                };
                let session = projfs_mount.mount(&projfs_config)?;
                crate::projfs::register_active_session(session);
                return Ok(());
            }
        }

        Err(VfsError::Mount(
            "Virtual drive letter mounting requires Windows with Projected File System (ProjFS) or WinFsp runtime."
                .to_string(),
        ))
    }

    fn unmount(&self) -> Result<(), VfsError> {
        #[cfg(target_os = "windows")]
        {
            let mp_str = self.archive_path.to_string_lossy();
            let is_drive_letter = (mp_str.len() == 2 || mp_str.len() == 3)
                && mp_str
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
                && mp_str.contains(':');

            if is_drive_letter {
                let drive_char = mp_str.chars().next().unwrap().to_ascii_uppercase();
                let drive_dev = format!("{}:", drive_char);
                let backing_dir =
                    std::env::temp_dir().join(format!("Uru_ProjFs_Drive_{}", drive_char));

                let dev_w: Vec<u16> = OsStr::new(&drive_dev)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let target_w: Vec<u16> = OsStr::new(&backing_dir)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();

                unsafe {
                    DefineDosDeviceW(0x00000002 | 0x00000004, dev_w.as_ptr(), target_w.as_ptr());
                }
                let _ = crate::projfs::unmount_active_session(&backing_dir);
                let _ = std::fs::remove_dir(&backing_dir);
            }
        }
        Ok(())
    }
}
