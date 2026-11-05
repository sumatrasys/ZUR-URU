// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::model::{FormatCategory, IdentificationResult, RiskLevel};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationAdvice {
    pub file_name: String,
    pub current_format: String,
    pub current_puid: String,
    pub risk_level: RiskLevel,
    pub recommended_successor: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreservationReport {
    /// 0 - 100 overall health score based on UK National Archives digital preservation standards
    pub health_score: u32,
    pub total_files: usize,
    pub low_risk_count: usize,
    pub medium_risk_count: usize,
    pub high_risk_count: usize,
    pub critical_risk_count: usize,
    pub category_distribution: HashMap<String, usize>,
    pub migration_advisories: Vec<MigrationAdvice>,
}

pub struct PreservationAuditor;

impl PreservationAuditor {
    pub fn audit<'a, I>(items: I) -> PreservationReport
    where
        I: IntoIterator<Item = (&'a str, &'a IdentificationResult)>,
    {
        let mut total = 0;
        let mut low = 0;
        let mut med = 0;
        let mut high = 0;
        let mut crit = 0;
        let mut cat_dist: HashMap<String, usize> = HashMap::new();
        let mut advisories = Vec::new();

        for (name, res) in items {
            total += 1;
            let cat_key = match res.category {
                FormatCategory::Document => "Documents",
                FormatCategory::Image => "Images",
                FormatCategory::Audio => "Audio",
                FormatCategory::Video => "Video",
                FormatCategory::Archive => "Archives",
                FormatCategory::Database => "Databases",
                FormatCategory::Executable => "Executables",
                FormatCategory::SourceCode => "Source Code",
                FormatCategory::Font => "Fonts",
                FormatCategory::System => "System",
                FormatCategory::Unknown => "Unclassified",
            };
            *cat_dist.entry(cat_key.to_string()).or_insert(0) += 1;

            match res.risk_level {
                RiskLevel::Low => low += 1,
                RiskLevel::Medium => med += 1,
                RiskLevel::High => {
                    high += 1;
                    if let Some(ref succ) = res.successor_name {
                        advisories.push(MigrationAdvice {
                            file_name: name.to_string(),
                            current_format: res.format_name.clone(),
                            current_puid: res.puid.clone(),
                            risk_level: res.risk_level,
                            recommended_successor: succ.clone(),
                            reason: "Format is obsolete, deprecated, or proprietary without active vendor guarantees."
                                .to_string(),
                        });
                    }
                }
                RiskLevel::Critical => {
                    crit += 1;
                    advisories.push(MigrationAdvice {
                        file_name: name.to_string(),
                        current_format: res.format_name.clone(),
                        current_puid: res.puid.clone(),
                        risk_level: res.risk_level,
                        recommended_successor: "Quarantine / Analyze".to_string(),
                        reason: "File header contradicts declared extension (probable malware or stealth exploit)."
                            .to_string(),
                    });
                }
            }
        }

        // Calculate score out of 100
        let health_score = if total == 0 {
            100
        } else {
            let score_raw = (low as f64 * 1.0 + med as f64 * 0.75 + high as f64 * 0.25)
                / (total as f64)
                * 100.0;
            let penalty = (crit * 30).min(90);
            (score_raw as i32 - penalty as i32).clamp(0, 100) as u32
        };

        PreservationReport {
            health_score,
            total_files: total,
            low_risk_count: low,
            medium_risk_count: med,
            high_risk_count: high,
            critical_risk_count: crit,
            category_distribution: cat_dist,
            migration_advisories: advisories,
        }
    }
}
