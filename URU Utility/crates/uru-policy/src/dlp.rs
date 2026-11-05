// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecretKind {
    PrivateKey(String),
    AwsAccessKey,
    GitHubToken,
    StripeSecretKey,
    SlackToken,
    GoogleApiKey,
    HighEntropyConfigPassword,
    SensitiveDotEnvFile,
}

impl fmt::Display for SecretKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecretKind::PrivateKey(k) => write!(f, "Private Key ({})", k),
            SecretKind::AwsAccessKey => write!(f, "AWS Access Key (AKIA...)"),
            SecretKind::GitHubToken => write!(f, "GitHub Personal Access Token (ghp_...)"),
            SecretKind::StripeSecretKey => write!(f, "Stripe Live Secret Key (sk_live_...)"),
            SecretKind::SlackToken => write!(f, "Slack API Token (xoxb/xoxp...)"),
            SecretKind::GoogleApiKey => write!(f, "Google Cloud API Key (AIza...)"),
            SecretKind::HighEntropyConfigPassword => write!(f, "High-Entropy Password in Config"),
            SecretKind::SensitiveDotEnvFile => write!(f, "Sensitive Environment File (.env)"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    High,
    Medium,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretFinding {
    pub kind: SecretKind,
    pub line_number: usize,
    pub masked_snippet: String,
    pub confidence: Confidence,
}

pub struct DlpScanner;

impl DlpScanner {
    /// Scans raw file content and reports any leaked credentials or private keys
    pub fn scan_content(file_name: &str, content: &[u8]) -> Vec<SecretFinding> {
        let mut findings = Vec::new();

        // 1. File name checks (e.g. .env, id_rsa, id_ed25519)
        let lower_name = file_name.to_lowercase();
        if lower_name == ".env" || lower_name.starts_with(".env.") {
            findings.push(SecretFinding {
                kind: SecretKind::SensitiveDotEnvFile,
                line_number: 1,
                masked_snippet: format!("Environment file: {}", file_name),
                confidence: Confidence::High,
            });
        }

        // Try reading content as UTF-8 lines
        let text = match std::str::from_utf8(content) {
            Ok(t) => t,
            Err(_) => return findings, // Skip pure binary data for pattern scanning
        };

        for (line_idx, line) in text.lines().enumerate() {
            let line_num = line_idx + 1;
            let trimmed = line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
                // Skip comments unless they contain private key headers
                if !trimmed.contains("BEGIN ") || !trimmed.contains("PRIVATE KEY") {
                    continue;
                }
            }

            // Check 1: Private Key Headers
            if trimmed.contains("-----BEGIN ") && trimmed.contains("PRIVATE KEY-----") {
                let key_type = if trimmed.contains("RSA") {
                    "RSA"
                } else if trimmed.contains("OPENSSH") {
                    "OpenSSH"
                } else if trimmed.contains("EC") {
                    "EC"
                } else if trimmed.contains("DSA") {
                    "DSA"
                } else if trimmed.contains("PGP") {
                    "PGP"
                } else {
                    "Generic"
                };

                findings.push(SecretFinding {
                    kind: SecretKind::PrivateKey(key_type.to_string()),
                    line_number: line_num,
                    masked_snippet: "-----BEGIN [PROTECTED PRIVATE KEY]-----".to_string(),
                    confidence: Confidence::High,
                });
                continue;
            }

            // Check 2: AWS Access Key ID (AKIA followed by 16 alphanumeric characters)
            if let Some(idx) = trimmed.find("AKIA") {
                if trimmed.len() >= idx + 20 {
                    let candidate = &trimmed[idx..idx + 20];
                    if candidate
                        .chars()
                        .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                    {
                        findings.push(SecretFinding {
                            kind: SecretKind::AwsAccessKey,
                            line_number: line_num,
                            masked_snippet: mask_token(candidate),
                            confidence: Confidence::High,
                        });
                    }
                }
            }

            // Check 3: GitHub Personal Access Tokens (ghp_, gho_, ghu_, ghs_, ghr_ followed by 36 chars)
            for prefix in &["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
                if let Some(idx) = trimmed.find(prefix) {
                    if trimmed.len() >= idx + 40 {
                        let token = &trimmed[idx..idx + 40];
                        findings.push(SecretFinding {
                            kind: SecretKind::GitHubToken,
                            line_number: line_num,
                            masked_snippet: mask_token(token),
                            confidence: Confidence::High,
                        });
                        break;
                    }
                }
            }

            // Check 4: Stripe Live Secret Keys (sk_live_ or rk_live_ followed by 24+ chars)
            for prefix in &["sk_live_", "rk_live_"] {
                if let Some(idx) = trimmed.find(prefix) {
                    let rest = &trimmed[idx..];
                    let token = rest.split_whitespace().next().unwrap_or(rest);
                    if token.len() >= 24 {
                        findings.push(SecretFinding {
                            kind: SecretKind::StripeSecretKey,
                            line_number: line_num,
                            masked_snippet: mask_token(token),
                            confidence: Confidence::High,
                        });
                        break;
                    }
                }
            }

            // Check 5: Slack API Tokens (xoxb-, xoxp-, xoxa-, xoxr-)
            for prefix in &["xoxb-", "xoxp-", "xoxa-", "xoxr-"] {
                if let Some(idx) = trimmed.find(prefix) {
                    let rest = &trimmed[idx..];
                    let token = rest.split_whitespace().next().unwrap_or(rest);
                    if token.len() >= 20 {
                        findings.push(SecretFinding {
                            kind: SecretKind::SlackToken,
                            line_number: line_num,
                            masked_snippet: mask_token(token),
                            confidence: Confidence::High,
                        });
                        break;
                    }
                }
            }

            // Check 6: Google API Key (AIzaSy followed by 33 characters)
            if let Some(idx) = trimmed.find("AIzaSy") {
                if trimmed.len() >= idx + 39 {
                    let token = &trimmed[idx..idx + 39];
                    findings.push(SecretFinding {
                        kind: SecretKind::GoogleApiKey,
                        line_number: line_num,
                        masked_snippet: mask_token(token),
                        confidence: Confidence::High,
                    });
                }
            }

            // Check 7: High-Entropy Password in Config (password = "...", api_key = "...")
            let lower_line = trimmed.to_lowercase();
            if (lower_line.contains("password")
                || lower_line.contains("secret")
                || lower_line.contains("passwd"))
                && (lower_line.contains('=') || lower_line.contains(':'))
            {
                if let Some(value) = extract_config_value(trimmed) {
                    if value.len() >= 8 && calculate_entropy(value) > 3.2 {
                        findings.push(SecretFinding {
                            kind: SecretKind::HighEntropyConfigPassword,
                            line_number: line_num,
                            masked_snippet: format!("password = \"{}\"", mask_token(value)),
                            confidence: Confidence::Medium,
                        });
                    }
                }
            }
        }

        findings
    }

    /// Scans a file on disk
    pub fn scan_file(path: &Path) -> std::io::Result<Vec<SecretFinding>> {
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut file = File::open(path)?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        Ok(Self::scan_content(&file_name, &buf))
    }

    /// Automatically redacts all discovered secrets from text content, replacing them with [REDACTED_SECRET]
    pub fn redact_secrets(file_name: &str, content: &[u8]) -> (Vec<u8>, usize) {
        let findings = Self::scan_content(file_name, content);
        if findings.is_empty() {
            return (content.to_vec(), 0);
        }

        let text = match std::str::from_utf8(content) {
            Ok(t) => t,
            Err(_) => return (content.to_vec(), 0),
        };

        let mut redacted_lines = Vec::new();
        let count = findings.len();

        for (line_idx, line) in text.lines().enumerate() {
            let line_num = line_idx + 1;
            let mut current_line = line.to_string();

            for finding in &findings {
                if finding.line_number == line_num {
                    match &finding.kind {
                        SecretKind::AwsAccessKey => {
                            if let Some(idx) = current_line.find("AKIA") {
                                if current_line.len() >= idx + 20 {
                                    current_line.replace_range(idx..idx + 20, "[REDACTED_AWS_KEY]");
                                }
                            }
                        }
                        SecretKind::GitHubToken => {
                            for p in &["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
                                if let Some(idx) = current_line.find(p) {
                                    if current_line.len() >= idx + 40 {
                                        current_line
                                            .replace_range(idx..idx + 40, "[REDACTED_GITHUB_PAT]");
                                        break;
                                    }
                                }
                            }
                        }
                        SecretKind::StripeSecretKey => {
                            for p in &["sk_live_", "rk_live_"] {
                                if let Some(idx) = current_line.find(p) {
                                    let end = current_line[idx..]
                                        .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                                        .map(|n| idx + n)
                                        .unwrap_or(current_line.len());
                                    current_line.replace_range(idx..end, "[REDACTED_STRIPE_KEY]");
                                    break;
                                }
                            }
                        }
                        SecretKind::GoogleApiKey => {
                            if let Some(idx) = current_line.find("AIzaSy") {
                                if current_line.len() >= idx + 39 {
                                    current_line
                                        .replace_range(idx..idx + 39, "[REDACTED_GOOGLE_API_KEY]");
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            redacted_lines.push(current_line);
        }

        (redacted_lines.join("\n").into_bytes(), count)
    }
}

fn mask_token(token: &str) -> String {
    if token.len() <= 8 {
        "********".to_string()
    } else {
        let prefix = &token[..4];
        let suffix = &token[token.len() - 3..];
        format!("{}...{}", prefix, suffix)
    }
}

fn extract_config_value(line: &str) -> Option<&str> {
    let sep_idx = line.find('=').or_else(|| line.find(':'))?;
    let val_part = line[sep_idx + 1..].trim();
    let cleaned = val_part.trim_matches(|c| c == '"' || c == '\'' || c == ';' || c == ',');
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn calculate_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut freq = [0usize; 256];
    for b in s.bytes() {
        freq[b as usize] += 1;
    }
    let len = s.len() as f64;
    let mut entropy = 0.0;
    for &f in &freq {
        if f > 0 {
            let p = f as f64 / len;
            entropy -= p * p.log2();
        }
    }
    entropy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_aws_access_key() {
        let text = "export AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE\nexport REGION=us-west-2";
        let findings = DlpScanner::scan_content("deploy.sh", text.as_bytes());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SecretKind::AwsAccessKey);
        assert_eq!(findings[0].line_number, 1);
    }

    #[test]
    fn test_detect_github_personal_access_token() {
        let text = "GITHUB_PAT = \"ghp_1234567890abcdefghijklmnopqrstuvwxyz12\"";
        let findings = DlpScanner::scan_content("config.py", text.as_bytes());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SecretKind::GitHubToken);
    }

    #[test]
    fn test_detect_rsa_private_key() {
        let text =
            "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA0...\n-----END RSA PRIVATE KEY-----";
        let findings = DlpScanner::scan_content("id_rsa", text.as_bytes());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SecretKind::PrivateKey("RSA".to_string()));
    }

    #[test]
    fn test_detect_dotenv_file() {
        let text = "DATABASE_URL=postgres://user:pass@localhost:5432/db";
        let findings = DlpScanner::scan_content(".env.production", text.as_bytes());
        assert!(findings
            .iter()
            .any(|f| f.kind == SecretKind::SensitiveDotEnvFile));
    }

    #[test]
    fn test_redact_secrets() {
        let text =
            "aws_key = AKIAIOSFODNN7EXAMPLE\ngithub = ghp_1234567890abcdefghijklmnopqrstuvwxyz12";
        let (redacted, count) = DlpScanner::redact_secrets("credentials.txt", text.as_bytes());
        assert_eq!(count, 2);
        let redacted_str = String::from_utf8(redacted).unwrap();
        assert!(redacted_str.contains("[REDACTED_AWS_KEY]"));
        assert!(redacted_str.contains("[REDACTED_GITHUB_PAT]"));
        assert!(!redacted_str.contains("AKIAIOSFODNN7EXAMPLE"));
    }
}
