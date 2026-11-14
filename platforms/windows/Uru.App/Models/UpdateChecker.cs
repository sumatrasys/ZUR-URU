/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * URU Archiving Suite - Online Update Checker
 */

using System;
using System.Net.Http;
using System.Text.Json;
using System.Threading.Tasks;

namespace UruApp.Models
{
    public class UpdateResult
    {
        public bool Success { get; set; }
        public bool HasUpdate { get; set; }
        public string CurrentVersion { get; set; } = "0.3.0";
        public string LatestVersion { get; set; } = "";
        public string ReleaseUrl { get; set; } = "https://github.com/sumatrasys/ZUR-URU/releases";
        public string ReleaseNotes { get; set; } = "";
        public string Message { get; set; } = "";
    }

    public static class UpdateChecker
    {
        public const string CurrentVersion = "0.3.0";
        private const string ReleasesApiUrl = "https://api.github.com/repos/sumatrasys/ZUR-URU/releases/latest";
        private static readonly HttpClient s_httpClient = new HttpClient
        {
            Timeout = TimeSpan.FromSeconds(8)
        };

        static UpdateChecker()
        {
            s_httpClient.DefaultRequestHeaders.UserAgent.ParseAdd($"URU-Archiving-Suite-Updater/{CurrentVersion}");
            s_httpClient.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github.v3+json");
        }

        public static async Task<UpdateResult> CheckForUpdatesAsync()
        {
            var result = new UpdateResult
            {
                CurrentVersion = CurrentVersion
            };

            try
            {
                using var response = await s_httpClient.GetAsync(ReleasesApiUrl);
                if (!response.IsSuccessStatusCode)
                {
                    result.Success = false;
                    result.Message = $"Update server returned status: {response.StatusCode}";
                    return result;
                }

                string json = await response.Content.ReadAsStringAsync();
                using var doc = JsonDocument.Parse(json);
                var root = doc.RootElement;

                string tagName = root.TryGetProperty("tag_name", out var tagElem) ? tagElem.GetString() ?? "" : "";
                string htmlUrl = root.TryGetProperty("html_url", out var urlElem) ? urlElem.GetString() ?? "" : "";
                string body = root.TryGetProperty("body", out var bodyElem) ? bodyElem.GetString() ?? "" : "";

                string cleanLatest = tagName.Trim().TrimStart('v', 'V');
                string cleanCurrent = CurrentVersion.Trim().TrimStart('v', 'V');

                result.LatestVersion = cleanLatest;
                if (!string.IsNullOrEmpty(htmlUrl))
                {
                    result.ReleaseUrl = htmlUrl;
                }
                result.ReleaseNotes = body;
                result.Success = true;

                if (IsNewer(cleanCurrent, cleanLatest))
                {
                    result.HasUpdate = true;
                    result.Message = $"A newer version of URU is available (v{cleanLatest})!";
                }
                else
                {
                    result.HasUpdate = false;
                    result.Message = $"URU is up to date (v{CurrentVersion}).";
                }

                // Update timestamp
                AppSettings.Current.LastUpdateCheckUtc = DateTime.UtcNow;
                AppSettings.Current.Save();

                return result;
            }
            catch (Exception ex)
            {
                result.Success = false;
                result.Message = $"Could not check for updates: {ex.Message}";
                return result;
            }
        }

        private static bool IsNewer(string currentStr, string latestStr)
        {
            if (string.IsNullOrWhiteSpace(latestStr)) return false;

            if (Version.TryParse(currentStr, out var cur) && Version.TryParse(latestStr, out var lat))
            {
                return lat > cur;
            }

            // Fallback string compare
            return string.Compare(latestStr, currentStr, StringComparison.OrdinalIgnoreCase) > 0;
        }
    }
}
