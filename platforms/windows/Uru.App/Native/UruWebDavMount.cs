/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Universal Driverless Ghost Mount Engine
 * In-Process Loopback WebDAV Server & Win32 Drive Letter Projection
 * Provides 100% Zero-Driver, Zero-Admin Virtual Drive Mount for Windows 10 & 11
 */

using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

namespace UruApp.Native
{
    public class UruWebDavMount : IDisposable
    {
        private static readonly ConcurrentDictionary<string, UruWebDavMount> s_activeMounts =
            new(StringComparer.OrdinalIgnoreCase);

        private readonly string m_archivePath;
        private readonly string m_driveLetter; // e.g. "Z:"
        private readonly int m_port;
        private readonly HttpListener m_listener;
        private readonly CancellationTokenSource m_cts;
        private readonly string m_cacheDir;

        // In-memory virtual filesystem tree
        private readonly HashSet<string> m_directories = new(StringComparer.OrdinalIgnoreCase);
        private readonly Dictionary<string, VfsFileInfo> m_files = new(StringComparer.OrdinalIgnoreCase);

        private class VfsFileInfo
        {
            public string RelativePath { get; set; } = "";
            public long Size { get; set; }
            public DateTime LastModified { get; set; } = DateTime.UtcNow;
            public string? CachedDiskPath { get; set; }
        }

        #region Win32 API Definitions

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Auto)]
        private struct NETRESOURCE
        {
            public int dwScope;
            public int dwType; // RESOURCETYPE_DISK = 1
            public int dwDisplayType;
            public int dwUsage;
            public string? lpLocalName;
            public string? lpRemoteName;
            public string? lpComment;
            public string? lpProvider;
        }

        private const int RESOURCETYPE_DISK = 0x00000001;
        private const int CONNECT_UPDATE_PROFILE = 0x00000001;

        [DllImport("mpr.dll", CharSet = CharSet.Auto)]
        private static extern int WNetAddConnection2(
            ref NETRESOURCE lpNetResource,
            string? lpPassword,
            string? lpUsername,
            int dwFlags);

        [DllImport("mpr.dll", CharSet = CharSet.Auto)]
        private static extern int WNetCancelConnection2(
            string lpName,
            int dwFlags,
            bool fForce);

        [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
        private static extern bool DefineDosDevice(uint dwFlags, string lpDeviceName, string? lpTargetPath);

        private const uint DDD_RAW_TARGET_PATH = 0x00000001;
        private const uint DDD_REMOVE_DEFINITION = 0x00000002;

        #endregion

        public string DriveLetter => m_driveLetter;
        public string ArchivePath => m_archivePath;
        public int Port => m_port;
        public bool IsRunning => m_listener.IsListening;

        private UruWebDavMount(string archivePath, string driveLetter)
        {
            m_archivePath = archivePath;
            m_driveLetter = driveLetter.TrimEnd('\\').ToUpperInvariant();
            if (!m_driveLetter.EndsWith(":")) m_driveLetter += ":";

            m_port = GetFreeTcpPort();
            m_cts = new CancellationTokenSource();
            m_cacheDir = Path.Combine(Path.GetTempPath(), "URU", "GhostMount_" + m_driveLetter.Trim(':') + "_" + m_port);
            Directory.CreateDirectory(m_cacheDir);

            IndexArchiveEntries();

            m_listener = new HttpListener();
            m_listener.Prefixes.Add($"http://127.0.0.1:{m_port}/");
            m_listener.Prefixes.Add($"http://localhost:{m_port}/");
        }

        private static int GetFreeTcpPort()
        {
            var tcp = new TcpListener(IPAddress.Loopback, 0);
            tcp.Start();
            int port = ((IPEndPoint)tcp.LocalEndpoint).Port;
            tcp.Stop();
            return port;
        }

        private void IndexArchiveEntries()
        {
            m_directories.Add("");

            try
            {
                var entries = UruNative.ListArchive(m_archivePath);
                foreach (var e in entries)
                {
                    string normalized = e.Name.Replace('\\', '/').Trim('/');
                    if (string.IsNullOrWhiteSpace(normalized)) continue;

                    if (e.IsDir)
                    {
                        RegisterDirectoryHierarchy(normalized);
                    }
                    else
                    {
                        int lastSlash = normalized.LastIndexOf('/');
                        if (lastSlash > 0)
                        {
                            RegisterDirectoryHierarchy(normalized.Substring(0, lastSlash));
                        }

                        m_files[normalized] = new VfsFileInfo
                        {
                            RelativePath = normalized,
                            Size = (long)e.UncompressedSize,
                            LastModified = DateTime.UtcNow
                        };
                    }
                }
            }
            catch
            {
                // Fallback for zip files if UruNative.ListArchive hits non-standard headers
                if (m_archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                {
                    try
                    {
                        using var zip = ZipFile.OpenRead(m_archivePath);
                        foreach (var e in zip.Entries)
                        {
                            string normalized = e.FullName.Replace('\\', '/').Trim('/');
                            if (string.IsNullOrWhiteSpace(normalized)) continue;

                            if (e.FullName.EndsWith("/") || e.FullName.EndsWith("\\"))
                            {
                                RegisterDirectoryHierarchy(normalized);
                            }
                            else
                            {
                                int lastSlash = normalized.LastIndexOf('/');
                                if (lastSlash > 0)
                                {
                                    RegisterDirectoryHierarchy(normalized.Substring(0, lastSlash));
                                }

                                m_files[normalized] = new VfsFileInfo
                                {
                                    RelativePath = normalized,
                                    Size = e.Length,
                                    LastModified = e.LastWriteTime.UtcDateTime
                                };
                            }
                        }
                    }
                    catch { }
                }
            }
        }

        private void RegisterDirectoryHierarchy(string dirPath)
        {
            string current = "";
            string[] parts = dirPath.Split('/', StringSplitOptions.RemoveEmptyEntries);
            foreach (var part in parts)
            {
                current = string.IsNullOrEmpty(current) ? part : current + "/" + part;
                m_directories.Add(current);
            }
        }

        public static UruWebDavMount Mount(string archivePath, string driveLetter)
        {
            string cleanLetter = driveLetter.TrimEnd('\\').ToUpperInvariant();
            if (!cleanLetter.EndsWith(":")) cleanLetter += ":";

            if (s_activeMounts.TryGetValue(cleanLetter, out var existing))
            {
                if (existing.IsRunning)
                {
                    throw new InvalidOperationException($"Drive {cleanLetter} is already active and mounted to {existing.ArchivePath}.");
                }
                existing.Dispose();
            }

            var server = new UruWebDavMount(archivePath, cleanLetter);
            try
            {
                server.Start();
                server.MapDriveLetter();
                s_activeMounts[cleanLetter] = server;
                return server;
            }
            catch
            {
                server.Dispose();
                throw;
            }
        }

        public static void Unmount(string driveLetter)
        {
            string cleanLetter = driveLetter.TrimEnd('\\').ToUpperInvariant();
            if (!cleanLetter.EndsWith(":")) cleanLetter += ":";

            if (s_activeMounts.TryRemove(cleanLetter, out var mount))
            {
                mount.Dispose();
            }
            else
            {
                // Force unmap drive letter if registered in Windows
                WNetCancelConnection2(cleanLetter, 0, true);
                DefineDosDevice(DDD_REMOVE_DEFINITION, cleanLetter, null);
            }
        }

        public static bool IsMounted(string driveLetter)
        {
            string cleanLetter = driveLetter.TrimEnd('\\').ToUpperInvariant();
            if (!cleanLetter.EndsWith(":")) cleanLetter += ":";
            return s_activeMounts.TryGetValue(cleanLetter, out var m) && m.IsRunning;
        }

        public static void UnmountAll()
        {
            foreach (var kvp in s_activeMounts)
            {
                kvp.Value.Dispose();
            }
            s_activeMounts.Clear();
        }

        private void Start()
        {
            m_listener.Start();
            Task.Run(ListenLoop, m_cts.Token);
        }

        private void MapDriveLetter()
        {
            // 1. Try Win32 WNetAddConnection2 with loopback WebClient syntax
            var nr = new NETRESOURCE
            {
                dwScope = 0,
                dwType = RESOURCETYPE_DISK,
                dwDisplayType = 0,
                dwUsage = 0,
                lpLocalName = m_driveLetter,
                lpRemoteName = $@"\\127.0.0.1@{m_port}\DavWWWRoot"
            };

            int rc = WNetAddConnection2(ref nr, null, null, 0);
            if (rc == 0) return;

            // 2. Try URI UNC syntax
            nr.lpRemoteName = $"http://127.0.0.1:{m_port}/";
            rc = WNetAddConnection2(ref nr, null, null, 0);
            if (rc == 0) return;

            // 3. Fallback: CLI 'net use'
            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = "net.exe",
                    Arguments = $"use {m_driveLetter} http://127.0.0.1:{m_port}/ /persistent:no",
                    CreateNoWindow = true,
                    UseShellExecute = false,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true
                };
                using var proc = Process.Start(psi);
                proc?.WaitForExit(3000);
                if (proc != null && proc.ExitCode == 0) return;
            }
            catch { }

            // 4. Fallback: DefineDosDevice onto staging cache folder
            if (DefineDosDevice(0, m_driveLetter, m_cacheDir))
            {
                // Materialize directory stubs into cache dir so Explorer tree renders
                MaterializeDirectoryStubs();
                return;
            }

            throw new InvalidOperationException(
                $"Failed to bind drive {m_driveLetter} to loopback WebDAV server (error code: {rc}). " +
                "Ensure WebClient service is active or pick another drive letter.");
        }

        private void MaterializeDirectoryStubs()
        {
            foreach (var d in m_directories)
            {
                if (string.IsNullOrEmpty(d)) continue;
                string dirOnDisk = Path.Combine(m_cacheDir, d.Replace('/', Path.DirectorySeparatorChar));
                Directory.CreateDirectory(dirOnDisk);
            }
        }

        private async Task ListenLoop()
        {
            while (!m_cts.IsCancellationRequested && m_listener.IsListening)
            {
                try
                {
                    var context = await m_listener.GetContextAsync();
                    _ = Task.Run(() => HandleRequest(context), m_cts.Token);
                }
                catch (HttpListenerException)
                {
                    break;
                }
                catch (ObjectDisposedException)
                {
                    break;
                }
                catch (Exception ex)
                {
                    Debug.WriteLine($"[WebDAV] Listener loop exception: {ex.Message}");
                }
            }
        }

        private void HandleRequest(HttpListenerContext ctx)
        {
            try
            {
                string method = ctx.Request.HttpMethod.ToUpperInvariant();
                string rawPath = ctx.Request.Url?.AbsolutePath ?? "/";
                string relPath = WebUtility.UrlDecode(rawPath).Trim('/');

                // Add standard WebDAV response headers
                ctx.Response.Headers.Add("DAV", "1, 2");
                ctx.Response.Headers.Add("MS-Author-Via", "DAV");
                ctx.Response.Headers.Add("Accept-Ranges", "bytes");

                switch (method)
                {
                    case "OPTIONS":
                        HandleOptions(ctx);
                        break;
                    case "PROPFIND":
                        HandlePropfind(ctx, relPath);
                        break;
                    case "HEAD":
                        HandleHead(ctx, relPath);
                        break;
                    case "GET":
                        HandleGet(ctx, relPath);
                        break;
                    default:
                        ctx.Response.StatusCode = (int)HttpStatusCode.MethodNotAllowed;
                        ctx.Response.Close();
                        break;
                }
            }
            catch (Exception ex)
            {
                try
                {
                    ctx.Response.StatusCode = (int)HttpStatusCode.InternalServerError;
                    byte[] err = Encoding.UTF8.GetBytes(ex.Message);
                    ctx.Response.OutputStream.Write(err, 0, err.Length);
                    ctx.Response.Close();
                }
                catch { }
            }
        }

        private void HandleOptions(HttpListenerContext ctx)
        {
            ctx.Response.StatusCode = (int)HttpStatusCode.OK;
            ctx.Response.Headers.Add("Allow", "GET, HEAD, OPTIONS, PROPFIND");
            ctx.Response.ContentLength64 = 0;
            ctx.Response.Close();
        }

        private void HandlePropfind(HttpListenerContext ctx, string relPath)
        {
            string depthHeader = ctx.Request.Headers["Depth"] ?? "1";
            int depth = (depthHeader == "0") ? 0 : 1;

            var sb = new StringBuilder();
            sb.AppendLine("<?xml version=\"1.0\" encoding=\"utf-8\" ?>");
            sb.AppendLine("<D:multistatus xmlns:D=\"DAV:\">");

            bool isDir = m_directories.Contains(relPath);
            bool isFile = m_files.ContainsKey(relPath);

            if (!isDir && !isFile)
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.NotFound;
                ctx.Response.Close();
                return;
            }

            // Self entry
            AppendPropfindEntry(sb, relPath, isDir, isFile ? m_files[relPath] : null);

            // Children if depth == 1 and target is directory
            if (isDir && depth == 1)
            {
                string prefix = string.IsNullOrEmpty(relPath) ? "" : relPath + "/";

                // Subdirectories (direct children only)
                foreach (var d in m_directories)
                {
                    if (string.IsNullOrEmpty(d) || d.Equals(relPath, StringComparison.OrdinalIgnoreCase)) continue;
                    if (d.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
                    {
                        string remainder = d.Substring(prefix.Length);
                        if (!remainder.Contains('/'))
                        {
                            AppendPropfindEntry(sb, d, true, null);
                        }
                    }
                }

                // Child files (direct children only)
                foreach (var kvp in m_files)
                {
                    string f = kvp.Key;
                    if (f.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
                    {
                        string remainder = f.Substring(prefix.Length);
                        if (!remainder.Contains('/'))
                        {
                            AppendPropfindEntry(sb, f, false, kvp.Value);
                        }
                    }
                }
            }

            sb.AppendLine("</D:multistatus>");
            byte[] bytes = Encoding.UTF8.GetBytes(sb.ToString());

            ctx.Response.StatusCode = 207; // Multi-Status
            ctx.Response.ContentType = "application/xml; charset=utf-8";
            ctx.Response.ContentLength64 = bytes.Length;
            ctx.Response.OutputStream.Write(bytes, 0, bytes.Length);
            ctx.Response.Close();
        }

        private void AppendPropfindEntry(StringBuilder sb, string relPath, bool isDir, VfsFileInfo? fileInfo)
        {
            string href = "/" + Uri.EscapeDataString(relPath).Replace("%2F", "/");
            if (isDir && !href.EndsWith("/")) href += "/";

            string displayName = Path.GetFileName(relPath);
            if (string.IsNullOrEmpty(displayName)) displayName = "/";

            sb.AppendLine("  <D:response>");
            sb.AppendLine($"    <D:href>{href}</D:href>");
            sb.AppendLine("    <D:propstat>");
            sb.AppendLine("      <D:prop>");
            sb.AppendLine($"        <D:displayname>{WebUtility.HtmlEncode(displayName)}</D:displayname>");

            if (isDir)
            {
                sb.AppendLine("        <D:resourcetype><D:collection/></D:resourcetype>");
            }
            else
            {
                sb.AppendLine("        <D:resourcetype/>");
                long size = fileInfo?.Size ?? 0;
                sb.AppendLine($"        <D:getcontentlength>{size}</D:getcontentlength>");
                DateTime lastMod = fileInfo?.LastModified ?? DateTime.UtcNow;
                sb.AppendLine($"        <D:getlastmodified>{lastMod:R}</D:getlastmodified>");
                sb.AppendLine("        <D:getcontenttype>application/octet-stream</D:getcontenttype>");
            }

            sb.AppendLine("      </D:prop>");
            sb.AppendLine("      <D:status>HTTP/1.1 200 OK</D:status>");
            sb.AppendLine("    </D:propstat>");
            sb.AppendLine("  </D:response>");
        }

        private void HandleHead(HttpListenerContext ctx, string relPath)
        {
            if (m_files.TryGetValue(relPath, out var info))
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.OK;
                ctx.Response.ContentType = "application/octet-stream";
                ctx.Response.ContentLength64 = info.Size;
                ctx.Response.Headers.Add("Last-Modified", info.LastModified.ToString("R"));
                ctx.Response.Close();
            }
            else if (m_directories.Contains(relPath))
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.OK;
                ctx.Response.ContentType = "httpd/unix-directory";
                ctx.Response.ContentLength64 = 0;
                ctx.Response.Close();
            }
            else
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.NotFound;
                ctx.Response.Close();
            }
        }

        private void HandleGet(HttpListenerContext ctx, string relPath)
        {
            if (!m_files.TryGetValue(relPath, out var info))
            {
                if (m_directories.Contains(relPath))
                {
                    HandlePropfind(ctx, relPath);
                    return;
                }

                ctx.Response.StatusCode = (int)HttpStatusCode.NotFound;
                ctx.Response.Close();
                return;
            }

            // Materialize or stream entry bytes
            string diskPath = EnsureFileOnDisk(info);
            if (!File.Exists(diskPath))
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.InternalServerError;
                ctx.Response.Close();
                return;
            }

            using var fs = File.OpenRead(diskPath);
            long totalLen = fs.Length;
            long start = 0;
            long end = totalLen - 1;
            bool isPartial = false;

            // Handle HTTP Range header for streaming & media playback
            string rangeHeader = ctx.Request.Headers["Range"] ?? "";
            if (!string.IsNullOrEmpty(rangeHeader) && rangeHeader.StartsWith("bytes="))
            {
                string[] parts = rangeHeader.Substring(6).Split('-');
                if (long.TryParse(parts[0], out long rStart))
                {
                    start = rStart;
                }
                if (parts.Length > 1 && long.TryParse(parts[1], out long rEnd))
                {
                    end = rEnd;
                }
                isPartial = true;
            }

            long contentLength = Math.Max(0, end - start + 1);
            ctx.Response.ContentType = GetMimeType(diskPath);
            ctx.Response.Headers.Add("Last-Modified", info.LastModified.ToString("R"));

            if (isPartial)
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.PartialContent;
                ctx.Response.Headers.Add("Content-Range", $"bytes {start}-{end}/{totalLen}");
            }
            else
            {
                ctx.Response.StatusCode = (int)HttpStatusCode.OK;
            }

            ctx.Response.ContentLength64 = contentLength;

            fs.Seek(start, SeekOrigin.Begin);
            byte[] buffer = new byte[65536];
            long bytesRemaining = contentLength;

            while (bytesRemaining > 0)
            {
                int read = fs.Read(buffer, 0, (int)Math.Min(buffer.Length, bytesRemaining));
                if (read <= 0) break;
                ctx.Response.OutputStream.Write(buffer, 0, read);
                bytesRemaining -= read;
            }

            ctx.Response.Close();
        }

        private string EnsureFileOnDisk(VfsFileInfo info)
        {
            if (!string.IsNullOrEmpty(info.CachedDiskPath) && File.Exists(info.CachedDiskPath))
            {
                return info.CachedDiskPath;
            }

            string targetPath = Path.Combine(m_cacheDir, info.RelativePath.Replace('/', Path.DirectorySeparatorChar));
            string? dir = Path.GetDirectoryName(targetPath);
            if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);

            if (File.Exists(targetPath) && new FileInfo(targetPath).Length == info.Size)
            {
                info.CachedDiskPath = targetPath;
                return targetPath;
            }

            // Extract on-demand
            if (m_archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
            {
                try
                {
                    using var zip = ZipFile.OpenRead(m_archivePath);
                    var entry = zip.GetEntry(info.RelativePath);
                    if (entry != null)
                    {
                        entry.ExtractToFile(targetPath, true);
                        info.CachedDiskPath = targetPath;
                        return targetPath;
                    }
                }
                catch { }
            }

            // Fallback for .zur and other archive formats via UruNative Preview or Extract
            try
            {
                var preview = UruNative.GetEntryPreview(m_archivePath, info.RelativePath, (ulong)Math.Max(info.Size, 1024));
                if (!string.IsNullOrEmpty(preview.Base64Data))
                {
                    byte[] raw = Convert.FromBase64String(preview.Base64Data);
                    File.WriteAllBytes(targetPath, raw);
                    info.CachedDiskPath = targetPath;
                    return targetPath;
                }
            }
            catch { }

            // If single entry preview was truncated or failed, perform quick isolated extract
            try
            {
                string tempSingleDir = Path.Combine(m_cacheDir, "_single_" + Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(tempSingleDir);
                UruNative.ExtractArchive(m_archivePath, tempSingleDir);
                string extracted = Path.Combine(tempSingleDir, info.RelativePath.Replace('/', Path.DirectorySeparatorChar));
                if (File.Exists(extracted))
                {
                    File.Copy(extracted, targetPath, true);
                    Directory.Delete(tempSingleDir, true);
                    info.CachedDiskPath = targetPath;
                    return targetPath;
                }
            }
            catch { }

            // If empty file, create it
            if (!File.Exists(targetPath))
            {
                File.WriteAllBytes(targetPath, Array.Empty<byte>());
            }

            info.CachedDiskPath = targetPath;
            return targetPath;
        }

        private static string GetMimeType(string path)
        {
            string ext = Path.GetExtension(path).ToLowerInvariant();
            return ext switch
            {
                ".txt" => "text/plain",
                ".pdf" => "application/pdf",
                ".png" => "image/png",
                ".jpg" or ".jpeg" => "image/jpeg",
                ".gif" => "image/gif",
                ".mp4" => "video/mp4",
                ".mkv" => "video/x-matroska",
                ".mp3" => "audio/mpeg",
                ".wav" => "audio/wav",
                ".zip" => "application/zip",
                ".docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                ".xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                _ => "application/octet-stream"
            };
        }

        public void Dispose()
        {
            try
            {
                m_cts.Cancel();
            }
            catch { }

            try
            {
                WNetCancelConnection2(m_driveLetter, 0, true);
            }
            catch { }

            try
            {
                DefineDosDevice(DDD_REMOVE_DEFINITION, m_driveLetter, null);
            }
            catch { }

            try
            {
                m_listener.Stop();
                m_listener.Close();
            }
            catch { }

            try
            {
                if (Directory.Exists(m_cacheDir))
                {
                    Directory.Delete(m_cacheDir, true);
                }
            }
            catch { }

            m_cts.Dispose();
        }
    }
}
