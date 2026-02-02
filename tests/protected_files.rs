use repo_contract::{check_protected_files, ProtectedFile, Severity};
use sha2::{Digest, Sha256};
use std::fs;

fn protected_file(path: &str, sha256: &str, severity: Severity) -> ProtectedFile {
    ProtectedFile {
        path: path.to_string(),
        sha256: sha256.to_string(),
        description: None,
        severity,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    format!("{:x}", hash)
}

#[test]
fn protected_file_hash_matches() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("SECURITY.md");
    let contents = b"no edits allowed";
    fs::write(&path, contents).expect("write");
    let expected = sha256_hex(contents);
    let report = check_protected_files(
        temp.path(),
        &[protected_file("SECURITY.md", &expected, Severity::Error)],
    )
    .expect("check");
    assert_eq!(report.summary.error, 0);
    assert!(report.checks[0].matches);
}

#[test]
fn protected_file_hash_mismatch() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("SECURITY.md");
    fs::write(&path, b"changed").expect("write");
    let report = check_protected_files(
        temp.path(),
        &[protected_file(
            "SECURITY.md",
            "0000000000000000000000000000000000000000000000000000000000000000",
            Severity::Error,
        )],
    )
    .expect("check");
    assert_eq!(report.summary.error, 1);
    assert!(!report.checks[0].matches);
    assert!(report.checks[0].actual_sha256.is_some());
}

#[test]
fn protected_file_missing_with_warning() {
    let temp = tempfile::tempdir().expect("tempdir");
    let report = check_protected_files(
        temp.path(),
        &[protected_file(
            "SECURITY.md",
            "0000000000000000000000000000000000000000000000000000000000000000",
            Severity::Warning,
        )],
    )
    .expect("check");
    assert_eq!(report.summary.warning, 1);
    assert!(!report.checks[0].matches);
    assert!(report.checks[0].actual_sha256.is_none());
}
