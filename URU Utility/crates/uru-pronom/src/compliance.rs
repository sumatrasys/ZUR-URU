// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::model::{ComplianceTag, IdentificationResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceAlert {
    pub severity: String,
    pub title: String,
    pub description: String,
    pub affected_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub total_files_scanned: usize,
    pub hipaa_regulated_count: usize,
    pub pii_databases_count: usize,
    pub email_discovery_count: usize,
    pub crypto_secrets_count: usize,
    pub cloaked_threats_count: usize,
    pub alerts: Vec<ComplianceAlert>,
    pub is_compliant_for_unencrypted_storage: bool,
}

pub struct ComplianceAuditor;

impl ComplianceAuditor {
    pub fn audit<'a, I>(items: I) -> ComplianceReport
    where
        I: IntoIterator<Item = (&'a str, &'a IdentificationResult)>,
    {
        let mut hipaa_files = Vec::new();
        let mut pii_files = Vec::new();
        let mut email_files = Vec::new();
        let mut crypto_files = Vec::new();
        let mut cloaked_files = Vec::new();
        let mut total = 0;

        for (name, res) in items {
            total += 1;
            if res.is_cloaked {
                cloaked_files.push(name.to_string());
            }
            for tag in &res.compliance_tags {
                match tag {
                    ComplianceTag::HipaaDicom => hipaa_files.push(name.to_string()),
                    ComplianceTag::PiiDatabase => pii_files.push(name.to_string()),
                    ComplianceTag::EmailDiscovery => email_files.push(name.to_string()),
                    ComplianceTag::CryptoKeyOrCertificate => crypto_files.push(name.to_string()),
                    _ => {}
                }
            }
        }

        let mut alerts = Vec::new();

        if !cloaked_files.is_empty() {
            alerts.push(ComplianceAlert {
                severity: "CRITICAL".to_string(),
                title: "Extension Spoofing / Cloaked Executable Attack Detected".to_string(),
                description: format!(
                    "Found {} files disguised as documents/images with executable binary headers.",
                    cloaked_files.len()
                ),
                affected_files: cloaked_files.clone(),
            });
        }

        if !hipaa_files.is_empty() {
            alerts.push(ComplianceAlert {
                severity: "HIGH".to_string(),
                title: "HIPAA Protected Health Information (PHI) Detected".to_string(),
                description: format!(
                    "Found {} DICOM medical imaging files subject to HIPAA Title II regulations.",
                    hipaa_files.len()
                ),
                affected_files: hipaa_files.clone(),
            });
        }

        if !pii_files.is_empty() {
            alerts.push(ComplianceAlert {
                severity: "MEDIUM".to_string(),
                title: "Structured Databases (GDPR / CCPA PII Surface)".to_string(),
                description: format!(
                    "Found {} relational database files (SQLite/Access) containing potential customer data.",
                    pii_files.len()
                ),
                affected_files: pii_files.clone(),
            });
        }

        if !crypto_files.is_empty() {
            alerts.push(ComplianceAlert {
                severity: "HIGH".to_string(),
                title: "Unencrypted Cryptographic Certificates or Keys".to_string(),
                description: format!(
                    "Found {} PEM/X.509 private key or certificate files requiring encryption.",
                    crypto_files.len()
                ),
                affected_files: crypto_files.clone(),
            });
        }

        let is_compliant =
            hipaa_files.is_empty() && crypto_files.is_empty() && cloaked_files.is_empty();

        ComplianceReport {
            total_files_scanned: total,
            hipaa_regulated_count: hipaa_files.len(),
            pii_databases_count: pii_files.len(),
            email_discovery_count: email_files.len(),
            crypto_secrets_count: crypto_files.len(),
            cloaked_threats_count: cloaked_files.len(),
            alerts,
            is_compliant_for_unencrypted_storage: is_compliant,
        }
    }
}
