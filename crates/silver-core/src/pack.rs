use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::compiler::{compile_regex_checked, evaluate_regex};
use crate::db::{DbError, SilverDb};
use crate::model::{NewParserRule, NumberFormat, ParserRule, RuleSource, RuleType, TokenRole, VisualSpec};

pub const RULE_PACK_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("unsupported rule pack schema version {0} (expected {RULE_PACK_SCHEMA_VERSION})")]
    UnsupportedSchemaVersion(u32),
    #[error("rule pack JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("rule '{rule}' failed validation: {reason}")]
    Validation { rule: String, reason: String },
    #[error("database error: {0}")]
    Db(#[from] DbError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleTestFixture {
    pub title: String,
    pub body: String,
    pub should_match: bool,
    pub expected_amount_minor: Option<i64>,
    pub expected_currency: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackRule {
    pub community_rule_id: String,
    pub name: String,
    #[serde(default = "default_priority")]
    pub priority: i32,
    pub rule_type: RuleType,
    pub visual_spec_json: String,
    pub compiled_regex: String,
    #[serde(default)]
    pub number_format: NumberFormat,
    #[serde(default = "default_rule_version")]
    pub rule_version: i32,
    #[serde(default)]
    pub test_fixtures: Vec<RuleTestFixture>,
}

fn default_priority() -> i32 {
    100
}

fn default_rule_version() -> i32 {
    1
}

/// Versioned Community / Local Rule Pack schema (`schema_version: 1`, Spec Section 8).
///
/// Strict Privacy Boundary: packs contain ONLY extraction rules and redacted synthetic
/// test fixtures — never raw notification logs, real transaction amounts, notes, or
/// friend balances.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulePack {
    pub schema_version: u32,
    pub app_package: String,
    pub pack_id: String,
    pub pack_version: String,
    pub author: Option<String>,
    pub rules: Vec<PackRule>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackImportReport {
    pub inserted: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub skipped_locally_modified: usize,
}

/// Deterministic SHA-256 hash of a community rule's extraction definition for safe local-override tracking.
pub fn compute_pack_rule_hash(rule: &PackRule) -> String {
    let mut hasher = Sha256::new();
    hasher.update(rule.community_rule_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(rule.name.as_bytes());
    hasher.update(b"\0");
    hasher.update(rule.rule_type.as_str().as_bytes());
    hasher.update(b"\0");
    hasher.update(rule.visual_spec_json.as_bytes());
    hasher.update(b"\0");
    hasher.update(rule.compiled_regex.as_bytes());
    hasher.update(b"\0");
    hasher.update(rule.number_format.as_str().as_bytes());
    hex::encode(hasher.finalize())
}

/// Validates schema version, regex compilation, and every attached positive/negative test fixture.
pub fn validate_rule_pack(pack: &RulePack) -> Result<(), PackError> {
    if pack.schema_version != RULE_PACK_SCHEMA_VERSION {
        return Err(PackError::UnsupportedSchemaVersion(pack.schema_version));
    }
    if pack.app_package.trim().is_empty() {
        return Err(PackError::Validation {
            rule: "<pack>".into(),
            reason: "app_package cannot be empty".into(),
        });
    }

    for rule in &pack.rules {
        let re = compile_regex_checked(&rule.compiled_regex, rule.rule_type).map_err(|e| {
            PackError::Validation {
                rule: rule.name.clone(),
                reason: e.to_string(),
            }
        })?;

        for (idx, fixture) in rule.test_fixtures.iter().enumerate() {
            let text = match (fixture.title.trim().is_empty(), fixture.body.trim().is_empty()) {
                (false, false) => format!("{}\n{}", fixture.title.trim(), fixture.body.trim()),
                (false, true) => fixture.title.trim().to_string(),
                (true, false) => fixture.body.trim().to_string(),
                (true, true) => String::new(),
            };
            let default_cur = fixture
                .expected_currency
                .as_deref()
                .unwrap_or(crate::DEFAULT_CURRENCY);
            let outcome =
                evaluate_regex(&re, rule.rule_type, rule.number_format, default_cur, &text);

            if outcome.matched != fixture.should_match {
                return Err(PackError::Validation {
                    rule: rule.name.clone(),
                    reason: format!(
                        "fixture #{idx} expected matched={} but got {}",
                        fixture.should_match, outcome.matched
                    ),
                });
            }
            if fixture.should_match && rule.rule_type != RuleType::Ignore {
                if let Some(expected_amt) = fixture.expected_amount_minor
                    && outcome.amount_minor != Some(expected_amt)
                {
                    return Err(PackError::Validation {
                        rule: rule.name.clone(),
                        reason: format!(
                            "fixture #{idx} expected amount_minor={expected_amt} but got {:?}",
                            outcome.amount_minor
                        ),
                    });
                }
                if let Some(ref expected_cur) = fixture.expected_currency
                    && outcome.currency.as_deref() != Some(expected_cur.as_str())
                {
                    return Err(PackError::Validation {
                        rule: rule.name.clone(),
                        reason: format!(
                            "fixture #{idx} expected currency={expected_cur} but got {:?}",
                            outcome.currency
                        ),
                    });
                }
            }
        }
    }

    Ok(())
}

/// Redacts any `Ignore`-role tokens (account numbers, ref IDs, merchant names, real amounts)
/// from a rule's visual spec before exporting so personal data never leaks into a Rule Pack.
pub fn redact_visual_spec_for_export(raw_visual_json: &str) -> String {
    let Ok(spec) = VisualSpec::from_json(raw_visual_json) else {
        return "{}".to_string();
    };
    let tokens = spec.visual_tokens();
    let mut parts = Vec::with_capacity(tokens.len());
    for tok in &tokens {
        let replacement = match tok.role {
            TokenRole::Anchor => tok.text.clone(),
            TokenRole::Amount => "10.000".to_string(),
            TokenRole::Currency => "Rp".to_string(),
            TokenRole::Ignore => "REDACTED".to_string(),
        };
        parts.push((tok.gap_before, replacement, tok.role));
    }

    let mut redacted_text = String::new();
    for (idx, (gap, text, _)) in parts.iter().enumerate() {
        if idx > 0 && *gap != Some(crate::model::GapKind::Adjacent) {
            redacted_text.push(' ');
        }
        redacted_text.push_str(text);
    }

    let mut clean_spec = VisualSpec::from_text(redacted_text);
    // Re-apply active roles on the redacted tokenization by walking matching anchors/amount/currency.
    let mut role_cursor = 0usize;
    let clean_len = clean_spec.visual_tokens().len();
    for (_, _, role) in parts {
        if role_cursor < clean_len {
            if role != TokenRole::Ignore {
                clean_spec.set_role(role_cursor, role);
            }
            role_cursor += 1;
        }
    }
    clean_spec.to_json()
}

/// Exports rules for `app_package` into a privacy-safe versioned JSON Rule Pack.
pub fn export_rule_pack(
    db: &SilverDb,
    app_package: &str,
    pack_id: &str,
    author: Option<String>,
) -> Result<RulePack, PackError> {
    let rules = db.list_rules(Some(app_package))?;
    let pack_rules = rules
        .into_iter()
        .map(|r| parser_rule_to_pack_rule(&r, app_package))
        .collect();

    Ok(RulePack {
        schema_version: RULE_PACK_SCHEMA_VERSION,
        app_package: app_package.to_string(),
        pack_id: pack_id.to_string(),
        pack_version: "1.0.0".to_string(),
        author,
        rules: pack_rules,
    })
}

fn parser_rule_to_pack_rule(rule: &ParserRule, app_package: &str) -> PackRule {
    let community_id = rule.community_rule_id.clone().unwrap_or_else(|| {
        let slug: String = rule
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        format!("{app_package}:{slug}:v{}", rule.rule_version)
    });

    PackRule {
        community_rule_id: community_id,
        name: rule.name.clone(),
        priority: rule.priority,
        rule_type: rule.rule_type,
        visual_spec_json: redact_visual_spec_for_export(&rule.visual_spec_json),
        compiled_regex: rule.compiled_regex.clone(),
        number_format: rule.number_format,
        rule_version: rule.rule_version,
        test_fixtures: Vec::new(),
    }
}

/// Imports a validated Rule Pack JSON string into SQLite while preserving any locally modified rules.
pub fn import_rule_pack_json(db: &SilverDb, json: &str) -> Result<PackImportReport, PackError> {
    let pack: RulePack = serde_json::from_str(json)?;
    import_rule_pack(db, &pack)
}

pub fn import_rule_pack(db: &SilverDb, pack: &RulePack) -> Result<PackImportReport, PackError> {
    validate_rule_pack(pack)?;

    let mut report = PackImportReport::default();
    for rule in &pack.rules {
        let hash = compute_pack_rule_hash(rule);
        let candidate = NewParserRule {
            package_id: pack.app_package.clone(),
            name: rule.name.clone(),
            priority: rule.priority,
            rule_type: rule.rule_type,
            visual_spec_json: rule.visual_spec_json.clone(),
            compiled_regex: rule.compiled_regex.clone(),
            number_format: rule.number_format,
            default_category_id: None,
            enabled: true,
            source: RuleSource::Community,
            community_rule_id: Some(rule.community_rule_id.clone()),
            rule_version: rule.rule_version,
            upstream_hash: Some(hash.clone()),
            is_locally_modified: false,
        };

        if let Some(existing) =
            db.find_rule_by_community_id(&pack.app_package, &rule.community_rule_id)?
        {
            if existing.is_locally_modified {
                report.skipped_locally_modified += 1;
            } else if existing.upstream_hash.as_deref() == Some(hash.as_str()) {
                report.unchanged += 1;
            } else {
                db.update_rule_from_upstream(existing.id, &candidate)?;
                report.updated += 1;
            }
        } else {
            db.insert_rule(&candidate)?;
            report.inserted += 1;
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::compile_visual_spec;

    #[test]
    fn validates_fixtures_and_protects_local_overrides() {
        let db = SilverDb::open_in_memory().unwrap();
        let mut spec = VisualSpec::from_text("Pembayaran Rp35.000 di Kopi Kenangan berhasil");
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(1, TokenRole::Anchor);
        spec.set_role(2, TokenRole::Amount);
        spec.set_role(6, TokenRole::Anchor);
        let regex = compile_visual_spec(&spec, RuleType::Expense).unwrap();

        let pack = RulePack {
            schema_version: 1,
            app_package: "com.gojek.app".into(),
            pack_id: "id-gopay-v1".into(),
            pack_version: "1.0.0".into(),
            author: Some("silver-community".into()),
            rules: vec![PackRule {
                community_rule_id: "gopay-payment-id".into(),
                name: "GoPay Payment".into(),
                priority: 10,
                rule_type: RuleType::Expense,
                visual_spec_json: redact_visual_spec_for_export(&spec.to_json()),
                compiled_regex: regex.clone(),
                number_format: NumberFormat::DotThousandsCommaDecimal,
                rule_version: 1,
                test_fixtures: vec![
                    RuleTestFixture {
                        title: "GoPay".into(),
                        body: "Pembayaran Rp45.000 di Merchant berhasil".into(),
                        should_match: true,
                        expected_amount_minor: Some(4_500_000),
                        expected_currency: Some("IDR".into()),
                    },
                    RuleTestFixture {
                        title: "GoPay".into(),
                        body: "Promo Cashback Rp50.000!".into(),
                        should_match: false,
                        expected_amount_minor: None,
                        expected_currency: None,
                    },
                ],
            }],
        };

        // Ensure exported visual spec redacted real merchant name & real amount.
        assert!(!pack.rules[0].visual_spec_json.contains("Kopi"));
        assert!(!pack.rules[0].visual_spec_json.contains("35.000"));

        let r1 = import_rule_pack(&db, &pack).unwrap();
        assert_eq!(r1.inserted, 1);

        // Locally customize the imported community rule.
        let mut stored = db
            .find_rule_by_community_id("com.gojek.app", "gopay-payment-id")
            .unwrap()
            .unwrap();
        stored.name = "My Custom GoPay Rule".into();
        db.update_rule_local(&stored).unwrap();

        // Upstream publishes v2 — must NOT overwrite local edits!
        let mut pack_v2 = pack.clone();
        pack_v2.pack_version = "1.1.0".into();
        pack_v2.rules[0].name = "GoPay Payment v2".into();
        pack_v2.rules[0].rule_version = 2;

        let r2 = import_rule_pack(&db, &pack_v2).unwrap();
        assert_eq!(r2.skipped_locally_modified, 1);
        assert_eq!(r2.updated, 0);

        let after = db
            .find_rule_by_community_id("com.gojek.app", "gopay-payment-id")
            .unwrap()
            .unwrap();
        assert_eq!(after.name, "My Custom GoPay Rule");
        assert!(after.is_locally_modified);
    }
}
