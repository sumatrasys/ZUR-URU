/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.IO;
using System.Text.Json.Serialization;
using System.Windows;
using System.Windows.Media;

namespace UruApp.Models
{
    public class ArchiveItem
    {
        public string Name { get; set; } = "";
        public string FullPath { get; set; } = "";
        public bool IsDirectory { get; set; }
        public bool IsArchiveContainer { get; set; }
        public bool IsEstimatedTarget { get; set; }
        public ulong Size { get; set; }
        public ulong? CompressedSize { get; set; }
        public ulong? PackedSize { get => CompressedSize; set => CompressedSize = value; }
        public DateTime? Modified { get; set; }
        public string Attributes { get; set; } = "";
        public string Crc { get; set; } = "";
        public string Method { get; set; } = "FastCDC+Zstd";
        public bool IsEncrypted { get; set; }

        public string? Puid { get; set; }
        public string? FormatName { get; set; }
        public string? RiskLevel { get; set; }
        public bool IsCloaked { get; set; }
        public bool IsPolyglot { get; set; }
        public string? ComplianceNotice { get; set; }

        public string DisplaySize => IsDirectory ? (Size > 0 ? FormatBytes(Size) : "") : FormatBytes(Size);
        public string DisplayPacked
        {
            get
            {
                if (IsDirectory || !CompressedSize.HasValue) return "";
                if (IsEstimatedTarget) return $"~{FormatBytes(CompressedSize.Value)}";
                return FormatBytes(CompressedSize.Value);
            }
        }
        public string DisplayRatio
        {
            get
            {
                if (IsDirectory || Size == 0 || !CompressedSize.HasValue) return "";
                double ratio = (double)CompressedSize.Value / Size * 100.0;
                if (IsEstimatedTarget) return $"~{ratio:F1}%";
                return $"{ratio:F1}%";
            }
        }
        public string DisplayModified => Modified.HasValue ? Modified.Value.ToString("yyyy-MM-dd HH:mm:ss") : "";

        public string DisplayFormat
        {
            get
            {
                if (IsDirectory) return "File Folder";
                if (!string.IsNullOrEmpty(FormatName))
                {
                    return !string.IsNullOrEmpty(Puid) ? $"{FormatName} ({Puid})" : FormatName;
                }
                string ext = Path.GetExtension(Name);
                return string.IsNullOrEmpty(ext) ? "Binary Stream" : $"{ext.TrimStart('.').ToUpperInvariant()} File";
            }
        }

        public string DisplayStatus
        {
            get
            {
                if (IsCloaked) return "🚨 CLOAKED THREAT";
                if (!string.IsNullOrEmpty(ComplianceNotice)) return $"🔒 {ComplianceNotice}";
                if (RiskLevel == "High" || RiskLevel == "Critical") return "⚠️ Obsolete Format";
                return IsDirectory ? "" : "✔ Valid";
            }
        }

        public string StatusColorBrushKey
        {
            get
            {
                if (IsCloaked) return "RoseBrush";
                if (!string.IsNullOrEmpty(ComplianceNotice) || RiskLevel == "High") return "GoldBrush";
                return "EmeraldBrush";
            }
        }

        [JsonIgnore]
        public Brush StatusBrush
        {
            get
            {
                try
                {
                    if (Application.Current != null && Application.Current.Resources.Contains(StatusColorBrushKey))
                    {
                        return (Brush)Application.Current.FindResource(StatusColorBrushKey);
                    }
                }
                catch { }
                return Brushes.LightGray;
            }
        }

        public string IconPathKey
        {
            get
            {
                if (IsDirectory) return "PathIconFolder";
                string lower = Name.ToLowerInvariant();
                if (lower.EndsWith(".zur") || lower.EndsWith(".zip") || lower.EndsWith(".tar.zst") || lower.EndsWith(".tar.gz") || lower.EndsWith(".tar") || lower.EndsWith(".tgz"))
                {
                    return "PathIconArchiveBox";
                }
                return "PathIconFile";
            }
        }

        public string IconColorBrushKey
        {
            get
            {
                if (IsDirectory) return "GoldBrush";
                string lower = Name.ToLowerInvariant();
                if (lower.EndsWith(".zur")) return "GoldBrush";
                if (lower.EndsWith(".zip") || lower.EndsWith(".7z")) return "SkyBrush";
                if (lower.EndsWith(".exe") || lower.EndsWith(".dll")) return "EmeraldBrush";
                return "TextSecondaryBrush";
            }
        }

        public static string FormatBytes(ulong bytes)
        {
            if (bytes < 1024) return $"{bytes} B";
            double kb = bytes / 1024.0;
            if (kb < 1024) return $"{kb:F1} KB";
            double mb = kb / 1024.0;
            if (mb < 1024) return $"{mb:F1} MB";
            double gb = mb / 1024.0;
            return $"{gb:F2} GB";
        }
    }

    public class TreeNodeModel
    {
        public string Name { get; set; } = "";
        public string Path { get; set; } = "";
        public string IconPathKey { get; set; } = "PathIconFolder";
        public bool IsLoaded { get; set; } = false;
        public System.Collections.ObjectModel.ObservableCollection<TreeNodeModel> Children { get; set; } = new();
    }
}
