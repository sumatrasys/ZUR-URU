/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * URU Archiving Suite - Online Update Checker
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Net.Http;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading.Tasks;

namespace UruApp.Models
{
    public class UpdateResult
    {
        public bool Success { get; set; }
        public bool HasUpdate { get; set; }
        public string CurrentVersion { get; set; } = UpdateChecker.CurrentVersion;
        public string LatestVersion { get; set; } = "";
        public string ReleaseUrl { get; set; } = "https://github.com/sumatrasys/ZUR-URU/releases";
        public string DownloadUrl { get; set; } = "";
        public string PackageName { get; set; } = "";
        public string ReleaseNotes { get; set; } = "";
        public string Message { get; set; } = "";

        /// <summary>
        /// Direct Windows installer URL when verified, otherwise the release page URL.
        /// </summary>
        public string PreferredActionUrl => !string.IsNullOrWhiteSpace(DownloadUrl) ? DownloadUrl : ReleaseUrl;
    }

    public static class UpdateChecker
    {
        public const string CurrentVersion = "0.4.2-beta1";

        // Query GitHub raw manifest first so custom-domain / GitHub Pages CNAME redirects cannot break JSON retrieval.
        private static readonly string[] StaticVersionUrls =
        {
            "https://raw.githubusercontent.com/sumatrasys/ZUR-URU/main/docs/version.json",
            "https://uru.sumatrasys.com/version.json",
            "https://sumatrasys.github.io/ZUR-URU/version.json"
        };

        // List releases rather than /releases/latest: the repo hosts multiple products (URU, ZUR Format, DungBeetle26)
        // and /releases/latest skips beta pre-releases, which causes unrelated tags (e.g. DungBeetle26 v0.7.1) to match.
        private const string ReleasesListApiUrl = "https://api.github.com/repos/sumatrasys/ZUR-URU/releases?per_page=25";

        private static readonly HttpClient s_httpClient = new HttpClient
        {
            Timeout = TimeSpan.FromSeconds(8)
        };

        static UpdateChecker()
        {
            s_httpClient.DefaultRequestHeaders.UserAgent.ParseAdd($"URU-Windows-GUI-Updater/{CurrentVersion}");
            s_httpClient.DefaultRequestHeaders.Accept.ParseAdd("application/json");
        }

        private static bool IsArm64Host => RuntimeInformation.OSArchitecture == Architecture.Arm64;

        public static async Task<UpdateResult> CheckForUpdatesAsync()
        {
            var result = new UpdateResult
            {
                CurrentVersion = CurrentVersion
            };

            // 1. Try static version manifests (zero API rate limit, explicit Windows package URLs)
            foreach (string manifestUrl in StaticVersionUrls)
            {
                try
                {
                    using var response = await s_httpClient.GetAsync(manifestUrl);
                    if (!response.IsSuccessStatusCode) continue;

                    string json = await response.Content.ReadAsStringAsync();
                    if (TryParseStaticManifest(json, result))
                    {
                        return result;
                    }
                }
                catch
                {
                    // Try next manifest endpoint
                }
            }

            // 2. Fallback to GitHub Releases API filtered strictly to Windows GUI installer assets
            try
            {
                using var request = new HttpRequestMessage(HttpMethod.Get, ReleasesListApiUrl);
                request.Headers.Accept.ParseAdd("application/vnd.github+json");

                using var response = await s_httpClient.SendAsync(request);
                if (!response.IsSuccessStatusCode)
                {
                    result.Success = false;
                    result.Message = $"Update server returned HTTP status: {response.StatusCode}";
                    return result;
                }

                string json = await response.Content.ReadAsStringAsync();
                if (TryParseGitHubReleases(json, result))
                {
                    return result;
                }

                result.Success = false;
                result.Message = "No matching Windows GUI release package was found on GitHub Releases.";
                return result;
            }
            catch (Exception ex)
            {
                result.Success = false;
                result.Message = $"Could not connect to update servers: {ex.Message}";
                return result;
            }
        }

        private static bool TryParseStaticManifest(string json, UpdateResult result)
        {
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            if (root.ValueKind != JsonValueKind.Object) return false;

            string latestVer = root.TryGetProperty("windows_gui_version", out var winVerElem)
                ? winVerElem.GetString() ?? ""
                : (root.TryGetProperty("latest_version", out var verElem) ? verElem.GetString() ?? "" : "");

            if (string.IsNullOrWhiteSpace(latestVer)) return false;

            string relUrl = root.TryGetProperty("release_url", out var urlElem) ? urlElem.GetString() ?? "" : "";
            string summary = root.TryGetProperty("summary", out var sumElem) ? sumElem.GetString() ?? "" : "";

            string downloadUrl = "";
            string packageName = "";

            if (root.TryGetProperty("packages", out var pkgs) && pkgs.ValueKind == JsonValueKind.Object)
            {
                string preferredKey = IsArm64Host ? "windows_arm64_setup" : "windows_x64_setup";
                string fallbackKey = IsArm64Host ? "windows_x64_setup" : "windows_arm64_setup";

                string candidate = "";
                if (pkgs.TryGetProperty(preferredKey, out var prefElem))
                {
                    candidate = prefElem.GetString() ?? "";
                }
                if (string.IsNullOrWhiteSpace(candidate) && pkgs.TryGetProperty(fallbackKey, out var fbElem))
                {
                    candidate = fbElem.GetString() ?? "";
                }

                if (IsValidWindowsPackageUrl(candidate))
                {
                    downloadUrl = candidate;
                    packageName = ExtractFileNameFromUrl(candidate);
                }
            }

            // Require either a valid Windows package URL or a valid URU release URL
            if (string.IsNullOrWhiteSpace(downloadUrl) && !IsValidReleasePageUrl(relUrl))
            {
                return false;
            }

            ProcessVersionResult(result, latestVer, relUrl, downloadUrl, packageName, summary);
            return true;
        }

        private static bool TryParseGitHubReleases(string json, UpdateResult result)
        {
            using var doc = JsonDocument.Parse(json);
            if (doc.RootElement.ValueKind != JsonValueKind.Array) return false;

            string bestVer = "";
            string bestRelUrl = "";
            string bestDownloadUrl = "";
            string bestPkgName = "";
            string bestNotes = "";

            foreach (var rel in doc.RootElement.EnumerateArray())
            {
                if (rel.TryGetProperty("draft", out var draftElem) && draftElem.ValueKind == JsonValueKind.True)
                {
                    continue;
                }

                string tagName = rel.TryGetProperty("tag_name", out var tagElem) ? tagElem.GetString() ?? "" : "";
                string htmlUrl = rel.TryGetProperty("html_url", out var urlElem) ? urlElem.GetString() ?? "" : "";
                string body = rel.TryGetProperty("body", out var bodyElem) ? bodyElem.GetString() ?? "" : "";

                if (string.IsNullOrWhiteSpace(tagName)) continue;
                if (!rel.TryGetProperty("assets", out var assetsElem) || assetsElem.ValueKind != JsonValueKind.Array)
                {
                    continue;
                }

                if (!TryFindWindowsGuiAsset(assetsElem, IsArm64Host, out string assetName, out string assetUrl))
                {
                    continue;
                }

                string cleanTag = tagName.Trim().TrimStart('v', 'V');
                if (string.IsNullOrEmpty(bestVer) || CompareVersions(cleanTag, bestVer) > 0)
                {
                    bestVer = cleanTag;
                    bestRelUrl = htmlUrl;
                    bestDownloadUrl = assetUrl;
                    bestPkgName = assetName;
                    bestNotes = body;
                }
            }

            if (string.IsNullOrEmpty(bestVer))
            {
                return false;
            }

            ProcessVersionResult(result, bestVer, bestRelUrl, bestDownloadUrl, bestPkgName, bestNotes);
            return true;
        }

        private static bool TryFindWindowsGuiAsset(JsonElement assetsElem, bool preferArm64, out string assetName, out string assetUrl)
        {
            assetName = "";
            assetUrl = "";
            int bestScore = int.MinValue;

            foreach (var asset in assetsElem.EnumerateArray())
            {
                string name = asset.TryGetProperty("name", out var nElem) ? nElem.GetString() ?? "" : "";
                string url = asset.TryGetProperty("browser_download_url", out var uElem) ? uElem.GetString() ?? "" : "";
                if (string.IsNullOrWhiteSpace(name) || string.IsNullOrWhiteSpace(url)) continue;

                string lower = name.ToLowerInvariant();

                // Exclude non-Windows, CLI-only, checksum, or benchmark corpus assets
                if (!lower.EndsWith(".exe", StringComparison.Ordinal) && !lower.EndsWith(".zip", StringComparison.Ordinal))
                    continue;
                if (lower.Contains("-cli-") || lower.Contains("dungbeetle") || lower.Contains("linux") || lower.Contains("macos") || lower.Contains("darwin"))
                    continue;

                bool isArm64Asset = lower.Contains("arm64") || lower.Contains("aarch64");
                bool isX64Asset = lower.Contains("x64") || lower.Contains("x86_64") || lower.Contains("win64");
                bool isWinAsset = lower.Contains("windows") || lower.Contains("win64") || lower.Contains("urusetup");
                bool isGuiInstaller = lower.Contains("setup") || lower.Contains("urusetup") || lower.Contains("-gui");

                if (!isWinAsset || !isGuiInstaller) continue;
                if (preferArm64 && !isArm64Asset) continue;
                if (!preferArm64 && !isX64Asset) continue;

                int score = 0;
                if (lower.EndsWith(".exe", StringComparison.Ordinal)) score += 100;
                if (lower.Contains("setup")) score += 50;
                if (lower.StartsWith("uru-", StringComparison.Ordinal)) score += 10;

                if (score > bestScore && IsValidWindowsPackageUrl(url))
                {
                    bestScore = score;
                    assetName = name;
                    assetUrl = url;
                }
            }

            return bestScore > int.MinValue;
        }

        private static bool IsValidWindowsPackageUrl(string url)
        {
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)) return false;
            if (!uri.Scheme.Equals(Uri.UriSchemeHttps, StringComparison.OrdinalIgnoreCase)) return false;
            string lower = url.ToLowerInvariant();
            if (lower.Contains("dungbeetle") || lower.Contains("linux") || lower.Contains("macos")) return false;
            return lower.Contains("windows") || lower.Contains("win64") || lower.Contains("urusetup");
        }

        private static bool IsValidReleasePageUrl(string url)
        {
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)) return false;
            if (!uri.Scheme.Equals(Uri.UriSchemeHttps, StringComparison.OrdinalIgnoreCase)) return false;
            return uri.Host.Equals("github.com", StringComparison.OrdinalIgnoreCase) &&
                   uri.AbsolutePath.Contains("/sumatrasys/ZUR-URU/releases", StringComparison.OrdinalIgnoreCase);
        }

        private static string ExtractFileNameFromUrl(string url)
        {
            try
            {
                var uri = new Uri(url);
                return Path.GetFileName(uri.LocalPath);
            }
            catch
            {
                return "";
            }
        }

        private static void ProcessVersionResult(
            UpdateResult result,
            string latestVer,
            string releaseUrl,
            string downloadUrl,
            string packageName,
            string releaseNotes)
        {
            string cleanLatest = latestVer.Trim().TrimStart('v', 'V');
            string cleanCurrent = CurrentVersion.Trim().TrimStart('v', 'V');

            result.LatestVersion = cleanLatest;
            if (IsValidReleasePageUrl(releaseUrl))
            {
                result.ReleaseUrl = releaseUrl;
            }
            result.DownloadUrl = downloadUrl;
            result.PackageName = packageName;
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
        }

        public static bool IsNewer(string currentStr, string latestStr)
        {
            if (string.IsNullOrWhiteSpace(latestStr)) return false;
            return CompareVersions(latestStr, currentStr) > 0;
        }

        /// <summary>
        /// Semantic version comparison supporting numeric pre-release suffixes (e.g. beta10 > beta2, stable > beta).
        /// Returns > 0 if versionA > versionB, < 0 if versionA < versionB, 0 if equal.
        /// </summary>
        public static int CompareVersions(string versionA, string versionB)
        {
            var (baseA, suffixA) = ParseVersionParts(versionA);
            var (baseB, suffixB) = ParseVersionParts(versionB);

            if (Version.TryParse(NormalizeBaseVersion(baseA), out var vA) &&
                Version.TryParse(NormalizeBaseVersion(baseB), out var vB))
            {
                int cmp = vA.CompareTo(vB);
                if (cmp != 0) return cmp;

                bool emptyA = string.IsNullOrEmpty(suffixA);
                bool emptyB = string.IsNullOrEmpty(suffixB);
                if (emptyA && !emptyB) return 1;
                if (!emptyA && emptyB) return -1;
                if (emptyA && emptyB) return 0;

                return ComparePreReleaseSuffixes(suffixA, suffixB);
            }

            return string.Compare(versionA, versionB, StringComparison.OrdinalIgnoreCase);
        }

        private static string NormalizeBaseVersion(string baseVer)
        {
            // System.Version requires at least Major.Minor
            return baseVer.Contains('.') ? baseVer : $"{baseVer}.0";
        }

        private static int ComparePreReleaseSuffixes(string a, string b)
        {
            var tokensA = TokenizePreRelease(a);
            var tokensB = TokenizePreRelease(b);
            int count = Math.Max(tokensA.Count, tokensB.Count);

            for (int i = 0; i < count; i++)
            {
                if (i >= tokensA.Count) return -1;
                if (i >= tokensB.Count) return 1;

                string tA = tokensA[i];
                string tB = tokensB[i];

                bool isNumA = int.TryParse(tA, out int nA);
                bool isNumB = int.TryParse(tB, out int nB);

                if (isNumA && isNumB)
                {
                    int c = nA.CompareTo(nB);
                    if (c != 0) return c;
                }
                else if (isNumA != isNumB)
                {
                    return isNumA ? -1 : 1;
                }
                else
                {
                    int c = string.Compare(tA, tB, StringComparison.OrdinalIgnoreCase);
                    if (c != 0) return c;
                }
            }

            return 0;
        }

        private static List<string> TokenizePreRelease(string suffix)
        {
            var tokens = new List<string>();
            foreach (Match m in Regex.Matches(suffix, @"[A-Za-z]+|\d+"))
            {
                tokens.Add(m.Value);
            }
            return tokens;
        }

        private static (string baseVer, string suffix) ParseVersionParts(string v)
        {
            v = v.Trim().TrimStart('v', 'V');
            int buildIdx = v.IndexOf('+');
            if (buildIdx >= 0)
            {
                v = v.Substring(0, buildIdx);
            }
            int dashIdx = v.IndexOf('-');
            if (dashIdx > 0)
            {
                return (v.Substring(0, dashIdx), v.Substring(dashIdx + 1));
            }
            return (v, "");
        }
    }
}
