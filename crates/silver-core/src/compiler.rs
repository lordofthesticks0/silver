use regex::Regex;
use thiserror::Error;

use crate::model::{GapKind, NumberFormat, RuleType, TokenRole, VisualSpec};
use crate::number::{normalize_currency, parse_amount_minor, NumberParseError};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CompileError {
    #[error("mark an Amount token before saving this rule")]
    MissingAmount,
    #[error("mark at least one Anchor token for an Ignore rule")]
    MissingAnchorForIgnore,
    #[error("a rule can only have one Amount token")]
    MultipleAmounts,
    #[error("a rule can only have one Currency token")]
    MultipleCurrencies,
    #[error("invalid regex: {0}")]
    InvalidRegex(String),
    #[error("custom regex must contain a (?P<amount>...) capture group for non-ignore rules")]
    MissingAmountGroup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchPreview {
    pub matched: bool,
    pub raw_amount: Option<String>,
    pub amount_minor: Option<i64>,
    pub currency: Option<String>,
    pub parse_error: Option<String>,
}

/// Compiles a lossless [`VisualSpec`] into a linear-time Rust `regex` string.
///
/// Algorithm (Section 4, Stage 3):
/// 1. Trim leading and trailing `Ignore` tokens.
/// 2. Collapse any inner run of 1+ `Ignore` tokens into a single non-greedy `.*?`.
/// 3. Escape `Anchor` tokens with `\b` word-boundary protection on alphanumeric edges
///    (preserving inner merged gaps as `\s+` or `\s*`).
/// 4. Emit `\s+` / `\s*` between adjacent active tokens based on sample spacing.
/// 5. Emit named capture groups `(?P<amount>\d+(?:[.,]\d+)*)` and `(?P<currency>[A-Za-z]{3}|[^\d\s.,]{1,3})`.
/// 6. Prepend `(?is)` (case-insensitive + dotall).
pub fn compile_visual_spec(spec: &VisualSpec, rule_type: RuleType) -> Result<String, CompileError> {
    let tokens = spec.visual_tokens();

    let amount_count = tokens.iter().filter(|t| t.role == TokenRole::Amount).count();
    let currency_count = tokens.iter().filter(|t| t.role == TokenRole::Currency).count();
    let anchor_count = tokens.iter().filter(|t| t.role == TokenRole::Anchor).count();

    if amount_count > 1 {
        return Err(CompileError::MultipleAmounts);
    }
    if currency_count > 1 {
        return Err(CompileError::MultipleCurrencies);
    }
    if rule_type == RuleType::Ignore {
        if anchor_count == 0 && amount_count == 0 {
            return Err(CompileError::MissingAnchorForIgnore);
        }
    } else if amount_count == 0 {
        return Err(CompileError::MissingAmount);
    }

    // 1. Trim outer Ignore tokens.
    let first_active = tokens.iter().position(|t| t.role != TokenRole::Ignore);
    let last_active = tokens.iter().rposition(|t| t.role != TokenRole::Ignore);
    let (Some(start), Some(end)) = (first_active, last_active) else {
        return Err(CompileError::MissingAnchorForIgnore);
    };

    let active_slice = &tokens[start..=end];
    let mut pattern = String::from("(?is)");
    let mut saw_ignore_gap = false;
    let mut prev_emitted_idx: Option<usize> = None;

    for (rel_idx, tok) in active_slice.iter().enumerate() {
        if tok.role == TokenRole::Ignore {
            saw_ignore_gap = true;
            continue;
        }

        if prev_emitted_idx.is_some() {
            if saw_ignore_gap {
                pattern.push_str(".*?");
            } else {
                match tok.gap_before {
                    Some(GapKind::Adjacent) => pattern.push_str(r"\s*"),
                    Some(GapKind::Whitespace) | None => pattern.push_str(r"\s+"),
                }
            }
        }

        match tok.role {
            TokenRole::Anchor => {
                // If an anchor is directly glued to an alphanumeric active token (e.g. `Rp` + `35.000`
                // or `50.000` + `IDR`), `\w` meets `\w` so `\b` would fail to match the glued form.
                let glued_left_alnum = !saw_ignore_gap
                    && tok.gap_before == Some(GapKind::Adjacent)
                    && prev_emitted_idx.is_some_and(|p| token_ends_alnum(&active_slice[p]));
                let glued_right_alnum = active_slice.get(rel_idx + 1).is_some_and(|next| {
                    next.role != TokenRole::Ignore
                        && next.gap_before == Some(GapKind::Adjacent)
                        && token_starts_alnum(next)
                });
                pattern.push_str(&compile_anchor_fragment(
                    spec,
                    tok.start_token,
                    tok.end_token,
                    glued_left_alnum,
                    glued_right_alnum,
                ));
            }
            TokenRole::Amount => {
                pattern.push_str(r"(?P<amount>\d+(?:[.,]\d+)*)");
            }
            TokenRole::Currency => {
                pattern.push_str(r"(?P<currency>[A-Za-z]{3}|[^\d\s.,]{1,3})");
            }
            TokenRole::Ignore => unreachable!(),
        }

        saw_ignore_gap = false;
        prev_emitted_idx = Some(rel_idx);
    }

    // Sanity-compile to guarantee valid linear-time Rust regex.
    Regex::new(&pattern).map_err(|e| CompileError::InvalidRegex(e.to_string()))?;
    Ok(pattern)
}

fn token_starts_alnum(tok: &crate::model::VisualToken) -> bool {
    match tok.role {
        TokenRole::Amount => true,
        TokenRole::Currency => tok.text.chars().next().is_some_and(|c| c.is_alphanumeric()),
        TokenRole::Anchor | TokenRole::Ignore => {
            tok.text.chars().next().is_some_and(|c| c.is_alphanumeric())
        }
    }
}

fn token_ends_alnum(tok: &crate::model::VisualToken) -> bool {
    match tok.role {
        TokenRole::Amount => true,
        TokenRole::Currency => tok.text.chars().last().is_some_and(|c| c.is_alphanumeric()),
        TokenRole::Anchor | TokenRole::Ignore => {
            tok.text.chars().last().is_some_and(|c| c.is_alphanumeric())
        }
    }
}

fn compile_anchor_fragment(
    spec: &VisualSpec,
    start_token: usize,
    end_token: usize,
    glued_left_alnum: bool,
    glued_right_alnum: bool,
) -> String {
    let slice = &spec.base_tokens[start_token..=end_token];
    let mut inner = String::new();

    for (i, base) in slice.iter().enumerate() {
        if i > 0 {
            match base.gap_before {
                Some(GapKind::Adjacent) => inner.push_str(r"\s*"),
                Some(GapKind::Whitespace) | None => inner.push_str(r"\s+"),
            }
        }
        inner.push_str(&regex::escape(&base.text));
    }

    let first_alnum = slice
        .first()
        .and_then(|t| t.text.chars().next())
        .is_some_and(|c| c.is_alphanumeric());
    let last_alnum = slice
        .last()
        .and_then(|t| t.text.chars().last())
        .is_some_and(|c| c.is_alphanumeric());

    let mut out = String::new();
    if first_alnum && !glued_left_alnum {
        out.push_str(r"\b");
    }
    out.push_str(&inner);
    if last_alnum && !glued_right_alnum {
        out.push_str(r"\b");
    }
    out
}

/// Validates and compiles either a visual-compiled regex or a manually edited Advanced Mode regex.
pub fn compile_regex_checked(pattern: &str, rule_type: RuleType) -> Result<Regex, CompileError> {
    let re = Regex::new(pattern).map_err(|e| CompileError::InvalidRegex(e.to_string()))?;
    if rule_type != RuleType::Ignore && !re.capture_names().any(|name| name == Some("amount")) {
        return Err(CompileError::MissingAmountGroup);
    }
    Ok(re)
}

/// Evaluates a compiled rule regex against notification text (`title + "\n" + body`).
pub fn evaluate_regex(
    re: &Regex,
    rule_type: RuleType,
    number_format: NumberFormat,
    default_currency: &str,
    text: &str,
) -> MatchPreview {
    let Some(caps) = re.captures(text) else {
        return MatchPreview {
            matched: false,
            raw_amount: None,
            amount_minor: None,
            currency: None,
            parse_error: None,
        };
    };

    if rule_type == RuleType::Ignore {
        return MatchPreview {
            matched: true,
            raw_amount: None,
            amount_minor: None,
            currency: None,
            parse_error: None,
        };
    }

    let raw_amount = caps.name("amount").map(|m| m.as_str().to_string());
    let currency = caps
        .name("currency")
        .map(|m| normalize_currency(m.as_str()))
        .or_else(|| Some(normalize_currency(default_currency)));

    match raw_amount.as_deref() {
        Some(raw) => match parse_amount_minor(raw, number_format) {
            Ok(minor) => MatchPreview {
                matched: true,
                raw_amount: Some(raw.to_string()),
                amount_minor: Some(minor),
                currency,
                parse_error: None,
            },
            Err(err) => MatchPreview {
                matched: true,
                raw_amount: Some(raw.to_string()),
                amount_minor: None,
                currency,
                parse_error: Some(format_parse_err(err)),
            },
        },
        None => MatchPreview {
            matched: true,
            raw_amount: None,
            amount_minor: None,
            currency,
            parse_error: Some("missing (?P<amount>...) group".to_string()),
        },
    }
}

fn format_parse_err(err: NumberParseError) -> String {
    err.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_spec_worked_example_character_for_character() {
        let sample = "Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291";
        let mut spec = VisualSpec::from_text(sample);
        // 0=Pembayaran, 1=Rp, 2=35.000, 3=di, 4=Kopi, 5=Kenangan, 6=berhasil
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(1, TokenRole::Anchor);
        spec.set_role(2, TokenRole::Amount);
        spec.set_role(6, TokenRole::Anchor);

        let compiled = compile_visual_spec(&spec, RuleType::Expense).unwrap();
        assert_eq!(
            compiled,
            r"(?is)\bPembayaran\b\s+\bRp\s*(?P<amount>\d+(?:[.,]\d+)*).*?\bberhasil\b"
        );

        let re = compile_regex_checked(&compiled, RuleType::Expense).unwrap();

        let hit = evaluate_regex(
            &re,
            RuleType::Expense,
            NumberFormat::DotThousandsCommaDecimal,
            "IDR",
            "Pembayaran Rp120.000 di Indomaret berhasil. Ref: 99102",
        );
        assert!(hit.matched);
        assert_eq!(hit.amount_minor, Some(12_000_000));

        // Glued vs spaced variant survives because of `\s*`.
        let spaced = evaluate_regex(
            &re,
            RuleType::Expense,
            NumberFormat::DotThousandsCommaDecimal,
            "IDR",
            "Pembayaran Rp 45.500 di Warteg berhasil.",
        );
        assert!(spaced.matched);
        assert_eq!(spaced.amount_minor, Some(4_550_000));

        // Promo and failed notifications are rejected.
        let promo = evaluate_regex(
            &re,
            RuleType::Expense,
            NumberFormat::DotThousandsCommaDecimal,
            "IDR",
            "Promo Cashback Rp50.000!",
        );
        assert!(!promo.matched);

        let failed = evaluate_regex(
            &re,
            RuleType::Expense,
            NumberFormat::DotThousandsCommaDecimal,
            "IDR",
            "Pembayaran Rp35.000 gagal",
        );
        assert!(!failed.matched);
    }

    #[test]
    fn word_boundary_prevents_substring_false_positives() {
        let mut spec = VisualSpec::from_text("Pay $12.50 today");
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(1, TokenRole::Currency);
        spec.set_role(2, TokenRole::Amount);

        let compiled = compile_visual_spec(&spec, RuleType::Expense).unwrap();
        let re = compile_regex_checked(&compiled, RuleType::Expense).unwrap();

        let hit = evaluate_regex(&re, RuleType::Expense, NumberFormat::Auto, "USD", "Pay $19.99 now");
        assert!(hit.matched);
        assert_eq!(hit.amount_minor, Some(1_999));
        assert_eq!(hit.currency.as_deref(), Some("USD"));

        let trap = evaluate_regex(&re, RuleType::Expense, NumberFormat::Auto, "USD", "Repayment $19.99 received");
        assert!(!trap.matched, "anchor 'Pay' must not match inside 'Repayment'");
    }

    #[test]
    fn merged_anchor_preserves_inner_gap_and_punctuation() {
        let mut spec = VisualSpec::from_text("Transfer Virtual Account Rp. 75.000 sukses");
        // 0=Transfer, 1=Virtual, 2=Account, 3=Rp, 4=., 5=75.000, 6=sukses
        spec.merge_visual_range(1, 2); // 1: "Virtual Account"
        spec.merge_visual_range(2, 3); // 2: "Rp."
        spec.set_role(1, TokenRole::Anchor);
        spec.set_role(2, TokenRole::Anchor);
        spec.set_role(3, TokenRole::Amount);
        spec.set_role(4, TokenRole::Anchor);

        let compiled = compile_visual_spec(&spec, RuleType::Expense).unwrap();
        assert_eq!(
            compiled,
            r"(?is)\bVirtual\s+Account\b\s+\bRp\s*\.\s+(?P<amount>\d+(?:[.,]\d+)*)\s+\bsukses\b"
        );
        let re = compile_regex_checked(&compiled, RuleType::Expense).unwrap();
        let hit = evaluate_regex(
            &re,
            RuleType::Expense,
            NumberFormat::DotThousandsCommaDecimal,
            "IDR",
            "Transfer Virtual Account Rp. 250.000 sukses",
        );
        assert!(hit.matched);
        assert_eq!(hit.amount_minor, Some(25_000_000));
    }

    #[test]
    fn ignore_rule_compiles_without_amount_and_blocks_promos() {
        let mut spec = VisualSpec::from_text("Promo Cashback hingga Rp50.000!");
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(1, TokenRole::Anchor);

        let compiled = compile_visual_spec(&spec, RuleType::Ignore).unwrap();
        let re = compile_regex_checked(&compiled, RuleType::Ignore).unwrap();
        let hit = evaluate_regex(&re, RuleType::Ignore, NumberFormat::Auto, "IDR", "PROMO cashback 100%");
        assert!(hit.matched);
        assert_eq!(hit.amount_minor, None);
    }
}
