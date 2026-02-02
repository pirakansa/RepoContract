use crate::required_files::Summary;
use crate::{ContractError, ContractResult, ProtectedFile, Severity};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProtectedFileCheck {
    pub path: String,
    pub expected_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_sha256: Option<String>,
    pub matches: bool,
    pub severity: Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProtectedFilesReport {
    pub checks: Vec<ProtectedFileCheck>,
    pub summary: Summary,
}

pub fn check_protected_files(
    root: &Path,
    protected_files: &[ProtectedFile],
) -> ContractResult<ProtectedFilesReport> {
    let mut checks = Vec::new();
    let mut summary = Summary::default();

    for protected in protected_files {
        if !is_valid_sha256_hex(&protected.sha256) {
            return Err(ContractError::InvalidConfig(format!(
                "protected_files entry has invalid sha256: {}",
                protected.sha256
            )));
        }
        let (matches, actual_sha256) = match_file_hash(root, protected)?;
        if !matches {
            match protected.severity {
                Severity::Error => summary.error += 1,
                Severity::Warning => summary.warning += 1,
                Severity::Info => summary.info += 1,
            }
        }
        checks.push(ProtectedFileCheck {
            path: protected.path.clone(),
            expected_sha256: normalize_hex(&protected.sha256),
            actual_sha256,
            matches,
            severity: protected.severity,
            description: protected.description.clone(),
        });
    }

    Ok(ProtectedFilesReport { checks, summary })
}

fn match_file_hash(
    root: &Path,
    protected: &ProtectedFile,
) -> ContractResult<(bool, Option<String>)> {
    let target = root.join(&protected.path);
    if !target.exists() {
        return Ok((false, None));
    }
    let metadata = fs::metadata(&target)?;
    if !metadata.is_file() {
        return Ok((false, None));
    }
    let bytes = fs::read(&target)?;
    let actual = sha256_hex(&bytes);
    let expected = normalize_hex(&protected.sha256);
    Ok((actual == expected, Some(actual)))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    format!("{:x}", hash)
}

fn normalize_hex(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn is_valid_sha256_hex(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.len() != 64 {
        return false;
    }
    trimmed.chars().all(|ch| ch.is_ascii_hexdigit())
}
