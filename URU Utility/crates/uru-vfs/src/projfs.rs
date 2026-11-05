// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Windows Projected File System (ProjFS) Native Driverless Mounting Layer
//!
//! Provides zero-driver, native user-mode file system virtualization on Windows 10 (1803+)
//! and Windows 11 using ProjectedFSLib.dll. Unlike WinFsp or Dokany, ProjFS is built directly
//! into modern Windows OS installations and requires NO third-party kernel driver installation.
//!
//! Projects virtual placeholders directly into any local NTFS directory. When files are opened,
//! executed, or read, ProjFS callbacks decompress the requested blocks on-demand from the .zur
//! or .zip archive or remote cloud range endpoint.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
#[allow(unused_imports)]
use tracing::{error, info, warn};

#[allow(unused_imports)]
use crate::{GhostArchiveVfs, InodeEntry, VfsError};

#[derive(Debug, Clone)]
pub struct ProjFsMountConfig {
    pub mountpoint: PathBuf,
    pub read_only: bool,
}

pub struct ProjFsGhostMount {
    pub archive_path: PathBuf,
    pub cloud_url: Option<String>,
}

impl ProjFsGhostMount {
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

    /// Check if Windows Projected File System is supported and available on this OS
    pub fn is_supported() -> bool {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                use std::ffi::OsStr;
                use std::os::windows::ffi::OsStrExt;

                let dll_name: Vec<u16> = OsStr::new("ProjectedFSLib.dll")
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();

                extern "system" {
                    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut std::ffi::c_void;
                    fn FreeLibrary(hLibModule: *mut std::ffi::c_void) -> i32;
                }

                let handle = LoadLibraryW(dll_name.as_ptr());
                if !handle.is_null() {
                    FreeLibrary(handle);
                    true
                } else {
                    false
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    /// Mounts archive into target directory using ProjFS
    pub fn mount(&self, config: &ProjFsMountConfig) -> Result<ProjFsSession, VfsError> {
        #[cfg(target_os = "windows")]
        {
            if !Self::is_supported() {
                return Err(VfsError::Mount(
                    "Windows Projected File System (ProjFS) is not available on this system. \
                     Enable it via 'Turn Windows features on or off -> Windows Projected File System' \
                     or use WinFsp."
                        .to_string(),
                ));
            }

            let vfs = Arc::new(GhostArchiveVfs::new(&self.archive_path)?);
            ProjFsSession::start(vfs, &config.mountpoint)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = config;
            Err(VfsError::Mount(
                "Windows Projected File System (ProjFS) is only supported on Windows 10/11."
                    .to_string(),
            ))
        }
    }
}

/// Represents an active ProjFS virtualization session
pub struct ProjFsSession {
    pub mountpoint: PathBuf,
    #[cfg(target_os = "windows")]
    virtualization_context: *mut std::ffi::c_void,
    #[cfg(target_os = "windows")]
    instance_context: *mut ProjFsInstanceContext,
    #[cfg(target_os = "windows")]
    callbacks: Box<win_ffi::PRJ_CALLBACKS>,
    is_active: bool,
}

unsafe impl Send for ProjFsSession {}
unsafe impl Sync for ProjFsSession {}

// Global registry of active ProjFS mount sessions by mountpoint path
static ACTIVE_SESSIONS: Mutex<Option<HashMap<PathBuf, Arc<Mutex<ProjFsSession>>>>> =
    Mutex::new(None);

pub fn register_active_session(session: ProjFsSession) -> Arc<Mutex<ProjFsSession>> {
    let mut reg = ACTIVE_SESSIONS.lock().unwrap();
    let map = reg.get_or_insert_with(HashMap::new);
    let path = session.mountpoint.clone();
    let arc = Arc::new(Mutex::new(session));
    map.insert(path, arc.clone());
    arc
}

pub fn unmount_active_session(mountpoint: &Path) -> Result<(), VfsError> {
    let mut reg = ACTIVE_SESSIONS.lock().unwrap();
    if let Some(map) = reg.as_mut() {
        if let Some(session_arc) = map.remove(mountpoint) {
            let mut session = session_arc.lock().unwrap();
            return session.stop();
        }
    }
    Ok(())
}

impl ProjFsSession {
    #[cfg(not(target_os = "windows"))]
    pub fn stop(&mut self) -> Result<(), VfsError> {
        self.is_active = false;
        Ok(())
    }

    #[cfg(target_os = "windows")]
    pub fn stop(&mut self) -> Result<(), VfsError> {
        if self.is_active && !self.virtualization_context.is_null() {
            unsafe {
                if let Some(stop_fn) = PROJFS_API.PrjStopVirtualizing {
                    stop_fn(self.virtualization_context);
                }
                if !self.instance_context.is_null() {
                    let _ = Box::from_raw(self.instance_context);
                    self.instance_context = std::ptr::null_mut();
                }
            }
            self.virtualization_context = std::ptr::null_mut();
            self.is_active = false;
            info!(
                "ProjFS virtualization stopped on '{}'",
                self.mountpoint.display()
            );
        }
        Ok(())
    }
}

impl Drop for ProjFsSession {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

// ============================================================================
// Windows Projected File System C FFI & Callbacks
// ============================================================================

#[cfg(target_os = "windows")]
impl ProjFsSession {
    pub fn start(vfs: Arc<GhostArchiveVfs>, mountpoint: &Path) -> Result<Self, VfsError> {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        // Ensure mount directory exists
        std::fs::create_dir_all(mountpoint)?;

        let wide_path: Vec<u16> = OsStr::new(mountpoint)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            PROJFS_API.init()?;

            let instance_guid = win_ffi::GUID {
                data1: 0x55525501, // "URU\x01"
                data2: 0x5646,     // "VF"
                data3: 0x5300,     // "S\0"
                data4: [0x50, 0x52, 0x4F, 0x4A, 0x46, 0x53, 0x00, 0x01],
            };

            // 1. Mark directory as virtualization placeholder root
            let mark_fn = PROJFS_API.PrjMarkDirectoryAsPlaceholder.ok_or_else(|| {
                VfsError::Mount("PrjMarkDirectoryAsPlaceholder function pointer missing".into())
            })?;

            let hr = mark_fn(
                wide_path.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                &instance_guid,
            );

            // HRESULT 0 = S_OK, 0x800700B7 = ERROR_ALREADY_EXISTS (directory already marked)
            if hr != 0 && (hr as u32) != 0x800700B7 {
                return Err(VfsError::Mount(format!(
                    "PrjMarkDirectoryAsPlaceholder failed with HRESULT 0x{:08X}",
                    hr
                )));
            }

            // 2. Setup heap-allocated callbacks table that remains valid for the full session lifetime
            let callbacks = Box::new(win_ffi::PRJ_CALLBACKS {
                StartDirectoryEnumerationCallback: Some(cb_start_dir_enum),
                EndDirectoryEnumerationCallback: Some(cb_end_dir_enum),
                GetDirectoryEnumerationCallback: Some(cb_get_dir_enum),
                GetPlaceholderInfoCallback: Some(cb_get_placeholder_info),
                GetFileDataCallback: Some(cb_get_file_data),
                QueryFileNameCallback: None,
                NotificationCallback: None,
                CancelCommandCallback: None,
            });

            let vfs_box = Box::into_raw(Box::new(ProjFsInstanceContext {
                vfs,
                root_path: mountpoint.to_path_buf(),
                enum_sessions: Mutex::new(HashMap::new()),
            }));

            let start_fn = PROJFS_API.PrjStartVirtualizing.ok_or_else(|| {
                VfsError::Mount("PrjStartVirtualizing function pointer missing".into())
            })?;

            let mut virt_context: *mut std::ffi::c_void = std::ptr::null_mut();
            let hr = start_fn(
                wide_path.as_ptr(),
                callbacks.as_ref() as *const win_ffi::PRJ_CALLBACKS,
                vfs_box as *const std::ffi::c_void,
                std::ptr::null(),
                &mut virt_context,
            );

            if hr != 0 {
                let _ = Box::from_raw(vfs_box);
                return Err(VfsError::Mount(format!(
                    "PrjStartVirtualizing failed with HRESULT 0x{:08X}",
                    hr
                )));
            }

            info!(
                "ProjFS virtualization successfully mounted on '{}'",
                mountpoint.display()
            );

            Ok(ProjFsSession {
                mountpoint: mountpoint.to_path_buf(),
                virtualization_context: virt_context,
                instance_context: vfs_box,
                callbacks,
                is_active: true,
            })
        }
    }
}

#[cfg(target_os = "windows")]
struct EnumSessionState {
    entries: Vec<InodeEntry>,
    cursor: usize,
}

#[cfg(target_os = "windows")]
struct ProjFsInstanceContext {
    vfs: Arc<GhostArchiveVfs>,
    root_path: PathBuf,
    enum_sessions: Mutex<HashMap<win_ffi::GUID, EnumSessionState>>,
}

#[cfg(target_os = "windows")]
#[allow(non_snake_case, non_camel_case_types)]
mod win_ffi {
    use std::ffi::c_void;

    pub type HRESULT = i32;
    pub type PCWSTR = *const u16;
    pub type PRJ_DIR_ENTRY_BUFFER_HANDLE = *mut c_void;
    pub type PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT = *mut c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct GUID {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    #[repr(C)]
    pub struct PRJ_CALLBACK_DATA {
        pub Size: u32,
        pub Flags: u32,
        pub NamespaceVirtualizationContext: PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
        pub CommandId: i32,
        pub FileId: GUID,
        pub DataStreamId: GUID,
        pub FilePathName: PCWSTR,
        pub VersionInfo: *const c_void,
        pub TriggeringProcessId: u32,
        pub TriggeringProcessImageFileName: PCWSTR,
        pub InstanceContext: *const c_void,
    }

    #[repr(C)]
    pub struct PRJ_FILE_BASIC_INFO {
        pub IsDirectory: u8,
        pub FileSize: i64,
        pub CreationTime: i64,
        pub LastAccessTime: i64,
        pub LastWriteTime: i64,
        pub ChangeTime: i64,
        pub FileAttributes: u32,
    }

    #[repr(C)]
    pub struct PRJ_PLACEHOLDER_INFO {
        pub FileBasicInfo: PRJ_FILE_BASIC_INFO,
        pub EaInformation: [u8; 32],
        pub SecurityInformation: [u8; 32],
        pub StreamsInformation: [u8; 32],
        pub VersionInfo: [u8; 32],
    }

    pub type PRJ_START_DIRECTORY_ENUMERATION_CB = unsafe extern "system" fn(
        callbackData: *const PRJ_CALLBACK_DATA,
        enumerationId: *const GUID,
    ) -> HRESULT;

    pub type PRJ_END_DIRECTORY_ENUMERATION_CB = unsafe extern "system" fn(
        callbackData: *const PRJ_CALLBACK_DATA,
        enumerationId: *const GUID,
    ) -> HRESULT;

    pub type PRJ_GET_DIRECTORY_ENUMERATION_CB = unsafe extern "system" fn(
        callbackData: *const PRJ_CALLBACK_DATA,
        enumerationId: *const GUID,
        searchExpression: PCWSTR,
        dirEntryBufferHandle: PRJ_DIR_ENTRY_BUFFER_HANDLE,
    ) -> HRESULT;

    pub type PRJ_GET_PLACEHOLDER_INFO_CB =
        unsafe extern "system" fn(callbackData: *const PRJ_CALLBACK_DATA) -> HRESULT;

    pub type PRJ_GET_FILE_DATA_CB = unsafe extern "system" fn(
        callbackData: *const PRJ_CALLBACK_DATA,
        byteOffset: u64,
        length: u32,
    ) -> HRESULT;

    #[repr(C)]
    pub struct PRJ_CALLBACKS {
        pub StartDirectoryEnumerationCallback: Option<PRJ_START_DIRECTORY_ENUMERATION_CB>,
        pub EndDirectoryEnumerationCallback: Option<PRJ_END_DIRECTORY_ENUMERATION_CB>,
        pub GetDirectoryEnumerationCallback: Option<PRJ_GET_DIRECTORY_ENUMERATION_CB>,
        pub GetPlaceholderInfoCallback: Option<PRJ_GET_PLACEHOLDER_INFO_CB>,
        pub GetFileDataCallback: Option<PRJ_GET_FILE_DATA_CB>,
        pub QueryFileNameCallback: Option<*const c_void>,
        pub NotificationCallback: Option<*const c_void>,
        pub CancelCommandCallback: Option<*const c_void>,
    }
}

#[cfg(target_os = "windows")]
#[allow(non_snake_case)]
struct ProjFsApi {
    pub PrjMarkDirectoryAsPlaceholder: Option<
        unsafe extern "system" fn(
            rootPathName: win_ffi::PCWSTR,
            targetPathName: win_ffi::PCWSTR,
            versionInfo: *const std::ffi::c_void,
            virtualizationInstanceID: *const win_ffi::GUID,
        ) -> win_ffi::HRESULT,
    >,
    pub PrjStartVirtualizing: Option<
        unsafe extern "system" fn(
            virtualizationRootPath: win_ffi::PCWSTR,
            callbacks: *const win_ffi::PRJ_CALLBACKS,
            instanceContext: *const std::ffi::c_void,
            options: *const std::ffi::c_void,
            namespaceVirtualizationContext: *mut win_ffi::PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
        ) -> win_ffi::HRESULT,
    >,
    pub PrjStopVirtualizing: Option<
        unsafe extern "system" fn(
            namespaceVirtualizationContext: win_ffi::PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
        ),
    >,
    pub PrjFillDirEntryBuffer: Option<
        unsafe extern "system" fn(
            fileName: win_ffi::PCWSTR,
            fileBasicInfo: *const win_ffi::PRJ_FILE_BASIC_INFO,
            dirEntryBufferHandle: win_ffi::PRJ_DIR_ENTRY_BUFFER_HANDLE,
        ) -> win_ffi::HRESULT,
    >,
    pub PrjWritePlaceholderInfo: Option<
        unsafe extern "system" fn(
            namespaceVirtualizationContext: win_ffi::PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
            destinationFileName: win_ffi::PCWSTR,
            placeholderInfo: *const win_ffi::PRJ_PLACEHOLDER_INFO,
            placeholderInfoSize: u32,
        ) -> win_ffi::HRESULT,
    >,
    pub PrjWriteFileData: Option<
        unsafe extern "system" fn(
            namespaceVirtualizationContext: win_ffi::PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
            dataStreamId: *const win_ffi::GUID,
            buffer: *const std::ffi::c_void,
            byteOffset: u64,
            length: u32,
        ) -> win_ffi::HRESULT,
    >,
    pub PrjAllocateAlignedBuffer: Option<
        unsafe extern "system" fn(
            namespaceVirtualizationContext: win_ffi::PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
            size: usize,
        ) -> *mut std::ffi::c_void,
    >,
    pub PrjFreeAlignedBuffer: Option<unsafe extern "system" fn(buffer: *mut std::ffi::c_void)>,
}

#[cfg(target_os = "windows")]
static mut PROJFS_API: ProjFsApi = ProjFsApi {
    PrjMarkDirectoryAsPlaceholder: None,
    PrjStartVirtualizing: None,
    PrjStopVirtualizing: None,
    PrjFillDirEntryBuffer: None,
    PrjWritePlaceholderInfo: None,
    PrjWriteFileData: None,
    PrjAllocateAlignedBuffer: None,
    PrjFreeAlignedBuffer: None,
};

#[cfg(target_os = "windows")]
impl ProjFsApi {
    pub unsafe fn init(&mut self) -> Result<(), VfsError> {
        use std::ffi::{CString, OsStr};
        use std::os::windows::ffi::OsStrExt;

        if self.PrjStartVirtualizing.is_some() {
            return Ok(());
        }

        extern "system" {
            fn LoadLibraryW(lpLibFileName: *const u16) -> *mut std::ffi::c_void;
            fn GetProcAddress(
                hModule: *mut std::ffi::c_void,
                lpProcName: *const std::os::raw::c_char,
            ) -> *mut std::ffi::c_void;
        }

        let dll_name: Vec<u16> = OsStr::new("ProjectedFSLib.dll")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let h_mod = LoadLibraryW(dll_name.as_ptr());
        if h_mod.is_null() {
            return Err(VfsError::Mount(
                "Failed to load ProjectedFSLib.dll. Ensure Windows Projected File System is enabled."
                    .into(),
            ));
        }

        macro_rules! load_sym {
            ($field:ident, $sym:expr, $ty:ty) => {
                let name = CString::new($sym).unwrap();
                let addr = GetProcAddress(h_mod, name.as_ptr());
                if addr.is_null() {
                    return Err(VfsError::Mount(format!(
                        "Missing symbol in ProjectedFSLib: {}",
                        $sym
                    )));
                }
                self.$field = Some(std::mem::transmute::<*mut std::ffi::c_void, $ty>(addr));
            };
        }

        load_sym!(
            PrjMarkDirectoryAsPlaceholder,
            "PrjMarkDirectoryAsPlaceholder",
            _
        );
        load_sym!(PrjStartVirtualizing, "PrjStartVirtualizing", _);
        load_sym!(PrjStopVirtualizing, "PrjStopVirtualizing", _);
        load_sym!(PrjFillDirEntryBuffer, "PrjFillDirEntryBuffer", _);
        load_sym!(PrjWritePlaceholderInfo, "PrjWritePlaceholderInfo", _);
        load_sym!(PrjWriteFileData, "PrjWriteFileData", _);
        load_sym!(PrjAllocateAlignedBuffer, "PrjAllocateAlignedBuffer", _);
        load_sym!(PrjFreeAlignedBuffer, "PrjFreeAlignedBuffer", _);

        Ok(())
    }
}

// ============================================================================
// ProjFS Native Callback Handlers
// ============================================================================

#[cfg(target_os = "windows")]
unsafe fn wide_to_string(ptr: win_ffi::PCWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    String::from_utf16_lossy(slice)
}

#[cfg(target_os = "windows")]
unsafe fn find_inode_for_relpath(vfs: &GhostArchiveVfs, relpath: &str) -> Option<u64> {
    let clean = relpath.replace('\\', "/");
    let trimmed = clean.trim_matches('/');
    if trimmed.is_empty() {
        return Some(1); // Root inode
    }

    let parts: Vec<&str> = trimmed.split('/').collect();
    let mut curr = 1;
    for part in parts {
        let parent_node = vfs.inodes.get(&curr)?;
        if let Some(&child) = parent_node.child_map.get(part) {
            curr = child;
        } else {
            return None;
        }
    }
    Some(curr)
}

#[cfg(target_os = "windows")]
fn matches_search_expression(name: &str, pattern: &str) -> bool {
    let p = pattern.trim();
    if p.is_empty() || p == "*" || p == "*.*" {
        return true;
    }
    if p.starts_with('*') && p.len() > 1 {
        let suffix = &p[1..];
        return name
            .to_ascii_lowercase()
            .ends_with(&suffix.to_ascii_lowercase());
    }
    name.eq_ignore_ascii_case(p)
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn cb_start_dir_enum(
    cb_data: *const win_ffi::PRJ_CALLBACK_DATA,
    enum_id: *const win_ffi::GUID,
) -> win_ffi::HRESULT {
    if cb_data.is_null() || (*cb_data).InstanceContext.is_null() || enum_id.is_null() {
        return -2147467259; // E_FAIL
    }
    let ctx = &*((*cb_data).InstanceContext as *const ProjFsInstanceContext);
    let relpath = wide_to_string((*cb_data).FilePathName);

    let children = match find_inode_for_relpath(&ctx.vfs, &relpath) {
        Some(ino) => {
            if let Some(entry) = ctx.vfs.inodes.get(&ino) {
                entry
                    .children
                    .iter()
                    .filter_map(|c_ino| ctx.vfs.inodes.get(c_ino).cloned())
                    .collect()
            } else {
                Vec::new()
            }
        }
        None => Vec::new(),
    };

    let mut sessions = ctx.enum_sessions.lock().unwrap();
    sessions.insert(
        *enum_id,
        EnumSessionState {
            entries: children,
            cursor: 0,
        },
    );

    0 // S_OK
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn cb_end_dir_enum(
    cb_data: *const win_ffi::PRJ_CALLBACK_DATA,
    enum_id: *const win_ffi::GUID,
) -> win_ffi::HRESULT {
    if !cb_data.is_null() && !(*cb_data).InstanceContext.is_null() && !enum_id.is_null() {
        let ctx = &*((*cb_data).InstanceContext as *const ProjFsInstanceContext);
        if let Ok(mut sessions) = ctx.enum_sessions.lock() {
            sessions.remove(&*enum_id);
        }
    }
    0 // S_OK
}

#[cfg(target_os = "windows")]
pub const PRJ_CB_DATA_FLAG_ENUM_RESTART_SCAN: u32 = 0x00000001;

#[cfg(target_os = "windows")]
unsafe extern "system" fn cb_get_dir_enum(
    cb_data: *const win_ffi::PRJ_CALLBACK_DATA,
    enum_id: *const win_ffi::GUID,
    search_expr: win_ffi::PCWSTR,
    dir_entry_buffer: win_ffi::PRJ_DIR_ENTRY_BUFFER_HANDLE,
) -> win_ffi::HRESULT {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    if cb_data.is_null() || (*cb_data).InstanceContext.is_null() || enum_id.is_null() {
        return -2147467259; // E_FAIL
    }
    let ctx = &*((*cb_data).InstanceContext as *const ProjFsInstanceContext);

    let fill_fn = match PROJFS_API.PrjFillDirEntryBuffer {
        Some(f) => f,
        None => return -2147467259,
    };

    let search_pattern = wide_to_string(search_expr);
    let mut sessions = ctx.enum_sessions.lock().unwrap();
    let session = match sessions.get_mut(&*enum_id) {
        Some(s) => s,
        None => return -2147024894, // HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)
    };

    // 1. Check for restart scan flag from ProjFS
    if ((*cb_data).Flags & PRJ_CB_DATA_FLAG_ENUM_RESTART_SCAN) != 0 {
        session.cursor = 0;
    }

    // 2. Iterate entries starting from current cursor
    while session.cursor < session.entries.len() {
        let entry = &session.entries[session.cursor];

        // 3. Match against search pattern
        if matches_search_expression(&entry.name, &search_pattern) {
            let wide_name: Vec<u16> = OsStr::new(&entry.name)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            let basic_info = win_ffi::PRJ_FILE_BASIC_INFO {
                IsDirectory: if entry.is_dir { 1 } else { 0 },
                FileSize: entry.size as i64,
                CreationTime: 0,
                LastAccessTime: 0,
                LastWriteTime: 0,
                ChangeTime: 0,
                FileAttributes: if entry.is_dir { 0x10 } else { 0x80 }, // FILE_ATTRIBUTE_DIRECTORY / FILE_ATTRIBUTE_NORMAL
            };

            let hr = fill_fn(wide_name.as_ptr(), &basic_info, dir_entry_buffer);
            // HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER) = 0x8007007A = -2147024774
            if hr == -2147024774 {
                // Buffer full! Save cursor position and return S_OK. ProjFS calls again with fresh buffer.
                return 0; // S_OK
            } else if hr != 0 {
                return hr;
            }
        }

        session.cursor += 1;
    }

    // All entries delivered! S_OK signals successful completion to ProjFS.
    0 // S_OK
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn cb_get_placeholder_info(
    cb_data: *const win_ffi::PRJ_CALLBACK_DATA,
) -> win_ffi::HRESULT {
    if cb_data.is_null() || (*cb_data).InstanceContext.is_null() {
        return -2147467259; // E_FAIL
    }
    let ctx = &*((*cb_data).InstanceContext as *const ProjFsInstanceContext);
    let relpath = wide_to_string((*cb_data).FilePathName);

    let ino = match find_inode_for_relpath(&ctx.vfs, &relpath) {
        Some(i) => i,
        None => return -2147024894, // HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)
    };

    let entry = match ctx.vfs.inodes.get(&ino) {
        Some(e) => e,
        None => return -2147024894,
    };

    let write_fn = match PROJFS_API.PrjWritePlaceholderInfo {
        Some(f) => f,
        None => return -2147467259,
    };

    let mut placeholder_info: win_ffi::PRJ_PLACEHOLDER_INFO = std::mem::zeroed();
    placeholder_info.FileBasicInfo.IsDirectory = if entry.is_dir { 1 } else { 0 };
    placeholder_info.FileBasicInfo.FileSize = entry.size as i64;
    placeholder_info.FileBasicInfo.FileAttributes = if entry.is_dir { 0x10 } else { 0x80 };

    let hr = write_fn(
        (*cb_data).NamespaceVirtualizationContext,
        (*cb_data).FilePathName,
        &placeholder_info,
        std::mem::size_of::<win_ffi::PRJ_PLACEHOLDER_INFO>() as u32,
    );

    hr
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn cb_get_file_data(
    cb_data: *const win_ffi::PRJ_CALLBACK_DATA,
    byte_offset: u64,
    length: u32,
) -> win_ffi::HRESULT {
    if cb_data.is_null() || (*cb_data).InstanceContext.is_null() {
        return -2147467259; // E_FAIL
    }
    let ctx = &*((*cb_data).InstanceContext as *const ProjFsInstanceContext);
    let relpath = wide_to_string((*cb_data).FilePathName);

    let ino = match find_inode_for_relpath(&ctx.vfs, &relpath) {
        Some(i) => i,
        None => return -2147024894, // HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)
    };

    // Decompress requested byte range on demand from archive
    let chunk = match ctx.vfs.read_bytes(ino, byte_offset, length) {
        Ok(c) => c,
        Err(e) => {
            error!("ProjFS read error on '{}': {}", relpath, e);
            return -2147467259;
        }
    };

    let alloc_fn = match PROJFS_API.PrjAllocateAlignedBuffer {
        Some(f) => f,
        None => return -2147467259,
    };
    let free_fn = match PROJFS_API.PrjFreeAlignedBuffer {
        Some(f) => f,
        None => return -2147467259,
    };
    let write_fn = match PROJFS_API.PrjWriteFileData {
        Some(f) => f,
        None => return -2147467259,
    };

    let aligned_buf = alloc_fn((*cb_data).NamespaceVirtualizationContext, length as usize);
    if aligned_buf.is_null() {
        return -2147024882; // E_OUTOFMEMORY
    }

    std::ptr::copy_nonoverlapping(chunk.as_ptr(), aligned_buf as *mut u8, chunk.len());
    // Zero-fill remainder if chunk was smaller than requested length
    if chunk.len() < length as usize {
        std::ptr::write_bytes(
            (aligned_buf as *mut u8).add(chunk.len()),
            0,
            (length as usize) - chunk.len(),
        );
    }

    let hr = write_fn(
        (*cb_data).NamespaceVirtualizationContext,
        &(*cb_data).DataStreamId,
        aligned_buf,
        byte_offset,
        length,
    );

    free_fn(aligned_buf);
    hr
}
