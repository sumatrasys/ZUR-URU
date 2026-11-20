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
        public string CurrentVersion { get; set; } = "0.4.2-beta1";
        public string LatestVersion { get; set; } = "";
        public string ReleaseUrl { get; set; } = "https://github.com/sumatrasys/ZUR-URU/releases";
        public string ReleaseNotes { get; set; } = "";
        public string Message { get; set; } = "";
    }

    public static class UpdateChecker
    {
        public const string CurrentVersion = "0.4.2-beta1";
        private const string StaticVersionUrl = "https://sumatrasys.github.io/ZUR-URU/version.json";
        private const string ReleasesApiUrl = "https://api.github.com/repos/sumatrasys/ZUR-URU/releases/latest";
        private static readonly HttpClient s_httpClient = new HttpClient
        {
            Timeout = TimeSpan.FromSeconds(7)
        };

        static UpdateChecker()
        {
            s_httpClient.DefaultRequestHeaders.UserAgent.ParseAdd($"URU-Archiving-Suite-Updater/{CurrentVersion}");
            s_httpClient.DefaultRequestHeaders.Accept.ParseAdd("application/json");
        }

        public static async Task<UpdateResult> CheckForUpdatesAsync()
        {
            var result = new UpdateResult
            {
                CurrentVersion = CurrentVersion
            };

            // 1. Try primary static version endpoint (GitHub Pages CDN - fast, zero rate limit)
            try
            {
                using var response = await s_httpClient.GetAsync(StaticVersionUrl);
                if (response.IsSuccessStatusCode)
                {
                    string json = await response.Content.ReadAsStringAsync();
                    using var doc = JsonDocument.Parse(json);
                    var root = doc.RootElement;

                    string latestVer = root.TryGetProperty("latest_version", out var verElem) ? verElem.GetString() ?? "" : "";
                    string relUrl = root.TryGetProperty("release_url", out var urlElem) ? urlElem.GetString() ?? "" : "";
                    string summary = root.TryGetProperty("summary", out var sumElem) ? sumElem.GetString() ?? "" : "";

                    if (!string.IsNullOrWhiteSpace(latestVer))
                    {
                        return ProcessVersionResult(result, latestVer, relUrl, summary);
                    }
                }
            }
            catch
            {
                // Fall back to GitHub Releases API
            }

            // 2. Fallback to GitHub Releases REST API
            try
            {
                using var response = await s_httpClient.GetAsync(ReleasesApiUrl);
                if (!response.IsSuccessStatusCode)
                {
                    result.Success = false;
                    result.Message = $"Update server returned HTTP status: {response.StatusCode}";
                    return result;
                }

                string json = await response.Content.ReadAsStringAsync();
                using var doc = JsonDocument.Parse(json);
                var root = doc.RootElement;

                string tagName = root.TryGetProperty("tag_name", out var tagElem) ? tagElem.GetString() ?? "" : "";
                string htmlUrl = root.TryGetProperty("html_url", out var urlElem) ? urlElem.GetString() ?? "" : "";
                string body = root.TryGetProperty("body", out var bodyElem) ? bodyElem.GetString() ?? "" : "";

                return ProcessVersionResult(result, tagName, htmlUrl, body);
            }
            catch (Exception ex)
            {
                result.Success = false;
                result.Message = $"Could not connect to update servers: {ex.Message}";
                return result;
            }
        }

        private static UpdateResult ProcessVersionResult(UpdateResult result, string latestVer, string releaseUrl, string releaseNotes)
        {
            string cleanLatest = latestVer.Trim().TrimStart('v', 'V');
            string cleanCurrent = CurrentVersion.Trim().TrimStart('v', 'V');

            result.LatestVersion = cleanLatest;
            if (!string.IsNullOrEmpty(releaseUrl))
            {
                result.ReleaseUrl = releaseUrl;
            }
            result.ReleaseNotes = releaseNotes;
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

            // Record timestamp
            AppSettings.Current.LastUpdateCheckUtc = DateTime.UtcNow;
            AppSettings.Current.Save();

            return result;
        }

        public static bool IsNewer(string currentStr, string latestStr)
        {
            if (string.IsNullOrWhiteSpace(latestStr)) return false;

            try
            {
                // Separate base numeric version from pre-release suffix (e.g. 0.4.2-beta1 -> 0.4.2 and beta1)
                var (curBase, curSuffix) = ParseVersionParts(currentStr);
                var (latBase, latSuffix) = ParseVersionParts(latestStr);

                if (Version.TryParse(curBase, out var curV) && Version.TryParse(latBase, out var latV))
                {
                    if (latV > curV) return true;
                    if (latV < curV) return false;

                    // Bases are identical, compare suffixes:
                    // Empty suffix means official stable release (higher than any pre-release suffix)
                    if (string.IsNullOrEmpty(latSuffix) && !string.IsNullOrEmpty(curSuffix)) return true;
                    if (!string.IsNullOrEmpty(latSuffix) && string.IsNullOrEmpty(curSuffix)) return false;

                    return string.Compare(latSuffix, curSuffix, StringComparison.OrdinalIgnoreCase) > 0;
                }
            }
            catch { }

            return string.Compare(latestStr, currentStr, StringComparison.OrdinalIgnoreCase) > 0;
        }

        private static (string baseVer, string suffix) ParseVersionParts(string v)
        {
            v = v.Trim().TrimStart('v', 'V');
            int dashIdx = v.IndexOfAny(new[] { '-', '+' });
            if (dashIdx > 0)
            {
                return (v.Substring(0, dashIdx), v.Substring(dashIdx + 1));
            }
            return (v, "");
        }
    }
}
