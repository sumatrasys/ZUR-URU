/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.ObjectModel;
using System.IO;
using System.Windows;
using System.Windows.Media;
using Microsoft.Win32;
using UruApp.Native;

namespace UruApp.Views
{
    public class EntropyBlockItem
    {
        public double Height { get; set; }
        public Brush Brush { get; set; } = Brushes.Gold;
        public string ToolTip { get; set; } = "";
    }

    public partial class EntropyWindow : Window
    {
        private readonly ObservableCollection<EntropyBlockItem> m_bars = new();

        public EntropyWindow(string filePath)
        {
            InitializeComponent();
            ItemsBars.ItemsSource = m_bars;
            TxtFileName.Text = Path.GetFileName(filePath);
            Analyze(filePath);
        }

        private void Analyze(string filePath)
        {
            try
            {
                var res = UruNative.AnalyzeEntropy(filePath, 64);
                if (res.Success)
                {
                    double ent = res.GlobalEntropy;
                    TxtGlobalEntropy.Text = $"{ent:F2} / 8.00 bits ({(ent / 8.0 * 100.0):F1}%)";

                    if (ent >= 7.7)
                    {
                        TxtEntropyAssessment.Text = "ENCRYPTED / RANDOM";
                        TxtEntropyAssessment.Foreground = (Brush)FindResource("EmeraldBrush");
                        TxtEntropyDetail.Text = "Incompressible uniform distribution. High cryptographic density.";
                    }
                    else if (ent >= 6.0)
                    {
                        TxtEntropyAssessment.Text = "COMPRESSED STREAM";
                        TxtEntropyAssessment.Foreground = (Brush)FindResource("GoldBrush");
                        TxtEntropyDetail.Text = "Structured compressed payload with moderate symbol entropy.";
                    }
                    else
                    {
                        TxtEntropyAssessment.Text = "HIGH REDUNDANCY";
                        TxtEntropyAssessment.Foreground = (Brush)FindResource("SkyBrush");
                        TxtEntropyDetail.Text = "High compressibility. Repetitive textual or sparse payload.";
                    }

                    m_bars.Clear();
                    for (int i = 0; i < res.Buckets.Length; i++)
                    {
                        uint val = res.Buckets[i];
                        double h = Math.Max(4.0, (val / 100.0) * 110.0);
                        Brush b = val switch
                        {
                            >= 95 => (Brush)FindResource("EmeraldBrush"),
                            >= 65 => (Brush)FindResource("GoldBrush"),
                            _ => (Brush)FindResource("SkyBrush")
                        };

                        m_bars.Add(new EntropyBlockItem
                        {
                            Height = h,
                            Brush = b,
                            ToolTip = $"Block #{i + 1}: {(val * 0.08):F2} bits/byte ({val}% entropy)"
                        });
                    }
                }
                else
                {
                    MessageBox.Show(this, $"Entropy analysis failed: {res.ErrorMessage}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Error: {ex.Message}", "Analysis Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnBrowse_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select File or Archive to Audit Shannon Entropy",
                Filter = "All Supported Files (*.*)|*.*|Archives (*.zur;*.zip;*.7z;*.tar;*.gz;*.zst)|*.zur;*.zip;*.7z;*.tar;*.gz;*.zst|Executables & Binaries (*.exe;*.dll;*.so;*.bin)|*.exe;*.dll;*.so;*.bin"
            };
            if (dlg.ShowDialog(this) == true)
            {
                TxtFileName.Text = Path.GetFileName(dlg.FileName);
                Analyze(dlg.FileName);
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
