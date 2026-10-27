/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Windows;

namespace UruApp.Models
{
    public class LanguageInfo
    {
        public string Code { get; set; } = "en-INT";
        public string DisplayName { get; set; } = "English (International)";
        public string NativeName { get; set; } = "English (Intl)";
        public string FilePath { get; set; } = "";

        public override string ToString() => DisplayName;
    }

    public class LanguageManager
    {
        private static LanguageManager? s_instance;
        public static LanguageManager Current => s_instance ??= new LanguageManager();

        public event EventHandler? LanguageChanged;

        private Dictionary<string, string> m_translations = new(StringComparer.OrdinalIgnoreCase);
        public LanguageInfo ActiveLanguage { get; private set; } = new LanguageInfo();

        public static string LanguagesDirectory
        {
            get
            {
                try
                {
                    string localDir = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "languages");
                    Directory.CreateDirectory(localDir);
                    return localDir;
                }
                catch
                {
                    string fallback = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU", "languages");
                    Directory.CreateDirectory(fallback);
                    return fallback;
                }
            }
        }

        private LanguageManager()
        {
            EnsureDefaultLanguageFiles();
        }

        public List<LanguageInfo> GetAvailableLanguages()
        {
            EnsureDefaultLanguageFiles();

            var list = new List<LanguageInfo>();
            try
            {
                string dir = LanguagesDirectory;
                if (Directory.Exists(dir))
                {
                    foreach (var file in Directory.GetFiles(dir, "*.json"))
                    {
                        try
                        {
                            string json = File.ReadAllText(file);
                            using var doc = JsonDocument.Parse(json);
                            var root = doc.RootElement;

                            string code = root.TryGetProperty("_LanguageCode", out var c) ? c.GetString() ?? Path.GetFileNameWithoutExtension(file) : Path.GetFileNameWithoutExtension(file);
                            string display = root.TryGetProperty("_LanguageDisplayName", out var d) ? d.GetString() ?? code : code;
                            string native = root.TryGetProperty("_LanguageNativeName", out var n) ? n.GetString() ?? display : display;

                            list.Add(new LanguageInfo
                            {
                                Code = code,
                                DisplayName = display,
                                NativeName = native,
                                FilePath = file
                            });
                        }
                        catch { }
                    }
                }
            }
            catch { }

            if (list.Count == 0)
            {
                list.Add(new LanguageInfo
                {
                    Code = "en-INT",
                    DisplayName = "English (International)",
                    NativeName = "English (Intl)"
                });
            }

            return list.OrderBy(l => l.DisplayName).ToList();
        }

        public void InitializeFromSettings()
        {
            string savedCode = AppSettings.Current.Language;
            if (string.IsNullOrWhiteSpace(savedCode)) savedCode = "en-INT";
            SetLanguage(savedCode);
        }

        public bool SetLanguage(string langCodeOrName)
        {
            var langs = GetAvailableLanguages();
            var target = langs.FirstOrDefault(l =>
                l.Code.Equals(langCodeOrName, StringComparison.OrdinalIgnoreCase) ||
                l.DisplayName.Equals(langCodeOrName, StringComparison.OrdinalIgnoreCase));

            if (target == null)
            {
                target = langs.FirstOrDefault(l => l.Code.Equals("en-INT", StringComparison.OrdinalIgnoreCase))
                      ?? langs.FirstOrDefault(l => l.DisplayName.Contains("International", StringComparison.OrdinalIgnoreCase))
                      ?? langs.FirstOrDefault(l => l.Code.StartsWith("en", StringComparison.OrdinalIgnoreCase))
                      ?? langs.FirstOrDefault();
            }

            if (target != null && File.Exists(target.FilePath))
            {
                try
                {
                    string json = File.ReadAllText(target.FilePath);
                    var dict = JsonSerializer.Deserialize<Dictionary<string, string>>(json);
                    if (dict != null)
                    {
                        m_translations = new Dictionary<string, string>(dict, StringComparer.OrdinalIgnoreCase);
                        ActiveLanguage = target;
                        AppSettings.Current.Language = target.Code;

                        // Expose strings directly into Application resources for live bindings
                        foreach (var kvp in m_translations)
                        {
                            Application.Current.Resources[kvp.Key] = kvp.Value;
                        }

                        LanguageChanged?.Invoke(this, EventArgs.Empty);
                        return true;
                    }
                }
                catch { }
            }

            return false;
        }

        public string T(string key, string fallback = "")
        {
            if (m_translations.TryGetValue(key, out var val) && !string.IsNullOrEmpty(val))
            {
                return val;
            }
            return string.IsNullOrEmpty(fallback) ? key : fallback;
        }

        public static void EnsureDefaultLanguageFiles()
        {
            try
            {
                string dir = LanguagesDirectory;
                Directory.CreateDirectory(dir);

                // If languages directory is missing core files, generate them
                string enIntPath = Path.Combine(dir, "en-INT.json");
                if (!File.Exists(enIntPath))
                {
                    File.WriteAllText(enIntPath, LanguageDefinitions.GetEnglishInternational());
                }
                string enPath = Path.Combine(dir, "en-US.json");
                if (!File.Exists(enPath))
                {
                    File.WriteAllText(enPath, LanguageDefinitions.GetEnglish());
                }
                string esPath = Path.Combine(dir, "es-ES.json");
                if (!File.Exists(esPath))
                {
                    File.WriteAllText(esPath, LanguageDefinitions.GetSpanish());
                }
                string dePath = Path.Combine(dir, "de-DE.json");
                if (!File.Exists(dePath))
                {
                    File.WriteAllText(dePath, LanguageDefinitions.GetGerman());
                }
                string frPath = Path.Combine(dir, "fr-FR.json");
                if (!File.Exists(frPath))
                {
                    File.WriteAllText(frPath, LanguageDefinitions.GetFrench());
                }
                string jaPath = Path.Combine(dir, "ja-JP.json");
                if (!File.Exists(jaPath))
                {
                    File.WriteAllText(jaPath, LanguageDefinitions.GetJapanese());
                }
                string zhPath = Path.Combine(dir, "zh-CN.json");
                if (!File.Exists(zhPath))
                {
                    File.WriteAllText(zhPath, LanguageDefinitions.GetChinese());
                }
            }
            catch { }
        }
    }
}
