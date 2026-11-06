/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Native Universal C-ABI Bindings
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using UruApp.Models;

namespace UruApp.Native
{
    public class ArchiveEntryDto
    {
        [JsonPropertyName("name")]
        public string Name { get; set; } = "";

        public string Method { get; set; } = "FastCDC+Zstd";

        [JsonPropertyName("uncompressed_size")]
        public ulong UncompressedSize { get; set; }

        [JsonPropertyName("compressed_size")]
        public ulong? CompressedSize { get; set; }

        [JsonPropertyName("is_dir")]
        public bool IsDir { get; set; }

        [JsonPropertyName("mode")]
        public uint? Mode { get; set; }

        [JsonPropertyName("attributes")]
        public List<List<string>>? Attributes { get; set; }

        [JsonPropertyName("puid")]
        public string? Puid { get; set; }

        [JsonPropertyName("format_name")]
        public string? FormatName { get; set; }

        [JsonPropertyName("risk_level")]
        public string? RiskLevel { get; set; }

        [JsonPropertyName("is_cloaked")]
        public bool IsCloaked { get; set; }

        [JsonPropertyName("is_polyglot")]
        public bool IsPolyglot { get; set; }

        [JsonPropertyName("compliance_notice")]
        public string? ComplianceNotice { get; set; }
    }

    public class PronomIdentificationDto
    {
        [JsonPropertyName("puid")]
        public string Puid { get; set; } = "";

        [JsonPropertyName("format_name")]
        public string FormatName { get; set; } = "";

        [JsonPropertyName("mime_type")]
        public string MimeType { get; set; } = "";

        [JsonPropertyName("category")]
        public string Category { get; set; } = "";

        [JsonPropertyName("risk_level")]
        public string RiskLevel { get; set; } = "";

        [JsonPropertyName("confidence")]
        public string Confidence { get; set; } = "";

        [JsonPropertyName("extension_mismatch")]
        public bool ExtensionMismatch { get; set; }

        [JsonPropertyName("is_cloaked")]
        public bool IsCloaked { get; set; }

        [JsonPropertyName("is_polyglot")]
        public bool IsPolyglot { get; set; }

        [JsonPropertyName("is_precompressed")]
        public bool IsPrecompressed { get; set; }

        [JsonPropertyName("recommended_codec")]
        public string RecommendedCodec { get; set; } = "";

        [JsonPropertyName("successor_puid")]
        public string? SuccessorPuid { get; set; }

        [JsonPropertyName("successor_name")]
        public string? SuccessorName { get; set; }

        [JsonPropertyName("slack_space_detected")]
        public bool SlackSpaceDetected { get; set; }

        [JsonPropertyName("slack_bytes_count")]
        public ulong SlackBytesCount { get; set; }
    }

    public class MigrationAdviceDto
    {
        [JsonPropertyName("file_name")]
        public string FileName { get; set; } = "";

        [JsonPropertyName("current_format")]
        public string CurrentFormat { get; set; } = "";

        [JsonPropertyName("current_puid")]
        public string CurrentPuid { get; set; } = "";

        [JsonPropertyName("risk_level")]
        public string RiskLevel { get; set; } = "";

        [JsonPropertyName("recommended_successor")]
        public string RecommendedSuccessor { get; set; } = "";

        [JsonPropertyName("reason")]
        public string Reason { get; set; } = "";
    }

    public class PreservationReportDto
    {
        [JsonPropertyName("health_score")]
        public uint HealthScore { get; set; }

        [JsonPropertyName("total_files")]
        public int TotalFiles { get; set; }

        [JsonPropertyName("low_risk_count")]
        public int LowRiskCount { get; set; }

        [JsonPropertyName("medium_risk_count")]
        public int MediumRiskCount { get; set; }

        [JsonPropertyName("high_risk_count")]
        public int HighRiskCount { get; set; }

        [JsonPropertyName("critical_risk_count")]
        public int CriticalRiskCount { get; set; }

        [JsonPropertyName("category_distribution")]
        public Dictionary<string, int> CategoryDistribution { get; set; } = new();

        [JsonPropertyName("migration_advisories")]
        public List<MigrationAdviceDto> MigrationAdvisories { get; set; } = new();
    }

    public class ComplianceAlertDto
    {
        [JsonPropertyName("severity")]
        public string Severity { get; set; } = "";

        [JsonPropertyName("title")]
        public string Title { get; set; } = "";

        [JsonPropertyName("description")]
        public string Description { get; set; } = "";

        [JsonPropertyName("affected_files")]
        public List<string> AffectedFiles { get; set; } = new();
    }

    public class ComplianceReportDto
    {
        [JsonPropertyName("total_files_scanned")]
        public int TotalFilesScanned { get; set; }

        [JsonPropertyName("hipaa_regulated_count")]
        public int HipaaRegulatedCount { get; set; }

        [JsonPropertyName("pii_databases_count")]
        public int PiiDatabasesCount { get; set; }

        [JsonPropertyName("email_discovery_count")]
        public int EmailDiscoveryCount { get; set; }

        [JsonPropertyName("crypto_secrets_count")]
        public int CryptoSecretsCount { get; set; }

        [JsonPropertyName("cloaked_threats_count")]
        public int CloakedThreatsCount { get; set; }

        [JsonPropertyName("alerts")]
        public List<ComplianceAlertDto> Alerts { get; set; } = new();

        [JsonPropertyName("is_compliant_for_unencrypted_storage")]
        public bool IsCompliantForUnencryptedStorage { get; set; }
    }

    public class ArchiveIntelligenceReportDto
    {
        [JsonPropertyName("archive_path")]
        public string ArchivePath { get; set; } = "";

        [JsonPropertyName("total_files")]
        public int TotalFiles { get; set; }

        [JsonPropertyName("total_uncompressed_bytes")]
        public ulong TotalUncompressedBytes { get; set; }

        [JsonPropertyName("preservation")]
        public PreservationReportDto Preservation { get; set; } = new();

        [JsonPropertyName("compliance")]
        public ComplianceReportDto Compliance { get; set; } = new();

        [JsonPropertyName("entries")]
        public List<ArchiveEntryDto> Entries { get; set; } = new();
    }

    public class CarvedFileDto
    {
        [JsonPropertyName("offset")]
        public ulong Offset { get; set; }

        [JsonPropertyName("length")]
        public ulong Length { get; set; }

        [JsonPropertyName("puid")]
        public string Puid { get; set; } = "";

        [JsonPropertyName("format_name")]
        public string FormatName { get; set; } = "";

        [JsonPropertyName("category")]
        public string Category { get; set; } = "";

        [JsonPropertyName("suggested_filename")]
        public string SuggestedFilename { get; set; } = "";

        [JsonPropertyName("is_complete")]
        public bool IsComplete { get; set; }

        [JsonIgnore]
        public string DisplaySize => ArchiveItem.FormatBytes(Length);
    }

    public class ArchiveEntryPreviewDto
    {
        [JsonPropertyName("name")]
        public string Name { get; set; } = "";

        [JsonIgnore]
        public string EntryName { get => Name; set => Name = value; }

        [JsonPropertyName("size")]
        public ulong Size { get; set; }

        [JsonIgnore]
        public ulong SizeBytes { get => Size; set => Size = value; }

        [JsonPropertyName("puid")]
        public string? Puid { get; set; }

        [JsonPropertyName("format_name")]
        public string? FormatName { get; set; }

        [JsonPropertyName("mime_type")]
        public string? MimeType { get; set; }

        [JsonPropertyName("risk_level")]
        public string? RiskLevel { get; set; }

        [JsonIgnore]
        public bool SecurityRisk
        {
            get => (!string.IsNullOrEmpty(RiskLevel) && RiskLevel.ToLowerInvariant() != "low" && RiskLevel.ToLowerInvariant() != "clean") || IsCloaked;
            set {}
        }

        [JsonIgnore]
        public string SecurityNotes
        {
            get => !string.IsNullOrEmpty(RiskLevel) ? RiskLevel : (IsCloaked ? "Cloaked executable" : "Clean");
            set {}
        }

        [JsonPropertyName("is_cloaked")]
        public bool IsCloaked { get; set; }

        [JsonPropertyName("is_text")]
        public bool IsText { get; set; }

        [JsonPropertyName("is_image")]
        public bool IsImage { get; set; }

        [JsonPropertyName("is_truncated")]
        public bool IsTruncated { get; set; }

        [JsonIgnore]
        public bool Truncated { get => IsTruncated; set => IsTruncated = value; }

        [JsonPropertyName("data_base64")]
        public string DataBase64 { get; set; } = "";

        [JsonIgnore]
        public string? Base64Data { get => DataBase64; set => DataBase64 = value ?? ""; }

        [JsonPropertyName("text_content")]
        public string? TextContent { get; set; }

        [JsonIgnore]
        public string DisplaySize => ArchiveItem.FormatBytes(Size);
    }

    public class ModifiedEntryDiffDto
    {
        [JsonPropertyName("name")]
        public string Name { get; set; } = "";

        [JsonPropertyName("size_a")]
        public ulong SizeA { get; set; }

        [JsonPropertyName("size_b")]
        public ulong SizeB { get; set; }

        [JsonPropertyName("size_delta")]
        public long SizeDelta { get; set; }

        [JsonPropertyName("puid_a")]
        public string? PuidA { get; set; }

        [JsonPropertyName("puid_b")]
        public string? PuidB { get; set; }

        [JsonPropertyName("is_format_migration")]
        public bool IsFormatMigration { get; set; }

        [JsonPropertyName("migration_note")]
        public string? MigrationNote { get; set; }

        [JsonIgnore]
        public string DisplaySizeA => ArchiveItem.FormatBytes(SizeA);

        [JsonIgnore]
        public string DisplaySizeB => ArchiveItem.FormatBytes(SizeB);

        [JsonIgnore]
        public string DisplayDelta => (SizeDelta >= 0 ? "+" : "") + ArchiveItem.FormatBytes((ulong)Math.Abs(SizeDelta));
    }

    public class ArchiveDiffReportDto
    {
        [JsonPropertyName("archive_a")]
        public string ArchiveA { get; set; } = "";

        [JsonPropertyName("archive_b")]
        public string ArchiveB { get; set; } = "";

        [JsonPropertyName("total_files_a")]
        public int TotalFilesA { get; set; }

        [JsonPropertyName("total_files_b")]
        public int TotalFilesB { get; set; }

        [JsonPropertyName("added_entries")]
        public List<ArchiveEntryDto> AddedEntries { get; set; } = new();

        [JsonPropertyName("removed_entries")]
        public List<ArchiveEntryDto> RemovedEntries { get; set; } = new();

        [JsonPropertyName("modified_entries")]
        public List<ModifiedEntryDiffDto> ModifiedEntries { get; set; } = new();

        [JsonPropertyName("unchanged_entries_count")]
        public int UnchangedEntriesCount { get; set; }

        [JsonPropertyName("total_bytes_a")]
        public ulong TotalBytesA { get; set; }

        [JsonPropertyName("total_bytes_b")]
        public ulong TotalBytesB { get; set; }

        [JsonPropertyName("net_byte_delta")]
        public long NetByteDelta { get; set; }

        [JsonPropertyName("content_similarity_percentage")]
        public double ContentSimilarityPercentage { get; set; }
    }

    public class VerifyResult
    {
        public bool Success { get; set; }
        public string RootHash { get; set; } = "";
        public string ErrorMessage { get; set; } = "";
    }

    public class EntropyResult
    {
        public bool Success { get; set; }
        public double GlobalEntropy { get; set; }
        public uint[] Buckets { get; set; } = Array.Empty<uint>();
        public string ErrorMessage { get; set; } = "";
    }

    public class ScrubReportDto
    {
        [JsonPropertyName("total_blocks")]
        public ulong TotalBlocks { get; set; }

        [JsonPropertyName("healthy_blocks")]
        public ulong HealthyBlocks { get; set; }

        [JsonPropertyName("corrupted_blocks")]
        public ulong CorruptedBlocks { get; set; }

        [JsonPropertyName("repaired_blocks")]
        public ulong RepairedBlocks { get; set; }

        [JsonPropertyName("unrecoverable_blocks")]
        public ulong UnrecoverableBlocks { get; set; }

        [JsonPropertyName("corrupted_offsets")]
        public List<ulong>? CorruptedOffsets { get; set; }

        [JsonPropertyName("repaired_offsets")]
        public List<ulong>? RepairedOffsets { get; set; }
    }

    public class CruftReportDto
    {
        [JsonPropertyName("total_bytes_pruned")]
        public ulong TotalBytesPruned { get; set; }

        [JsonPropertyName("total_files_pruned")]
        public ulong TotalFilesPruned { get; set; }

        [JsonPropertyName("total_dirs_pruned")]
        public ulong TotalDirsPruned { get; set; }

        [JsonPropertyName("candidates")]
        public List<CruftCandidateDto>? Candidates { get; set; }
    }

    public class CruftCandidateDto
    {
        [JsonPropertyName("path")]
        public string Path { get; set; } = "";

        [JsonPropertyName("is_dir")]
        public bool IsDir { get; set; }

        [JsonPropertyName("size_bytes")]
        public ulong SizeBytes { get; set; }

        [JsonPropertyName("tier")]
        public string Tier { get; set; } = "";

        [JsonPropertyName("reason")]
        public string Reason { get; set; } = "";

        [JsonPropertyName("anchor_verified")]
        public bool AnchorVerified { get; set; }
    }

    public static class UruNative
    {
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern bool DefineDosDevice(uint dwFlags, string lpDeviceName, string? lpTargetPath);

        [DllImport("mpr.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern int WNetCancelConnection2(string lpName, uint dwFlags, bool fForce);

        public static void CleanupDanglingVirtualDrives()
        {
            try
            {
                // Purge any orphan/stale virtual drive letters left by terminated WinFsp/ProjFS sessions
                foreach (char letter in "ZYXWVUTSR")
                {
                    string driveName = $"{letter}:";
                    try
                    {
                        var di = new DriveInfo(driveName);
                        if (!di.IsReady && (di.DriveType == DriveType.Network || di.DriveType == DriveType.Unknown))
                        {
                            WNetCancelConnection2(driveName, 0, true);
                            DefineDosDevice(0x00000002 /* DDD_REMOVE_DEFINITION */, driveName, null);
                        }
                    }
                    catch { }
                }
            }
            catch { }
        }
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern bool SetDllDirectory(string lpPathName);

        static UruNative()
        {
            try
            {
                // Ensure uru.dll is found in standard paths
                string appDir = AppDomain.CurrentDomain.BaseDirectory;
                if (File.Exists(Path.Combine(appDir, "uru.dll")))
                {
                    SetDllDirectory(appDir);
                }
                else if (File.Exists(@"C:\Program Files\URU\uru.dll"))
                {
                    SetDllDirectory(@"C:\Program Files\URU");
                }
                else if (File.Exists(@"C:\URU\uru.dll"))
                {
                    SetDllDirectory(@"C:\URU");
                }
            }
            catch { }
        }

        private const int URU_OK = 0;
        private const int URU_ERR_BUFFER_TOO_SMALL = -4;

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr uru_version();

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl)]
        private static extern int uru_probe_hardware_json(byte[] out_buf, UIntPtr out_buf_len);

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_extract(
            string archive_path,
            string out_dir,
            string? max_memory,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_create(
            string archive_path,
            string[] input_paths,
            UIntPtr input_count,
            string? codec,
            int level,
            string? sign_key_path,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_create_ex(
            string archive_path,
            string[] input_paths,
            UIntPtr input_count,
            string? codec,
            int level,
            byte parity,
            string? password,
            bool post_quantum,
            string? sign_key_path,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_is_post_quantum(string archive_path);

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_verify(
            string archive_path,
            string? pubkey_hex,
            byte[] out_root_hash,
            UIntPtr out_root_hash_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_entropy_analysis(
            string archive_path,
            out double out_entropy,
            uint[] out_buckets,
            UIntPtr bucket_count,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_list_json(
            string archive_path,
            byte[]? out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_pronom_identify_file(
            string file_path,
            byte[] out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_intelligence_audit(
            string archive_path,
            byte[] out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_forensic_carve(
            string damaged_archive_path,
            string salvage_dest_dir,
            byte[] out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_get_entry_preview(
            string archive_path,
            string entry_name,
            UIntPtr max_bytes,
            byte[] out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_semantic_diff(
            string archive_a,
            string archive_b,
            byte[] out_buf,
            UIntPtr out_buf_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_archive_create_sfx(
            string archive_path,
            string sfx_output_path,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_scrub_archive(
            string archive_path,
            [MarshalAs(UnmanagedType.I1)] bool repair,
            string? password,
            byte[] out_json_buf,
            UIntPtr out_json_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_slim_archive(
            string input_path,
            string output_path,
            byte[] out_json_buf,
            UIntPtr out_json_len,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_mount_archive(
            string archive_path,
            string mount_point,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_mount_cloud_url(
            string url,
            string mount_point,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_unmount_archive(
            string mount_point,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_is_projfs_supported();

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_mount_projfs(
            string archive_path,
            string mount_dir,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        [DllImport("uru.dll", CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
        private static extern int uru_vfs_unmount_projfs(
            string mount_dir,
            byte[] err_buf,
            UIntPtr err_buf_len
        );

        public static string GetVersion()
        {
            try
            {
                IntPtr ptr = uru_version();
                return ptr != IntPtr.Zero ? Marshal.PtrToStringAnsi(ptr) ?? "0.3.0" : "0.3.0";
            }
            catch (Exception ex)
            {
                return $"Unavailable ({ex.Message})";
            }
        }

        public static string ProbeHardwareRawJson()
        {
            byte[] buf = new byte[32768];
            int rc = uru_probe_hardware_json(buf, (UIntPtr)buf.Length);
            if (rc == URU_OK)
            {
                return Encoding.UTF8.GetString(buf).TrimEnd('\0');
            }
            return "{}";
        }

        public static List<ArchiveEntryDto> ListArchive(string archivePath)
        {
            byte[] errBuf = new byte[2048];

            // 1. Probe the required buffer size by passing null
            int requiredLen = uru_list_json(archivePath, null, UIntPtr.Zero, errBuf, (UIntPtr)errBuf.Length);
            if (requiredLen <= 0)
            {
                // Fallback to 16 MB buffer if size probe returns non-positive code
                requiredLen = 16 * 1024 * 1024;
            }

            // Allocate buffer with headroom (+ 8KB)
            byte[] buf = new byte[requiredLen + 8192];
            int rc = uru_list_json(archivePath, buf, (UIntPtr)buf.Length, errBuf, (UIntPtr)errBuf.Length);

            // Handle legacy uru.dll returning -4 (URU_ERR_BUFFER_TOO_SMALL) or required size > buf.Length
            if (rc > (int)buf.Length || rc == URU_ERR_BUFFER_TOO_SMALL)
            {
                int queryLen = uru_list_json(archivePath, null, UIntPtr.Zero, errBuf, (UIntPtr)errBuf.Length);
                int newSize = queryLen > 0 ? queryLen + 16384 : (int)buf.Length * 4;
                buf = new byte[newSize];
                rc = uru_list_json(archivePath, buf, (UIntPtr)buf.Length, errBuf, (UIntPtr)errBuf.Length);
            }

            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Failed to list archive (code {rc})" : errMsg);
            }

            string json = Encoding.UTF8.GetString(buf).TrimEnd('\0');
            return JsonSerializer.Deserialize<List<ArchiveEntryDto>>(json) ?? new List<ArchiveEntryDto>();
        }

        public static void CreateArchive(string targetArchive, string[] inputPaths, string? codec, int level, string? signKey)
        {
            CreateArchive(targetArchive, inputPaths, codec, level, 0, null, false, signKey);
        }

        public static void CreateArchive(
            string targetArchive,
            string[] inputPaths,
            string? codec,
            int level,
            byte parity = 0,
            string? password = null,
            bool postQuantum = false,
            string? signKey = null)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_create_ex(
                targetArchive,
                inputPaths,
                (UIntPtr)inputPaths.Length,
                codec,
                level,
                parity,
                password,
                postQuantum,
                signKey,
                errBuf,
                (UIntPtr)errBuf.Length
            );

            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Creation failed with code {rc}" : errMsg);
            }
        }

        public static bool IsArchivePostQuantum(string archivePath)
        {
            try
            {
                return uru_archive_is_post_quantum(archivePath) == 1;
            }
            catch
            {
                return false;
            }
        }

        public static void ExtractArchive(string archivePath, string destinationDir, string? maxMemory = null)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_extract(
                archivePath,
                destinationDir,
                maxMemory,
                errBuf,
                (UIntPtr)errBuf.Length
            );

            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Extraction failed with code {rc}" : errMsg);
            }
        }

        public static VerifyResult VerifyArchive(string archivePath, string? pubkeyHex = null)
        {
            byte[] rootHashBuf = new byte[128];
            byte[] errBuf = new byte[4096];

            int rc = uru_verify(
                archivePath,
                pubkeyHex,
                rootHashBuf,
                (UIntPtr)rootHashBuf.Length,
                errBuf,
                (UIntPtr)errBuf.Length
            );

            string hashStr = Encoding.UTF8.GetString(rootHashBuf).TrimEnd('\0');
            string errStr = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');

            return new VerifyResult
            {
                Success = (rc == URU_OK),
                RootHash = hashStr,
                ErrorMessage = errStr
            };
        }

        public static EntropyResult AnalyzeEntropy(string archivePath, int bucketCount = 64)
        {
            uint[] buckets = new uint[bucketCount];
            byte[] errBuf = new byte[2048];

            int rc = uru_entropy_analysis(
                archivePath,
                out double entropy,
                buckets,
                (UIntPtr)bucketCount,
                errBuf,
                (UIntPtr)errBuf.Length
            );

            return new EntropyResult
            {
                Success = (rc == URU_OK),
                GlobalEntropy = entropy,
                Buckets = buckets,
                ErrorMessage = Encoding.UTF8.GetString(errBuf).TrimEnd('\0')
            };
        }

        public static PronomIdentificationDto IdentifyFile(string filePath)
        {
            byte[] outBuf = new byte[32768];
            byte[] errBuf = new byte[2048];
            int rc = uru_pronom_identify_file(filePath, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"PRONOM identification failed ({rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<PronomIdentificationDto>(json) ?? new PronomIdentificationDto();
        }

        public static ArchiveIntelligenceReportDto AuditArchive(string archivePath)
        {
            byte[] outBuf = new byte[1048576]; // 1MB buffer
            byte[] errBuf = new byte[4096];
            int rc = uru_archive_intelligence_audit(archivePath, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > outBuf.Length)
            {
                outBuf = new byte[rc + 4096];
                rc = uru_archive_intelligence_audit(archivePath, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Archive intelligence audit failed ({rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<ArchiveIntelligenceReportDto>(json) ?? new ArchiveIntelligenceReportDto();
        }

        public static List<CarvedFileDto> ForensicCarve(string damagedArchive, string salvageDest)
        {
            byte[] outBuf = new byte[1048576]; // 1MB buffer
            byte[] errBuf = new byte[4096];
            int rc = uru_archive_forensic_carve(damagedArchive, salvageDest, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > outBuf.Length)
            {
                outBuf = new byte[rc + 4096];
                rc = uru_archive_forensic_carve(damagedArchive, salvageDest, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Forensic carving failed ({rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<List<CarvedFileDto>>(json) ?? new List<CarvedFileDto>();
        }

        public static ArchiveEntryPreviewDto GetEntryPreview(string archivePath, string entryName, ulong maxBytes = 4194304)
        {
            byte[] outBuf = new byte[8388608]; // 8MB buffer for base64/text
            byte[] errBuf = new byte[4096];
            int rc = uru_archive_get_entry_preview(archivePath, entryName, (UIntPtr)maxBytes, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > outBuf.Length)
            {
                outBuf = new byte[rc + 8192];
                rc = uru_archive_get_entry_preview(archivePath, entryName, (UIntPtr)maxBytes, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Preview generation failed ({rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<ArchiveEntryPreviewDto>(json) ?? new ArchiveEntryPreviewDto();
        }

        public static ArchiveDiffReportDto SemanticDiff(string archiveA, string archiveB)
        {
            byte[] outBuf = new byte[2097152]; // 2MB buffer
            byte[] errBuf = new byte[4096];
            int rc = uru_archive_semantic_diff(archiveA, archiveB, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > outBuf.Length)
            {
                outBuf = new byte[rc + 8192];
                rc = uru_archive_semantic_diff(archiveA, archiveB, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Archive semantic diff failed ({rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<ArchiveDiffReportDto>(json) ?? new ArchiveDiffReportDto();
        }

        public static void MountArchive(string archivePath, string mountPoint)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_vfs_mount_archive(archivePath, mountPoint, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"VFS mount failed ({rc})" : errMsg);
            }
        }

        public static void UnmountArchive(string mountPoint)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_vfs_unmount_archive(mountPoint, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"VFS unmount failed ({rc})" : errMsg);
            }
        }

        public static void CreateSfx(string archivePath, string sfxOutputPath)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_archive_create_sfx(archivePath, sfxOutputPath, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"SFX creation failed ({rc})" : errMsg);
            }
        }

        public static void MountCloudUrl(string url, string mountPoint)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_vfs_mount_cloud_url(url, mountPoint, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Cloud VFS mount failed ({rc})" : errMsg);
            }
        }

        public static bool IsProjFsSupported()
        {
            try
            {
                return uru_vfs_is_projfs_supported() != 0;
            }
            catch
            {
                return false;
            }
        }

        public static void MountProjFs(string archivePath, string mountDir)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_vfs_mount_projfs(archivePath, mountDir, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"ProjFS mount failed ({rc})" : errMsg);
            }
        }

        public static void UnmountProjFs(string mountDir)
        {
            byte[] errBuf = new byte[4096];
            int rc = uru_vfs_unmount_projfs(mountDir, errBuf, (UIntPtr)errBuf.Length);
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"ProjFS unmount failed ({rc})" : errMsg);
            }
        }

        public static ScrubReportDto ScrubArchive(string archivePath, bool repair = true, string? password = null)
        {
            byte[] outBuf = new byte[65536];
            byte[] errBuf = new byte[4096];
            int rc = uru_scrub_archive(archivePath, repair, password, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > (int)outBuf.Length)
            {
                outBuf = new byte[rc + 8192];
                rc = uru_scrub_archive(archivePath, repair, password, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Scrub operation failed (code {rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<ScrubReportDto>(json) ?? new ScrubReportDto();
        }

        public static CruftReportDto SlimArchive(string inputPath, string outputPath)
        {
            byte[] outBuf = new byte[262144];
            byte[] errBuf = new byte[4096];
            int rc = uru_slim_archive(inputPath, outputPath, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            if (rc > (int)outBuf.Length)
            {
                outBuf = new byte[rc + 16384];
                rc = uru_slim_archive(inputPath, outputPath, outBuf, (UIntPtr)outBuf.Length, errBuf, (UIntPtr)errBuf.Length);
            }
            if (rc != URU_OK)
            {
                string errMsg = Encoding.UTF8.GetString(errBuf).TrimEnd('\0');
                throw new Exception(string.IsNullOrWhiteSpace(errMsg) ? $"Cruft slimming failed (code {rc})" : errMsg);
            }
            string json = Encoding.UTF8.GetString(outBuf).TrimEnd('\0');
            return JsonSerializer.Deserialize<CruftReportDto>(json) ?? new CruftReportDto();
        }
    }
}
