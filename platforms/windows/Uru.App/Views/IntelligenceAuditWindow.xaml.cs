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
using System.Windows.Media;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;

namespace UruApp.Views
{
    public class ComplianceAlertItemView
    {
        public string Severity { get; set; } = "";
        public string Title { get; set; } = "";
        public string Description { get; set; } = "";
        public string AffectedFilesSummary { get; set; } = "";
    }

    public partial class IntelligenceAuditWindow : Window
    {
        private readonly ArchiveIntelligenceReportDto m_report;

        public IntelligenceAuditWindow(ArchiveIntelligenceReportDto report)
        {
            InitializeComponent();
            m_report = report;
            LoadReportData();
        }

        private void LoadReportData()
        {
            TxtArchiveName.Text = Path.GetFileName(m_report.ArchivePath);
            TxtTotalFiles.Text = m_report.TotalFiles.ToString();
            TxtTotalBytes.Text = ArchiveItem.FormatBytes(m_report.TotalUncompressedBytes);

            uint score = m_report.Preservation.HealthScore;
            TxtHealthScore.Text = score.ToString();

            if (score >= 85)
            {
                TxtHealthGrade.Text = "EXCELLENT";
                TxtHealthGrade.Foreground = (Brush)FindResource("EmeraldBrush");
            }
            else if (score >= 60)
            {
                TxtHealthGrade.Text = "MODERATE RISK";
                TxtHealthGrade.Foreground = (Brush)FindResource("GoldBrush");
            }
            else
            {
                TxtHealthGrade.Text = "HIGH PRESERVATION RISK";
                TxtHealthGrade.Foreground = new SolidColorBrush(Color.FromRgb(244, 63, 94));
            }

            TxtHighRiskCount.Text = m_report.Preservation.HighRiskCount.ToString();
            TxtThreatCount.Text = m_report.Compliance.CloakedThreatsCount.ToString();

            if (m_report.Compliance.CloakedThreatsCount > 0)
            {
                BadgeComplianceStatus.Background = new SolidColorBrush(Color.FromRgb(59, 24, 36));
                BadgeComplianceStatus.BorderBrush = new SolidColorBrush(Color.FromRgb(244, 63, 94));
                TxtComplianceStatus.Text = "🚨 SECURITY HAZARDS DETECTED";
                TxtComplianceStatus.Foreground = new SolidColorBrush(Color.FromRgb(254, 202, 202));
            }
            else if (!m_report.Compliance.IsCompliantForUnencryptedStorage)
            {
                BadgeComplianceStatus.Background = new SolidColorBrush(Color.FromRgb(45, 30, 15));
                BadgeComplianceStatus.BorderBrush = (Brush)FindResource("GoldBrush");
                TxtComplianceStatus.Text = "COMPLIANCE: REGULATED DATA";
                TxtComplianceStatus.Foreground = (Brush)FindResource("GoldBrush");
            }
            else
            {
                BadgeComplianceStatus.Background = new SolidColorBrush(Color.FromRgb(19, 53, 38));
                BadgeComplianceStatus.BorderBrush = (Brush)FindResource("EmeraldBrush");
                TxtComplianceStatus.Text = "COMPLIANCE: CLEAR";
                TxtComplianceStatus.Foreground = new SolidColorBrush(Color.FromRgb(110, 231, 183));
            }

            // Compliance Alerts
            var alertsView = new List<ComplianceAlertItemView>();
            foreach (var a in m_report.Compliance.Alerts)
            {
                string filesSummary = a.AffectedFiles.Count <= 3
                    ? "Files: " + string.Join(", ", a.AffectedFiles)
                    : $"Files ({a.AffectedFiles.Count}): " + string.Join(", ", a.AffectedFiles.Take(3)) + $" and {a.AffectedFiles.Count - 3} more";

                alertsView.Add(new ComplianceAlertItemView
                {
                    Severity = a.Severity,
                    Title = a.Title,
                    Description = a.Description,
                    AffectedFilesSummary = filesSummary
                });
            }

            if (alertsView.Count == 0)
            {
                alertsView.Add(new ComplianceAlertItemView
                {
                    Severity = "INFO",
                    Title = "All Compliance Checks Passed",
                    Description = "No HIPAA medical imaging, unencrypted PII databases, or cloaked executable files detected.",
                    AffectedFilesSummary = "Archive is compliant for archival preservation."
                });
            }
            ListComplianceAlerts.ItemsSource = alertsView;

            // Migration Advisories
            GridMigration.ItemsSource = m_report.Preservation.MigrationAdvisories;

            // All Entries View
            var itemsList = m_report.Entries.Select(e => new ArchiveItem
            {
                Name = e.Name,
                Size = e.UncompressedSize,
                CompressedSize = e.CompressedSize,
                IsDirectory = e.IsDir,
                Puid = e.Puid,
                FormatName = e.FormatName,
                RiskLevel = e.RiskLevel,
                IsCloaked = e.IsCloaked,
                IsPolyglot = e.IsPolyglot,
                ComplianceNotice = e.ComplianceNotice,
            }).ToList();

            GridAllEntries.ItemsSource = itemsList;
        }

        private void BtnExportJson_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new SaveFileDialog
            {
                Title = "Export Preservation & Compliance Audit Certificate",
                Filter = "JSON Audit Report (*.json)|*.json|All Files (*.*)|*.*",
                FileName = $"{Path.GetFileNameWithoutExtension(m_report.ArchivePath)}_audit_report.json"
            };

            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    string json = JsonSerializer.Serialize(m_report, new JsonSerializerOptions { WriteIndented = true });
                    File.WriteAllText(dlg.FileName, json);
                    MessageBox.Show(this, "Audit certificate successfully exported!", "URU Audit Certificate", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to export certificate: {ex.Message}", "Export Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
