/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Theme Engine & DWM Window Caption Manager
 */

using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using Microsoft.Win32;

namespace UruApp.Models
{
    public enum AppTheme
    {
        ObsidianGold,     // Default Dark + Gold
        MidnightEmerald,  // Navy Blue + Emerald Green
        CyberpunkPurple,  // Deep Violet + Neon Magenta
        TitaniumSilver,   // Modern Crisp Light Mode
        SolarGold,        // Warm Golden Amber Light Mode
        SlateGraphite,    // Industrial Slate Greyish Mode
        SunsetOrange,     // Molten Copper & Orange Dark Mode
        MatrixGreen,      // Secret 1999 Phosphor Matrix Green Mode
        SystemDefault     // Sync with Windows Light/Dark setting
    }

    public static class ThemeManager
    {
        [DllImport("dwmapi.dll")]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        private const int DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1 = 19;
        private const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
        private const int DWMWA_CAPTION_COLOR = 35;
        private const int DWMWA_TEXT_COLOR = 36;

        public static AppTheme CurrentTheme { get; private set; } = AppTheme.ObsidianGold;

        private static string GetThemeFilePath()
        {
            try
            {
                string appDir = AppDomain.CurrentDomain.BaseDirectory;
                string localFile = Path.Combine(appDir, "theme.txt");
                if (File.Exists(localFile)) return localFile;

                string probe = Path.Combine(appDir, ".probe_theme");
                File.WriteAllText(probe, "1");
                File.Delete(probe);
                return localFile;
            }
            catch
            {
                string settingsDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
                Directory.CreateDirectory(settingsDir);
                return Path.Combine(settingsDir, "theme.txt");
            }
        }

        public static AppTheme LoadSavedTheme()
        {
            try
            {
                string themeFile = GetThemeFilePath();
                if (File.Exists(themeFile))
                {
                    string name = File.ReadAllText(themeFile).Trim();
                    if (Enum.TryParse<AppTheme>(name, true, out var t))
                    {
                        return t;
                    }
                }
            }
            catch { }
            return AppTheme.ObsidianGold;
        }

        public static void SaveTheme(AppTheme theme)
        {
            try
            {
                string themeFile = GetThemeFilePath();
                File.WriteAllText(themeFile, theme.ToString());
            }
            catch { }
        }

        public static bool IsWindowsInLightTheme()
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
                if (key != null)
                {
                    object? val = key.GetValue("AppsUseLightTheme");
                    if (val is int intVal && intVal == 1) return true;
                }
            }
            catch { }
            return false;
        }

        public static void ApplyTheme(AppTheme theme, Window? window = null)
        {
            CurrentTheme = theme;
            SaveTheme(theme);

            AppTheme effective = theme;
            if (theme == AppTheme.SystemDefault)
            {
                effective = IsWindowsInLightTheme() ? AppTheme.TitaniumSilver : AppTheme.ObsidianGold;
            }

            var res = Application.Current.Resources;

            Color bgWindow, bgSidebar, bgCard, bgCardHover, bgInput, border, borderLight, textPrimary, textSecondary, textMuted, accent;
            bool isDark = true;

            switch (effective)
            {
                case AppTheme.MidnightEmerald:
                    bgWindow = Color.FromRgb(0x0b, 0x13, 0x20);
                    bgSidebar = Color.FromRgb(0x07, 0x0d, 0x18);
                    bgCard = Color.FromRgb(0x13, 0x1f, 0x33);
                    bgCardHover = Color.FromRgb(0x1c, 0x2c, 0x47);
                    bgInput = Color.FromRgb(0x07, 0x0e, 0x1a);
                    border = Color.FromRgb(0x1d, 0x30, 0x4f);
                    borderLight = Color.FromRgb(0x2d, 0x48, 0x73);
                    textPrimary = Color.FromRgb(0xf1, 0xf5, 0xf9);
                    textSecondary = Color.FromRgb(0x94, 0xa3, 0xb8);
                    textMuted = Color.FromRgb(0x64, 0x74, 0x8b);
                    accent = Color.FromRgb(0x10, 0xb9, 0x81); // Emerald Green
                    isDark = true;
                    break;

                case AppTheme.CyberpunkPurple:
                    bgWindow = Color.FromRgb(0x11, 0x0d, 0x22);
                    bgSidebar = Color.FromRgb(0x0a, 0x07, 0x16);
                    bgCard = Color.FromRgb(0x1c, 0x15, 0x38);
                    bgCardHover = Color.FromRgb(0x27, 0x1d, 0x4d);
                    bgInput = Color.FromRgb(0x09, 0x06, 0x15);
                    border = Color.FromRgb(0x2e, 0x22, 0x5a);
                    borderLight = Color.FromRgb(0x44, 0x33, 0x82);
                    textPrimary = Color.FromRgb(0xfa, 0xf5, 0xff);
                    textSecondary = Color.FromRgb(0xc0, 0x84, 0xfc);
                    textMuted = Color.FromRgb(0x7e, 0x56, 0xab);
                    accent = Color.FromRgb(0xec, 0x48, 0x99); // Neon Pink
                    isDark = true;
                    break;

                case AppTheme.TitaniumSilver: // Light Mode
                    bgWindow = Color.FromRgb(0xf8, 0xfa, 0xfc);
                    bgSidebar = Color.FromRgb(0xee, 0xf2, 0xf6);
                    bgCard = Color.FromRgb(0xff, 0xff, 0xff);
                    bgCardHover = Color.FromRgb(0xe2, 0xe8, 0xf0);
                    bgInput = Color.FromRgb(0xff, 0xff, 0xff);
                    border = Color.FromRgb(0xcb, 0xd5, 0xe1);
                    borderLight = Color.FromRgb(0x94, 0xa3, 0xb8);
                    textPrimary = Color.FromRgb(0x0f, 0x17, 0x2a);
                    textSecondary = Color.FromRgb(0x47, 0x55, 0x69);
                    textMuted = Color.FromRgb(0x94, 0xa3, 0xb8);
                    accent = Color.FromRgb(0x25, 0x63, 0xeb); // Royal Blue
                    isDark = false;
                    break;

                case AppTheme.SolarGold: // Golden Yellowish Light Mode
                    bgWindow = Color.FromRgb(0xfc, 0xfa, 0xf2); // Warm ivory champagne
                    bgSidebar = Color.FromRgb(0xf5, 0xee, 0xdc); // Warm golden cream
                    bgCard = Color.FromRgb(0xff, 0xff, 0xff);
                    bgCardHover = Color.FromRgb(0xee, 0xe4, 0xc8); // Soft golden glow hover
                    bgInput = Color.FromRgb(0xff, 0xff, 0xff);
                    border = Color.FromRgb(0xd4, 0xc7, 0xa3); // Warm golden sand border
                    borderLight = Color.FromRgb(0xe5, 0xdc, 0xc2);
                    textPrimary = Color.FromRgb(0x24, 0x1d, 0x0c); // Deep warm espresso text
                    textSecondary = Color.FromRgb(0x6e, 0x5d, 0x3b); // Warm hazelnut
                    textMuted = Color.FromRgb(0x99, 0x89, 0x64);
                    accent = Color.FromRgb(0xd9, 0x77, 0x06); // Radiant Golden Amber
                    isDark = false;
                    break;

                case AppTheme.SlateGraphite: // Industrial Greyish Mode
                    bgWindow = Color.FromRgb(0x1e, 0x20, 0x24); // Slate grey dark
                    bgSidebar = Color.FromRgb(0x17, 0x19, 0x1c); // Deep graphite
                    bgCard = Color.FromRgb(0x26, 0x29, 0x2f); // Elevated slate card
                    bgCardHover = Color.FromRgb(0x32, 0x36, 0x3e); // Steel hover
                    bgInput = Color.FromRgb(0x15, 0x16, 0x19);
                    border = Color.FromRgb(0x38, 0x3c, 0x46); // Subtle steel grey border
                    borderLight = Color.FromRgb(0x4c, 0x51, 0x5e);
                    textPrimary = Color.FromRgb(0xe5, 0xe7, 0xeb); // Cool platinum
                    textSecondary = Color.FromRgb(0x9c, 0xa3, 0xaf); // Medium neutral grey
                    textMuted = Color.FromRgb(0x6b, 0x72, 0x80);
                    accent = Color.FromRgb(0x94, 0xa3, 0xb8); // Brushed Titanium / Silver-Grey
                    isDark = true;
                    break;

                case AppTheme.SunsetOrange: // Molten Copper & Orange Dark Mode
                    bgWindow = Color.FromRgb(0x1a, 0x14, 0x12); // Midnight ember obsidian
                    bgSidebar = Color.FromRgb(0x13, 0x0e, 0x0b); // Deep espresso
                    bgCard = Color.FromRgb(0x24, 0x1b, 0x17); // Warm ember card
                    bgCardHover = Color.FromRgb(0x33, 0x25, 0x1f); // Terracotta hover
                    bgInput = Color.FromRgb(0x11, 0x0c, 0x09);
                    border = Color.FromRgb(0x3f, 0x2a, 0x20); // Warm russet border
                    borderLight = Color.FromRgb(0x57, 0x3b, 0x2d);
                    textPrimary = Color.FromRgb(0xff, 0xf7, 0xed); // Warm ivory
                    textSecondary = Color.FromRgb(0xfd, 0xba, 0x74); // Soft apricot
                    textMuted = Color.FromRgb(0xa1, 0x6e, 0x50);
                    accent = Color.FromRgb(0xf9, 0x73, 0x16); // Radiant Molten Blaze Orange
                    isDark = true;
                    break;

                case AppTheme.MatrixGreen: // Secret 1999 Phosphor Matrix Mode
                    bgWindow = Color.FromRgb(0x05, 0x0b, 0x05);
                    bgSidebar = Color.FromRgb(0x02, 0x06, 0x02);
                    bgCard = Color.FromRgb(0x08, 0x14, 0x08);
                    bgCardHover = Color.FromRgb(0x0d, 0x22, 0x0d);
                    bgInput = Color.FromRgb(0x02, 0x06, 0x02);
                    border = Color.FromRgb(0x00, 0x4d, 0x1a);
                    borderLight = Color.FromRgb(0x00, 0x80, 0x2b);
                    textPrimary = Color.FromRgb(0x00, 0xff, 0x41);
                    textSecondary = Color.FromRgb(0x00, 0xc8, 0x32);
                    textMuted = Color.FromRgb(0x00, 0x7a, 0x1e);
                    accent = Color.FromRgb(0x00, 0xff, 0x41);
                    isDark = true;
                    break;

                case AppTheme.ObsidianGold:
                default:
                    bgWindow = Color.FromRgb(0x18, 0x19, 0x1d);
                    bgSidebar = Color.FromRgb(0x13, 0x14, 0x17);
                    bgCard = Color.FromRgb(0x20, 0x22, 0x28);
                    bgCardHover = Color.FromRgb(0x29, 0x2c, 0x34);
                    bgInput = Color.FromRgb(0x12, 0x13, 0x16);
                    border = Color.FromRgb(0x2d, 0x31, 0x3b);
                    borderLight = Color.FromRgb(0x3b, 0x40, 0x4d);
                    textPrimary = Color.FromRgb(0xf3, 0xf4, 0xf6);
                    textSecondary = Color.FromRgb(0x9c, 0xa3, 0xaf);
                    textMuted = Color.FromRgb(0x6b, 0x72, 0x80);
                    accent = Color.FromRgb(0xf5, 0x9e, 0x0b); // Gold
                    isDark = true;
                    break;
            }

            Color accentHover, accentPressed;
            switch (effective)
            {
                case AppTheme.MidnightEmerald:
                    accentHover = Color.FromRgb(0x34, 0xd3, 0x99);
                    accentPressed = Color.FromRgb(0x05, 0x96, 0x69);
                    break;
                case AppTheme.CyberpunkPurple:
                    accentHover = Color.FromRgb(0xf4, 0x72, 0xb6);
                    accentPressed = Color.FromRgb(0xdb, 0x27, 0x77);
                    break;
                case AppTheme.TitaniumSilver:
                    accentHover = Color.FromRgb(0x3b, 0x82, 0xf6);
                    accentPressed = Color.FromRgb(0x1d, 0x4e, 0xd8);
                    break;
                case AppTheme.SolarGold:
                    accentHover = Color.FromRgb(0xf5, 0x9e, 0x0b);
                    accentPressed = Color.FromRgb(0xb4, 0x53, 0x09);
                    break;
                case AppTheme.SlateGraphite:
                    accentHover = Color.FromRgb(0xcb, 0xd5, 0xe1);
                    accentPressed = Color.FromRgb(0x64, 0x74, 0x8b);
                    break;
                case AppTheme.SunsetOrange:
                    accentHover = Color.FromRgb(0xfb, 0x92, 0x3c);
                    accentPressed = Color.FromRgb(0xc2, 0x41, 0x0c);
                    break;
                case AppTheme.ObsidianGold:
                default:
                    accentHover = Color.FromRgb(0xfb, 0xbf, 0x24);
                    accentPressed = Color.FromRgb(0xd9, 0x77, 0x06);
                    break;
            }

            res["BgWindowBrush"] = new SolidColorBrush(bgWindow);
            res["BgSidebarBrush"] = new SolidColorBrush(bgSidebar);
            res["BgCardBrush"] = new SolidColorBrush(bgCard);
            res["BgCardHoverBrush"] = new SolidColorBrush(bgCardHover);
            res["BgInputBrush"] = new SolidColorBrush(bgInput);
            res["BorderBrush"] = new SolidColorBrush(border);
            res["BorderLightBrush"] = new SolidColorBrush(borderLight);
            res["TextPrimaryBrush"] = new SolidColorBrush(textPrimary);
            res["TextSecondaryBrush"] = new SolidColorBrush(textSecondary);
            res["TextMutedBrush"] = new SolidColorBrush(textMuted);
            res["GoldBrush"] = new SolidColorBrush(accent);
            res["GoldHoverBrush"] = new SolidColorBrush(accentHover);
            res["GoldPressedBrush"] = new SolidColorBrush(accentPressed);

            if (window != null)
            {
                window.Background = (SolidColorBrush)res["BgWindowBrush"];
                window.Foreground = (SolidColorBrush)res["TextPrimaryBrush"];
                ApplyTitleBarColor(window, bgSidebar, textPrimary, isDark);
            }
        }

        public static void ApplyTitleBarColor(Window window, Color captionColor, Color textColor, bool isDark)
        {
            var helper = new WindowInteropHelper(window);
            IntPtr hwnd = helper.Handle;
            if (hwnd == IntPtr.Zero) return;

            try
            {
                // 1. Immersive dark mode toggle for Windows non-client area
                int darkMode = isDark ? 1 : 0;
                int hr = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, ref darkMode, sizeof(int));
                if (hr != 0)
                {
                    DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1, ref darkMode, sizeof(int));
                }

                // 2. Windows 11 title bar caption color (DWMWA_CAPTION_COLOR = 35)
                // COLORREF format is 0x00BBGGRR
                int colorRef = (captionColor.B << 16) | (captionColor.G << 8) | captionColor.R;
                DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, ref colorRef, sizeof(int));

                // 3. Windows 11 title bar text color (DWMWA_TEXT_COLOR = 36)
                int textRef = (textColor.B << 16) | (textColor.G << 8) | textColor.R;
                DwmSetWindowAttribute(hwnd, DWMWA_TEXT_COLOR, ref textRef, sizeof(int));
            }
            catch { }
        }
    }
}
