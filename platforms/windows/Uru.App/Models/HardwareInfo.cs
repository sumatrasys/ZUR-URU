/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace UruApp.Models
{
    public class HardwareTopologyDto
    {
        [JsonPropertyName("os")]
        public string Os { get; set; } = "";

        [JsonPropertyName("arch")]
        public string Arch { get; set; } = "";

        [JsonPropertyName("logical_cores")]
        public int LogicalCores { get; set; }

        [JsonPropertyName("total_ram_bytes")]
        public ulong TotalRamBytes { get; set; }

        [JsonPropertyName("available_ram_bytes")]
        public ulong AvailableRamBytes { get; set; }

        [JsonPropertyName("simd_extensions")]
        public List<string> SimdExtensions { get; set; } = new();

        [JsonPropertyName("gpu_detected")]
        public string? GpuDetected { get; set; }
    }
}
