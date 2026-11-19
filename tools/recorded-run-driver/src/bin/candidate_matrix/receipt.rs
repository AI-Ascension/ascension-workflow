//! Receipt validation only; owner values remain opaque JSON.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const ROLES: [&str; 3] = ["protocol", "studio", "observability"];
const PROJECTION: [&str; 11] = [
    "digest",
    "identity",
    "identities",
    "counts",
    "evidence",
    "accounting",
    "omissions",
    "observations",
    "events",
    "provenance",
    "completeness",
];

/// Bind the exact conformance bytes read by the matrix to the reviewed inventory.
/// A post-read inventory recheck cannot exclude a temporary verdict-only swap.
pub fn verify_conformance_inventory_bytes(bytes: &[u8], pins: &Value) -> Result<(), String> {
    let expected = pins["conformance.json"]
        .as_str()
        .ok_or("missing conformance inventory pin")?;
    let observed = format!("{:x}", Sha256::digest(bytes));
    if observed != expected {
        return Err("conformance inventory bytes changed".into());
    }
    Ok(())
}

pub fn expectations(document: &Value) -> Result<BTreeMap<String, bool>, String> {
    let cases = document["cases"]
        .as_array()
        .ok_or("missing conformance cases")?;
    let mut expected = BTreeMap::new();
    for case in cases {
        let path = case["path"].as_str().ok_or("invalid conformance path")?;
        let valid = case["valid"]
            .as_bool()
            .ok_or("invalid conformance verdict")?;
        if path.is_empty() || expected.insert(path.to_owned(), valid).is_some() {
            return Err("duplicate or empty conformance path".into());
        }
    }
    if expected.is_empty() {
        return Err("empty conformance cases".into());
    }
    Ok(expected)
}

/// Bind reviewed conformance verdicts to SHA256SUMS-pinned fixture bytes.
pub fn expectations_pinned(
    document: &Value,
    pins: &Value,
) -> Result<BTreeMap<String, bool>, String> {
    let cases = document["cases"]
        .as_array()
        .ok_or("missing conformance cases")?;
    if cases.is_empty() || cases.len() > 256 {
        return Err("conformance case count outside bounds".into());
    }
    for case in cases {
        let path = case["path"]
            .as_str()
            .ok_or("invalid conformance path")?;
        if path.is_empty()
            || path.len() > 256
            || path.starts_with('/')
            || path.contains('\\')
            || path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err("unsafe or oversized conformance path".into());
        }
        let digest = case["sha256"]
            .as_str()
            .ok_or("missing conformance digest")?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            || pins[path].as_str() != Some(digest)
        {
            return Err("conformance case pin mismatch".into());
        }
    }
    expectations(document)
}

pub fn validate(reports: &[Value], expected: &BTreeMap<String, bool>) -> Vec<String> {
    let mut findings = Vec::new();
    let mut owners = BTreeMap::new();
    for (index, report) in reports.iter().enumerate() {
        let Some(role) = report["role"].as_str() else {
            findings.push("missing owner role".into());
            continue;
        };
        if ROLES.get(index) != Some(&role) || owners.contains_key(role) {
            findings.push("unexpected or duplicate owner role".into());
            continue;
        }
        if report.get("setup_error").is_some() {
            findings.push(format!("{role} setup failed"));
            continue;
        }
        let Some(cases) = report["results"].as_array() else {
            findings.push(format!("{role} missing results"));
            continue;
        };
        let mut indexed = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for case in cases {
            let Some(path) = case["path"].as_str() else {
                findings.push(format!("{role} invalid case path"));
                continue;
            };
            if !seen.insert(path) {
                findings.push("duplicate case path".into());
            }
            let Some(valid) = expected.get(path) else {
                findings.push("unexpected case path".into());
                continue;
            };
            if case["expected"].as_bool() != Some(*valid)
                || case["accepted"].as_bool() != Some(*valid)
            {
                findings.push(format!("{role} {path} acceptance mismatch"));
            }
            if *valid {
                let summary = &case["summary"];
                if !summary.is_object()
                    || PROJECTION
                        .iter()
                        .any(|key| summary.get(key).is_none_or(Value::is_null))
                {
                    findings.push(format!("{role} {path} missing projection"));
                }
                if ["digest", "identity"]
                    .iter()
                    .any(|k| !summary[k].is_string())
                    || [
                        "identities",
                        "counts",
                        "evidence",
                        "omissions",
                        "provenance",
                        "completeness",
                    ]
                    .iter()
                    .any(|k| !summary[k].is_object())
                    || ["events", "accounting", "observations"]
                        .iter()
                        .any(|k| !summary[k].is_array())
                {
                    findings.push(format!("{role} {path} invalid projection type"));
                }
                // Shared projections must also have valid nested types: comparison
                // alone could accept equally malformed owner receipts.
                if [
                    "event_records",
                    "accounting_records",
                    "unsupported_records",
                    "unknown_action_outcomes",
                    "settled_action_outcomes",
                ]
                .iter()
                .any(|key| summary["counts"][key].as_u64().is_none())
                    || ["producer", "adapter", "versions"]
                        .iter()
                        .any(|key| !summary["provenance"][key].is_object())
                    || [
                        "format_version",
                        "contract_schema_sha256",
                        "fixture_provenance",
                    ]
                    .iter()
                    .any(|key| !summary["provenance"][key].is_string())
                {
                    findings.push(format!("{role} {path} invalid nested metadata"));
                }
                if role == "protocol" || role == "observability" {
                    for key in ["original_events", "original_accounting"] {
                        if !summary[key].is_array() {
                            findings.push(format!("{role} {path} missing {key}"));
                        }
                    }
                }
                if role == "observability" {
                    let p = &summary["persistence"];
                    if p["first"] != "imported"
                        || p["retry"] != "duplicate"
                        || p["revisions"] != 1
                        || p["delivery"] != "local_only"
                    {
                        findings.push(format!("{role} {path} invalid persistence receipt"));
                    }
                }
                indexed.insert(path, summary);
            }
        }
        for path in expected.keys() {
            if !seen.contains(path.as_str()) {
                findings.push(format!("{role} missing {path}"));
            }
        }
        owners.insert(role, indexed);
    }
    for role in ROLES {
        if !owners.contains_key(role) {
            findings.push(format!("missing owner {role}"));
        }
    }
    if let Some(protocol) = owners.get("protocol") {
        for role in ["studio", "observability"] {
            if let Some(consumer) = owners.get(role) {
                for (path, baseline) in protocol {
                    if let Some(summary) = consumer.get(path) {
                        for key in PROJECTION.into_iter().chain(
                            ["original_events", "original_accounting"]
                                .into_iter()
                                .filter(|_| role == "observability"),
                        ) {
                            if summary[key] != baseline[key] {
                                findings.push(format!("{role} {path} {key} disagreement"));
                            }
                        }
                    }
                }
            }
        }
    }
    findings
}

#[cfg(test)]
mod pinned_conformance_tests {
    use super::verify_conformance_inventory_bytes;
    use serde_json::json;
    use sha2::{Digest, Sha256};

    #[test]
    fn verdict_only_swap_is_rejected_at_read_time() {
        let reviewed = br#"{"cases":[{"path":"good.zip","valid":true}]}"#;
        let altered = br#"{"cases":[{"path":"good.zip","valid":false}]}"#;
        let pins = json!({"conformance.json": format!("{:x}", Sha256::digest(reviewed))});
        assert!(verify_conformance_inventory_bytes(reviewed, &pins).is_ok());
        assert!(verify_conformance_inventory_bytes(altered, &pins).is_err());
    }

    #[test]
    fn semantic_equivalence_does_not_override_byte_identity() {
        let reviewed = br#"{"cases":[]}"#;
        let rewritten = br#"{ "cases": [] }"#;
        let pins = json!({"conformance.json": format!("{:x}", Sha256::digest(reviewed))});
        assert!(verify_conformance_inventory_bytes(reviewed, &pins).is_ok());
        assert!(verify_conformance_inventory_bytes(rewritten, &pins).is_err());
    }

    #[test]
    fn bridge_consumes_reviewed_case_snapshot_not_mutable_artifact() {
        let bridge = include_str!("../candidate-matrix.rs");
        assert!(bridge.contains("readFileSync(resolve(out,'reviewed-conformance.json'))"));
        assert!(!bridge.contains("readFileSync(resolve(artifact,'conformance.json'))"));
    }

    #[test]
    fn absent_pin_cannot_admit_conformance_bytes() {
        assert!(verify_conformance_inventory_bytes(b"{}", &json!({})).is_err());
    }
}
