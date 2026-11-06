/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Native Windows Cloud Files (Cloud Filter API / cldapi.dll) Ghost Mount Engine
 * Provides 100% Serverless, Portless, Driverless Virtual Filesystem for Windows 10 & 11
 * Uses Microsoft inbox cldflt.sys minifilter & cldapi.dll (Windows 10 Build 1709+)
 */

using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

namespace UruApp.Native
{
    public class UruCloudFilterMount : IDisposable
    {
        private static readonly ConcurrentDictionary<string, UruCloudFilterMount> s_activeMounts =
            new(StringComparer.OrdinalIgnoreCase);

        private readonly string m_archivePath;
        private readonly string m_mountFolder;
        private readonly string? m_driveLetter;
        private long m_connectionKey;
        private readonly GCHandle m_callbackTableHandle;
        private readonly CF_CALLBACK m_fetchDataDelegate;
        private readonly CF_CALLBACK m_cancelFetchDelegate;
        private bool m_disposed;

        // In-memory archive file index
        private readonly Dictionary<string, ArchiveEntryMeta> m_entries =
            new(StringComparer.OrdinalIgnoreCase);

        private class ArchiveEntryMeta
        {
            public string RelativePath { get; set; } = "";
            public long Size { get; set; }
            public bool IsDir { get; set; }
            public DateTime LastModified { get; set; } = DateTime.UtcNow;
            public byte[]? CachedData { get; set; }
        }

        #region Native cfapi.dll Signatures & Enums

        private const uint CF_REGISTER_FLAG_NONE = 0x00000000;
        private const uint CF_REGISTER_FLAG_MARK_IN_SYNC_ON_ROOT = 0x00000004;

        private const uint CF_CONNECT_FLAG_NONE = 0x00000000;
        private const uint CF_CONNECT_FLAG_REQUIRE_PROCESS_INFO = 0x00000002;

        private const uint CF_CREATE_FLAG_NONE = 0x00000000;
        private const uint CF_CREATE_FLAG_STOP_ON_ERROR = 0x00000001;

        private const uint CF_OPERATION_TYPE_TRANSFER_DATA = 0;

        private enum CF_CALLBACK_TYPE : uint
        {
            CF_CALLBACK_TYPE_FETCH_DATA = 0,
            CF_CALLBACK_TYPE_VALIDATE_DATA = 1,
            CF_CALLBACK_TYPE_CANCEL_FETCH_DATA = 2,
            CF_CALLBACK_TYPE_FETCH_PLACEHOLDERS = 3,
            CF_CALLBACK_TYPE_CANCEL_FETCH_PLACEHOLDERS = 4,
            CF_CALLBACK_TYPE_NONE = 0xffffffff
        }

        [UnmanagedFunctionPointer(CallingConvention.StdCall)]
        private delegate void CF_CALLBACK(IntPtr callbackInfo, IntPtr callbackParameters);

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_CALLBACK_REGISTRATION
        {
            public CF_CALLBACK_TYPE Type;
            public IntPtr Callback;
        }

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct CF_REGISTRATION
        {
            public uint StructSize;
            public string ProviderName;
            public string ProviderVersion;
            public IntPtr SyncRootIdentity;
            public uint SyncRootIdentityLength;
            public IntPtr FileIdentity;
            public uint FileIdentityLength;
            public Guid ProviderId;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_HYDRATION_POLICY
        {
            public ushort Primary;
            public ushort Modifier;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_POPULATION_POLICY
        {
            public ushort Primary;
            public ushort Modifier;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_SYNC_POLICIES
        {
            public uint StructSize;
            public CF_HYDRATION_POLICY Hydration;
            public CF_POPULATION_POLICY Population;
            public uint InSync;
            public uint HardLink;
            public uint PlaceholderManagement;
        }

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct CF_PLACEHOLDER_CREATE_INFO
        {
            public string RelativeFileName;
            public CF_FS_METADATA FsMetadata;
            public IntPtr FileIdentity;
            public uint FileIdentityLength;
            public uint Flags;
            public int Result;
            public long CreateUsn;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_FS_METADATA
        {
            public long BasicInfo_CreationTime;
            public long BasicInfo_LastAccessTime;
            public long BasicInfo_LastWriteTime;
            public long BasicInfo_ChangeTime;
            public uint BasicInfo_FileAttributes;
            public long FileSize;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_OPERATION_INFO
        {
            public uint StructSize;
            public uint Type;
            public long ConnectionKey;
            public long TransferKey;
            public IntPtr CorrelationVector;
            public IntPtr SyncStatus;
            public long RequestKey;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_OPERATION_TRANSFER_DATA
        {
            public uint Flags;
            public int CompletionStatus;
            public IntPtr Buffer;
            public long Offset;
            public long Length;
        }

        [StructLayout(LayoutKind.Explicit)]
        private struct CF_OPERATION_PARAMETERS
        {
            [FieldOffset(0)] public uint ParamSize;
            [FieldOffset(8)] public CF_OPERATION_TRANSFER_DATA TransferData;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_CALLBACK_INFO_HEADER
        {
            public uint StructSize;
            public long ConnectionKey;
            public IntPtr CallbackContext;
            public IntPtr VolumeGuidName;
            public IntPtr VolumeDosName;
            public uint VolumeSerialNumber;
            public long SyncRootFileId;
            public IntPtr SyncRootIdentity;
            public uint SyncRootIdentityLength;
            public long FileId;
            public long FileSize;
            public IntPtr FileIdentity;
            public uint FileIdentityLength;
            public IntPtr NormalizedPath;
            public long TransferKey;
            public byte PriorityHint;
            public IntPtr CorrelationVector;
            public IntPtr ProcessInfo;
            public long RequestKey;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct CF_CALLBACK_FETCH_DATA_PARAMS
        {
            public uint ParamSize;
            public uint Flags;
            public long RequiredFileOffset;
            public long RequiredLength;
            public long OptionalFileOffset;
            public long OptionalLength;
            public int LastExceptionStatus;
        }

        [DllImport("cldapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int CfRegisterSyncRoot(
            string SyncRootPath,
            in CF_REGISTRATION Registration,
            in CF_SYNC_POLICIES Policies,
            uint RegisterFlags);

        [DllImport("cldapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int CfUnregisterSyncRoot(string SyncRootPath);

        [DllImport("cldapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int CfConnectSyncRoot(
            string SyncRootPath,
            CF_CALLBACK_REGISTRATION[] CallbackTable,
            IntPtr CallbackContext,
            uint ConnectFlags,
            out long ConnectionKey);

        [DllImport("cldapi.dll", ExactSpelling = true)]
        private static extern int CfDisconnectSyncRoot(long ConnectionKey);

        [DllImport("cldapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int CfCreatePlaceholders(
            string BaseDirectoryPath,
            [In, Out] CF_PLACEHOLDER_CREATE_INFO[] PlaceholderArray,
            uint PlaceholderCount,
            uint CreateFlags,
            out uint EntriesProcessed);

        [DllImport("cldapi.dll", ExactSpelling = true)]
        private static extern int CfExecute(
            in CF_OPERATION_INFO OpInfo,
            ref CF_OPERATION_PARAMETERS OpParams);

        [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
        private static extern bool DefineDosDevice(uint dwFlags, string lpDeviceName, string? lpTargetPath);

        private const uint DDD_REMOVE_DEFINITION = 0x00000002;

        #endregion

        public string ArchivePath => m_archivePath;
        public string MountFolder => m_mountFolder;
        public string? DriveLetter => m_driveLetter;

        public static bool IsCloudFilesSupported()
        {
            try
            {
                string cldapiPath = Path.Combine(Environment.SystemDirectory, "cldapi.dll");
                return File.Exists(cldapiPath) && Environment.OSVersion.Version.Major >= 10;
            }
            catch
            {
                return false;
            }
        }

        private UruCloudFilterMount(string archivePath, string mountFolder, string? driveLetter)
        {
            m_archivePath = archivePath;
            m_mountFolder = Path.GetFullPath(mountFolder);
            if (!string.IsNullOrWhiteSpace(driveLetter))
            {
                string cleanLetter = driveLetter.TrimEnd('\\').ToUpperInvariant();
                if (!cleanLetter.EndsWith(":")) cleanLetter += ":";
                m_driveLetter = cleanLetter;
            }

            Directory.CreateDirectory(m_mountFolder);
            IndexArchive();

            // Set up delegates to prevent GC collection during callback invocation
            m_fetchDataDelegate = OnFetchData;
            m_cancelFetchDelegate = OnCancelFetchData;

            var callbackTable = new CF_CALLBACK_REGISTRATION[]
            {
                new CF_CALLBACK_REGISTRATION
                {
                    Type = CF_CALLBACK_TYPE.CF_CALLBACK_TYPE_FETCH_DATA,
                    Callback = Marshal.GetFunctionPointerForDelegate(m_fetchDataDelegate)
                },
                new CF_CALLBACK_REGISTRATION
                {
                    Type = CF_CALLBACK_TYPE.CF_CALLBACK_TYPE_CANCEL_FETCH_DATA,
                    Callback = Marshal.GetFunctionPointerForDelegate(m_cancelFetchDelegate)
                },
                new CF_CALLBACK_REGISTRATION
                {
                    Type = CF_CALLBACK_TYPE.CF_CALLBACK_TYPE_NONE,
                    Callback = IntPtr.Zero
                }
            };

            m_callbackTableHandle = GCHandle.Alloc(callbackTable, GCHandleType.Pinned);

            RegisterAndConnect(callbackTable);
            CreatePlaceholderTree();

            // Map drive letter if requested
            if (!string.IsNullOrEmpty(m_driveLetter))
            {
                DefineDosDevice(0, m_driveLetter, m_mountFolder);
            }
        }

        private void IndexArchive()
        {
            try
            {
                var entries = UruNative.ListArchive(m_archivePath);
                foreach (var e in entries)
                {
                    string normalized = e.Name.Replace('\\', '/').Trim('/');
                    if (string.IsNullOrWhiteSpace(normalized)) continue;

                    m_entries[normalized] = new ArchiveEntryMeta
                    {
                        RelativePath = normalized,
                        Size = (long)e.UncompressedSize,
                        IsDir = e.IsDir,
                        LastModified = DateTime.UtcNow
                    };
                }
            }
            catch
            {
                if (m_archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                {
                    try
                    {
                        using var zip = ZipFile.OpenRead(m_archivePath);
                        foreach (var e in zip.Entries)
                        {
                            string normalized = e.FullName.Replace('\\', '/').Trim('/');
                            if (string.IsNullOrWhiteSpace(normalized)) continue;

                            bool isDir = e.FullName.EndsWith("/") || e.FullName.EndsWith("\\");
                            m_entries[normalized] = new ArchiveEntryMeta
                            {
                                RelativePath = normalized,
                                Size = isDir ? 0 : e.Length,
                                IsDir = isDir,
                                LastModified = e.LastWriteTime.UtcDateTime
                            };
                        }
                    }
                    catch { }
                }
            }
        }

        private void RegisterAndConnect(CF_CALLBACK_REGISTRATION[] callbackTable)
        {
            var reg = new CF_REGISTRATION
            {
                StructSize = (uint)Marshal.SizeOf<CF_REGISTRATION>(),
                ProviderName = "URU Universal Archiving Utility",
                ProviderVersion = "0.4.0",
                SyncRootIdentity = IntPtr.Zero,
                SyncRootIdentityLength = 0,
                FileIdentity = IntPtr.Zero,
                FileIdentityLength = 0,
                ProviderId = Guid.NewGuid()
            };

            var policies = new CF_SYNC_POLICIES
            {
                StructSize = (uint)Marshal.SizeOf<CF_SYNC_POLICIES>(),
                Hydration = new CF_HYDRATION_POLICY { Primary = 0 /* FULL */, Modifier = 0 },
                Population = new CF_POPULATION_POLICY { Primary = 0 /* FULL */, Modifier = 0 },
                InSync = 0,
                HardLink = 0,
                PlaceholderManagement = 0
            };

            int hr = CfRegisterSyncRoot(
                m_mountFolder,
                reg,
                policies,
                CF_REGISTER_FLAG_MARK_IN_SYNC_ON_ROOT);

            // If already registered or registered with different options, unregister first and retry
            if (hr != 0 && (uint)hr != 0x8007018B) // ERROR_ALREADY_EXISTS / SYNC_ROOT_ALREADY_REGISTERED
            {
                CfUnregisterSyncRoot(m_mountFolder);
                hr = CfRegisterSyncRoot(
                    m_mountFolder,
                    reg,
                    policies,
                    CF_REGISTER_FLAG_MARK_IN_SYNC_ON_ROOT);
            }

            if (hr != 0 && (uint)hr != 0x8007018B)
            {
                throw new InvalidOperationException(
                    $"Failed to register Cloud Filter Sync Root for '{m_mountFolder}' (HRESULT: 0x{hr:X8}). " +
                    "Ensure target folder is on an NTFS/ReFS volume with Windows Cloud Files support.");
            }

            int connHr = CfConnectSyncRoot(
                m_mountFolder,
                callbackTable,
                IntPtr.Zero,
                CF_CONNECT_FLAG_NONE,
                out long connectionKey);

            if (connHr != 0)
            {
                throw new InvalidOperationException(
                    $"Failed to connect Cloud Filter Sync Root for '{m_mountFolder}' (HRESULT: 0x{connHr:X8}). " +
                    "Ensure target folder is on an NTFS volume with Windows Cloud Files support.");
            }

            m_connectionKey = connectionKey;
        }

        private void CreatePlaceholderTree()
        {
            // Group files by parent directory so CfCreatePlaceholders can be called per directory
            var dirs = new Dictionary<string, List<ArchiveEntryMeta>>(StringComparer.OrdinalIgnoreCase);

            foreach (var kvp in m_entries)
            {
                var meta = kvp.Value;
                string localRel = meta.RelativePath.Replace('/', Path.DirectorySeparatorChar);
                string fullPath = Path.Combine(m_mountFolder, localRel);

                if (meta.IsDir)
                {
                    Directory.CreateDirectory(fullPath);
                }
                else
                {
                    string dirPath = Path.GetDirectoryName(fullPath) ?? m_mountFolder;
                    if (!Directory.Exists(dirPath))
                    {
                        Directory.CreateDirectory(dirPath);
                    }

                    if (!dirs.TryGetValue(dirPath, out var list))
                    {
                        list = new List<ArchiveEntryMeta>();
                        dirs[dirPath] = list;
                    }
                    list.Add(meta);
                }
            }

            var allocatedHandles = new List<IntPtr>();
            try
            {
                foreach (var kvp in dirs)
                {
                    string dirPath = kvp.Key;
                    var entriesInDir = kvp.Value;

                    var fileList = new List<CF_PLACEHOLDER_CREATE_INFO>(entriesInDir.Count);
                    foreach (var meta in entriesInDir)
                    {
                        string fileName = Path.GetFileName(meta.RelativePath.Replace('/', Path.DirectorySeparatorChar));
                        byte[] idBytes = Encoding.Unicode.GetBytes(meta.RelativePath);
                        IntPtr idPtr = Marshal.AllocHGlobal(idBytes.Length);
                        Marshal.Copy(idBytes, 0, idPtr, idBytes.Length);
                        allocatedHandles.Add(idPtr);

                        fileList.Add(new CF_PLACEHOLDER_CREATE_INFO
                        {
                            RelativeFileName = fileName,
                            FsMetadata = new CF_FS_METADATA
                            {
                                BasicInfo_FileAttributes = 0x00000080 /* FILE_ATTRIBUTE_NORMAL */,
                                FileSize = meta.Size,
                                BasicInfo_CreationTime = meta.LastModified.ToFileTimeUtc(),
                                BasicInfo_LastWriteTime = meta.LastModified.ToFileTimeUtc(),
                                BasicInfo_LastAccessTime = meta.LastModified.ToFileTimeUtc(),
                                BasicInfo_ChangeTime = meta.LastModified.ToFileTimeUtc()
                            },
                            FileIdentity = idPtr,
                            FileIdentityLength = (uint)idBytes.Length,
                            Flags = 0
                        });
                    }

                    if (fileList.Count > 0)
                    {
                        var arr = fileList.ToArray();
                        int hr = CfCreatePlaceholders(dirPath, arr, (uint)arr.Length, CF_CREATE_FLAG_NONE, out uint processed);
                        if (hr != 0)
                        {
                            Debug.WriteLine($"CfCreatePlaceholders warning in '{dirPath}': HRESULT 0x{hr:X8}, processed {processed}/{arr.Length}");
                        }
                    }
                }
            }
            finally
            {
                foreach (var ptr in allocatedHandles)
                {
                    try { Marshal.FreeHGlobal(ptr); } catch { }
                }
            }
        }

        private void OnFetchData(IntPtr callbackInfoPtr, IntPtr callbackParametersPtr)
        {
            try
            {
                var info = Marshal.PtrToStructure<CF_CALLBACK_INFO_HEADER>(callbackInfoPtr);
                var fetchParams = Marshal.PtrToStructure<CF_CALLBACK_FETCH_DATA_PARAMS>(callbackParametersPtr);

                string relativePath = "";
                if (info.FileIdentity != IntPtr.Zero && info.FileIdentityLength > 0)
                {
                    byte[] idBytes = new byte[info.FileIdentityLength];
                    Marshal.Copy(info.FileIdentity, idBytes, 0, (int)info.FileIdentityLength);
                    relativePath = Encoding.Unicode.GetString(idBytes).TrimEnd('\0');
                }

                if (string.IsNullOrEmpty(relativePath) && info.NormalizedPath != IntPtr.Zero)
                {
                    string norm = Marshal.PtrToStringUni(info.NormalizedPath) ?? "";
                    if (norm.StartsWith(m_mountFolder, StringComparison.OrdinalIgnoreCase))
                    {
                        relativePath = norm.Substring(m_mountFolder.Length).TrimStart('\\').Replace('\\', '/');
                    }
                }

                byte[]? fileBytes = GetOrDecompressFileBytes(relativePath);

                var opInfo = new CF_OPERATION_INFO
                {
                    StructSize = (uint)Marshal.SizeOf<CF_OPERATION_INFO>(),
                    Type = CF_OPERATION_TYPE_TRANSFER_DATA,
                    ConnectionKey = info.ConnectionKey,
                    TransferKey = info.TransferKey,
                    RequestKey = info.RequestKey
                };

                var opParams = new CF_OPERATION_PARAMETERS
                {
                    ParamSize = (uint)Marshal.SizeOf<CF_OPERATION_PARAMETERS>()
                };

                if (fileBytes != null && fileBytes.Length > 0)
                {
                    long reqOffset = fetchParams.RequiredFileOffset;
                    long reqLength = fetchParams.RequiredLength;

                    if (reqOffset < fileBytes.Length)
                    {
                        long chunkLen = Math.Min(reqLength, fileBytes.Length - reqOffset);
                        if (chunkLen <= 0) chunkLen = fileBytes.Length - reqOffset;

                        IntPtr unmanagedBuf = Marshal.AllocHGlobal((int)chunkLen);
                        try
                        {
                            Marshal.Copy(fileBytes, (int)reqOffset, unmanagedBuf, (int)chunkLen);
                            opParams.TransferData = new CF_OPERATION_TRANSFER_DATA
                            {
                                Flags = 0,
                                CompletionStatus = 0 /* STATUS_SUCCESS */,
                                Buffer = unmanagedBuf,
                                Offset = reqOffset,
                                Length = chunkLen
                            };

                            CfExecute(in opInfo, ref opParams);
                        }
                        finally
                        {
                            Marshal.FreeHGlobal(unmanagedBuf);
                        }
                        return;
                    }
                }

                // If file is empty or offset out of bounds, transfer 0 bytes with success
                opParams.TransferData = new CF_OPERATION_TRANSFER_DATA
                {
                    Flags = 0,
                    CompletionStatus = 0,
                    Buffer = IntPtr.Zero,
                    Offset = fetchParams.RequiredFileOffset,
                    Length = 0
                };
                CfExecute(in opInfo, ref opParams);
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[CloudFilter] Error handling FETCH_DATA: {ex.Message}");
            }
        }

        private void OnCancelFetchData(IntPtr callbackInfoPtr, IntPtr callbackParametersPtr)
        {
            // Fetch request cancelled by Windows (e.g. process closed handle)
            Debug.WriteLine("[CloudFilter] Windows cancelled FETCH_DATA operation.");
        }

        private byte[]? GetOrDecompressFileBytes(string relPath)
        {
            if (m_entries.TryGetValue(relPath, out var meta) && meta.CachedData != null)
            {
                return meta.CachedData;
            }

            // 1. Try ZipArchive
            if (m_archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
            {
                try
                {
                    using var zip = ZipFile.OpenRead(m_archivePath);
                    var entry = zip.GetEntry(relPath);
                    if (entry != null)
                    {
                        using var ms = new MemoryStream();
                        using var es = entry.Open();
                        es.CopyTo(ms);
                        byte[] data = ms.ToArray();
                        if (meta != null) meta.CachedData = data;
                        return data;
                    }
                }
                catch { }
            }

            // 2. Try UruNative preview / fast decode
            try
            {
                ulong targetSize = (ulong)Math.Max(meta?.Size ?? 0, 4096);
                var preview = UruNative.GetEntryPreview(m_archivePath, relPath, targetSize);
                if (!string.IsNullOrEmpty(preview.Base64Data))
                {
                    byte[] data = Convert.FromBase64String(preview.Base64Data);
                    if (meta != null) meta.CachedData = data;
                    return data;
                }
            }
            catch { }

            // 3. Fallback: Quick selective extract to temporary staging
            try
            {
                string tempDir = Path.Combine(Path.GetTempPath(), "URU", "CloudHydrate_" + Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(tempDir);
                UruNative.ExtractArchive(m_archivePath, tempDir);
                string onDisk = Path.Combine(tempDir, relPath.Replace('/', Path.DirectorySeparatorChar));
                if (File.Exists(onDisk))
                {
                    byte[] data = File.ReadAllBytes(onDisk);
                    Directory.Delete(tempDir, true);
                    if (meta != null) meta.CachedData = data;
                    return data;
                }
            }
            catch { }

            return Array.Empty<byte>();
        }

        public static UruCloudFilterMount Mount(string archivePath, string mountFolder, string? driveLetter = null)
        {
            string cleanFolder = Path.GetFullPath(mountFolder);
            if (s_activeMounts.TryGetValue(cleanFolder, out var existing))
            {
                existing.Dispose();
            }

            var mount = new UruCloudFilterMount(archivePath, cleanFolder, driveLetter);
            s_activeMounts[cleanFolder] = mount;
            if (!string.IsNullOrEmpty(mount.DriveLetter))
            {
                s_activeMounts[mount.DriveLetter] = mount;
            }
            return mount;
        }

        public static void Unmount(string mountPoint)
        {
            string clean = mountPoint.TrimEnd('\\');
            if (s_activeMounts.TryRemove(clean, out var mount))
            {
                mount.Dispose();
            }
            else
            {
                // Unregister sync root or drive mapping cleanly
                try { CfUnregisterSyncRoot(clean); } catch { }
                if (clean.Contains(':') && clean.Length <= 3)
                {
                    DefineDosDevice(DDD_REMOVE_DEFINITION, clean, null);
                }
            }
        }

        public static void UnmountAll()
        {
            foreach (var kvp in s_activeMounts)
            {
                kvp.Value.Dispose();
            }
            s_activeMounts.Clear();
        }

        public void Dispose()
        {
            if (m_disposed) return;
            m_disposed = true;

            try
            {
                if (m_connectionKey != 0)
                {
                    CfDisconnectSyncRoot(m_connectionKey);
                }
            }
            catch { }

            try
            {
                CfUnregisterSyncRoot(m_mountFolder);
            }
            catch { }

            if (!string.IsNullOrEmpty(m_driveLetter))
            {
                try
                {
                    DefineDosDevice(DDD_REMOVE_DEFINITION, m_driveLetter, null);
                }
                catch { }
            }

            if (m_callbackTableHandle.IsAllocated)
            {
                m_callbackTableHandle.Free();
            }

            try
            {
                if (Directory.Exists(m_mountFolder))
                {
                    Directory.Delete(m_mountFolder, true);
                }
            }
            catch { }
        }
    }
}

