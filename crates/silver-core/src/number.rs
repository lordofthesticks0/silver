use thiserror::Error;

use crate::model::NumberFormat;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum NumberParseError {
    #[error("empty amount string")]
    Empty,
    #[error("invalid amount format: {0}")]
    InvalidFormat(String),
    #[error("amount overflow")]
    Overflow,
}

/// Parses a captured numeric string into deterministic `i64` minor units (1/100th of major unit)
/// to avoid floating-point drift in splits and monthly totals.
///
/// Examples:
/// - `"35.000"` (`DotThousandsCommaDecimal` or `Auto`) -> `3_500_000`
/// - `"120.000,50"` (`DotThousandsCommaDecimal` or `Auto`) -> `12_000_050`
/// - `"1,250.50"` (`CommaThousandsDotDecimal` or `Auto`) -> `125_050`
/// - `"42.50"` (`CommaThousandsDotDecimal` or `Auto`) -> `4_250`
pub fn parse_amount_minor(raw: &str, format: NumberFormat) -> Result<i64, NumberParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(NumberParseError::Empty);
    }

    let resolved = match format {
        NumberFormat::Auto => infer_format(trimmed),
        other => other,
    };

    let (thousands_sep, decimal_sep) = match resolved {
        NumberFormat::DotThousandsCommaDecimal => ('.', ','),
        NumberFormat::CommaThousandsDotDecimal | NumberFormat::Auto => (',', '.'),
    };

    let without_thousands = trimmed.replace(thousands_sep, "");
    let mut parts = without_thousands.split(decimal_sep);
    let whole_str = parts.next().unwrap_or("");
    let frac_str = parts.next();
    if parts.next().is_some() {
        return Err(NumberParseError::InvalidFormat(raw.to_string()));
    }

    if whole_str.is_empty() || !whole_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(NumberParseError::InvalidFormat(raw.to_string()));
    }

    let whole: i64 = whole_str
        .parse()
        .map_err(|_| NumberParseError::Overflow)?;

    let minor_frac: i64 = match frac_str {
        None | Some("") => 0,
        Some(f) => {
            if !f.bytes().all(|b| b.is_ascii_digit()) {
                return Err(NumberParseError::InvalidFormat(raw.to_string()));
            }
            match f.len() {
                1 => f.parse::<i64>().map_err(|_| NumberParseError::Overflow)? * 10,
                2 => f.parse::<i64>().map_err(|_| NumberParseError::Overflow)?,
                _ => {
                    // Round half-up if >2 fractional digits appear.
                    let two: i64 = f[..2]
                        .parse()
                        .map_err(|_| NumberParseError::Overflow)?;
                    let third = f.as_bytes()[2] - b'0';
                    if third >= 5 { two + 1 } else { two }
                }
            }
        }
    };

    whole
        .checked_mul(100)
        .and_then(|v| v.checked_add(minor_frac))
        .ok_or(NumberParseError::Overflow)
}

fn infer_format(s: &str) -> NumberFormat {
    let last_dot = s.rfind('.');
    let last_comma = s.rfind(',');

    match (last_dot, last_comma) {
        (Some(d), Some(c)) => {
            if c > d {
                NumberFormat::DotThousandsCommaDecimal
            } else {
                NumberFormat::CommaThousandsDotDecimal
            }
        }
        (Some(d), None) => {
            let dot_count = s.bytes().filter(|&b| b == b'.').count();
            let digits_after = s.len().saturating_sub(d + 1);
            if dot_count > 1 || digits_after == 3 {
                NumberFormat::DotThousandsCommaDecimal
            } else {
                NumberFormat::CommaThousandsDotDecimal
            }
        }
        (None, Some(c)) => {
            let comma_count = s.bytes().filter(|&b| b == b',').count();
            let digits_after = s.len().saturating_sub(c + 1);
            if comma_count > 1 || digits_after == 3 {
                NumberFormat::CommaThousandsDotDecimal
            } else {
                NumberFormat::DotThousandsCommaDecimal
            }
        }
        (None, None) => NumberFormat::DotThousandsCommaDecimal,
    }
}

/// Parses freeform user input (e.g. `"35000"`, `"35.000"`, `"42.50"`, `"Rp 120.000"`) into minor units.
pub fn parse_user_amount_input(input: &str, currency: &str) -> Result<i64, NumberParseError> {
    let cleaned: String = input
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if cleaned.is_empty() {
        return Err(NumberParseError::Empty);
    }
    let hint = if cleaned.contains('.') && cleaned.contains(',') {
        NumberFormat::Auto
    } else if cleaned.contains('.') || cleaned.contains(',') {
        // Respect Auto heuristics first, falling back to currency convention for ambiguous cases.
        let inferred = infer_format(&cleaned);
        let default_fmt = NumberFormat::default_for_currency(currency);
        if matches!(default_fmt, NumberFormat::DotThousandsCommaDecimal)
            && cleaned.bytes().filter(|&b| b == b'.').count() == 1
            && cleaned.rsplit('.').next().is_some_and(|p| p.len() == 3)
        {
            NumberFormat::DotThousandsCommaDecimal
        } else {
            inferred
        }
    } else {
        NumberFormat::Auto
    };
    parse_amount_minor(&cleaned, hint)
}

/// Normalizes captured currency symbols/codes to ISO-4217 uppercase codes.
pub fn normalize_currency(raw: &str) -> String {
    let cleaned = raw.trim().trim_end_matches('.');
    match cleaned.to_ascii_uppercase().as_str() {
        "RP" | "IDR" => "IDR".to_string(),
        "$" | "US$" | "USD" => "USD".to_string(),
        "€" | "EUR" => "EUR".to_string(),
        "S$" | "SGD" => "SGD".to_string(),
        "RM" | "MYR" => "MYR".to_string(),
        "£" | "GBP" => "GBP".to_string(),
        "¥" | "JPY" => "JPY".to_string(),
        "A$" | "AUD" => "AUD".to_string(),
        "฿" | "THB" => "THB".to_string(),
        "₱" | "PHP" => "PHP".to_string(),
        other if !other.is_empty() => other.to_string(),
        _ => crate::DEFAULT_CURRENCY.to_string(),
    }
}

/// Formats `amount_minor` (1/100th major units) cleanly for display with tabular figures.
pub fn format_amount_minor(amount_minor: i64, currency: &str) -> String {
    let neg = amount_minor < 0;
    let abs = amount_minor.unsigned_abs();
    let major = abs / 100;
    let cents = abs % 100;
    let code = normalize_currency(currency);
    let sign = if neg { "-" } else { "" };

    match code.as_str() {
        "IDR" => {
            let grouped = group_digits(major, '.');
            if cents == 0 {
                format!("{sign}Rp {grouped}")
            } else {
                format!("{sign}Rp {grouped},{cents:02}")
            }
        }
        "USD" => {
            let grouped = group_digits(major, ',');
            format!("{sign}${grouped}.{cents:02}")
        }
        "EUR" => {
            let grouped = group_digits(major, '.');
            format!("{sign}€{grouped},{cents:02}")
        }
        "SGD" => {
            let grouped = group_digits(major, ',');
            format!("{sign}S${grouped}.{cents:02}")
        }
        "MYR" => {
            let grouped = group_digits(major, ',');
            format!("{sign}RM {grouped}.{cents:02}")
        }
        "GBP" => {
            let grouped = group_digits(major, ',');
            format!("{sign}£{grouped}.{cents:02}")
        }
        "JPY" => {
            let grouped = group_digits(major, ',');
            format!("{sign}¥{grouped}")
        }
        other => {
            let grouped = group_digits(major, ',');
            if cents == 0 {
                format!("{sign}{other} {grouped}")
            } else {
                format!("{sign}{other} {grouped}.{cents:02}")
            }
        }
    }
}

/// Compact plain numeric representation without currency symbol (e.g. `120.000` for IDR).
pub fn format_plain_amount_minor(amount_minor: i64, currency: &str) -> String {
    let neg = amount_minor < 0;
    let abs = amount_minor.unsigned_abs();
    let major = abs / 100;
    let cents = abs % 100;
    let sign = if neg { "-" } else { "" };
    let code = normalize_currency(currency);
    if matches!(code.as_str(), "IDR" | "EUR" | "BRL" | "VND") {
        let grouped = group_digits(major, '.');
        if cents == 0 {
            format!("{sign}{grouped}")
        } else {
            format!("{sign}{grouped},{cents:02}")
        }
    } else {
        let grouped = group_digits(major, ',');
        format!("{sign}{grouped}.{cents:02}")
    }
}

fn group_digits(mut value: u64, sep: char) -> String {
    if value == 0 {
        return "0".to_string();
    }
    let mut parts = Vec::new();
    while value > 0 {
        parts.push(value % 1000);
        value /= 1000;
    }
    let mut out = String::new();
    for (idx, chunk) in parts.iter().rev().enumerate() {
        if idx == 0 {
            out.push_str(&chunk.to_string());
        } else {
            out.push(sep);
            out.push_str(&format!("{chunk:03}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_indonesian_and_us_number_formats() {
        assert_eq!(
            parse_amount_minor("35.000", NumberFormat::DotThousandsCommaDecimal).unwrap(),
            3_500_000
        );
        assert_eq!(
            parse_amount_minor("120.000,50", NumberFormat::DotThousandsCommaDecimal).unwrap(),
            12_000_050
        );
        assert_eq!(
            parse_amount_minor("1,250.50", NumberFormat::CommaThousandsDotDecimal).unwrap(),
            125_050
        );
        assert_eq!(
            parse_amount_minor("42.50", NumberFormat::CommaThousandsDotDecimal).unwrap(),
            4_250
        );
    }

    #[test]
    fn auto_format_handles_common_ambiguities() {
        assert_eq!(parse_amount_minor("35.000", NumberFormat::Auto).unwrap(), 3_500_000);
        assert_eq!(parse_amount_minor("1.250.000", NumberFormat::Auto).unwrap(), 125_000_000);
        assert_eq!(parse_amount_minor("120.000,50", NumberFormat::Auto).unwrap(), 12_000_050);
        assert_eq!(parse_amount_minor("1,250.50", NumberFormat::Auto).unwrap(), 125_050);
        assert_eq!(parse_amount_minor("42.50", NumberFormat::Auto).unwrap(), 4_250);
        assert_eq!(parse_amount_minor("50000", NumberFormat::Auto).unwrap(), 5_000_000);
    }

    #[test]
    fn formats_idr_and_usd_cleanly() {
        assert_eq!(format_amount_minor(3_500_000, "IDR"), "Rp 35.000");
        assert_eq!(format_amount_minor(12_000_050, "Rp"), "Rp 120.000,50");
        assert_eq!(format_amount_minor(4_250, "USD"), "$42.50");
        assert_eq!(format_amount_minor(125_050, "$"), "$1,250.50");
    }
}
