use crate::model::{BaseToken, GapKind, MergedSpan, TokenKind, TokenRole, VisualSpec, VisualToken};

/// Stage 1 Smart Tokenizer.
///
/// Emits typed spans without splitting naively on whitespace so glued tokens such as
/// `Rp35.000`, `$42.50`, `IDR50,000`, and `berhasil.` remain individually addressable:
/// - **Word:** `[\p{L}]+`
/// - **Number:** `\d+(?:[.,]\d+)*` (requiring a digit after `.` or `,` avoids swallowing trailing periods)
/// - **Symbol:** single non-alphanumeric, non-whitespace character
/// - **Gap:** tracks whether consecutive tokens were `Adjacent` or separated by `Whitespace`
pub fn tokenize(input: &str) -> Vec<BaseToken> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut prev_end: Option<usize> = None;

    while i < input.len() {
        let ch = input[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }

        let start = i;
        let kind;

        if ch.is_alphabetic() {
            kind = TokenKind::Word;
            i += ch.len_utf8();
            while i < input.len() {
                let next = input[i..].chars().next().unwrap();
                if next.is_alphabetic() {
                    i += next.len_utf8();
                } else {
                    break;
                }
            }
        } else if ch.is_ascii_digit() {
            kind = TokenKind::Number;
            i += ch.len_utf8();
            while i < input.len() {
                let b = bytes[i];
                if b.is_ascii_digit() {
                    i += 1;
                } else if (b == b'.' || b == b',')
                    && i + 1 < bytes.len()
                    && bytes[i + 1].is_ascii_digit()
                {
                    i += 2;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
        } else {
            kind = TokenKind::Symbol;
            i += ch.len_utf8();
        }

        let gap_before = prev_end.map(|end| {
            if start > end {
                GapKind::Whitespace
            } else {
                GapKind::Adjacent
            }
        });

        let index = tokens.len();
        tokens.push(BaseToken {
            index,
            text: input[start..i].to_string(),
            kind,
            start,
            end: i,
            gap_before,
        });
        prev_end = Some(i);
    }

    tokens
}

impl VisualSpec {
    pub fn from_text(source_text: impl Into<String>) -> Self {
        let source_text = source_text.into();
        let base_tokens = tokenize(&source_text);
        let roles = vec![TokenRole::Ignore; base_tokens.len()];
        Self {
            source_text,
            base_tokens,
            merges: Vec::new(),
            roles,
        }
    }

    /// Projects base tokens + lossless merged ranges + assigned roles into visual chips.
    pub fn visual_tokens(&self) -> Vec<VisualToken> {
        let mut merges = self.merges.clone();
        merges.sort_by_key(|m| (m.start_token, m.end_token));

        let mut out = Vec::new();
        let mut idx = 0usize;
        let mut merge_cursor = 0usize;

        while idx < self.base_tokens.len() {
            while merge_cursor < merges.len() && merges[merge_cursor].end_token < idx {
                merge_cursor += 1;
            }

            let visual_index = out.len();
            let role = self.roles.get(visual_index).copied().unwrap_or(TokenRole::Ignore);

            if let Some(m) = merges.get(merge_cursor)
                && m.start_token == idx
                && m.end_token >= m.start_token
                && m.end_token < self.base_tokens.len()
            {
                let first = &self.base_tokens[m.start_token];
                let last = &self.base_tokens[m.end_token];
                let text = self
                    .source_text
                    .get(first.start..last.end)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| {
                        self.base_tokens[m.start_token..=m.end_token]
                            .iter()
                            .map(|t| t.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    });
                let kind = if self.base_tokens[m.start_token..=m.end_token]
                    .iter()
                    .all(|t| t.kind == TokenKind::Number)
                {
                    TokenKind::Number
                } else if self.base_tokens[m.start_token..=m.end_token]
                    .iter()
                    .any(|t| t.kind == TokenKind::Word)
                {
                    TokenKind::Word
                } else {
                    TokenKind::Symbol
                };

                out.push(VisualToken {
                    visual_index,
                    start_token: m.start_token,
                    end_token: m.end_token,
                    text,
                    kind,
                    is_merged: m.end_token > m.start_token,
                    gap_before: first.gap_before,
                    role,
                });
                idx = m.end_token + 1;
                merge_cursor += 1;
            } else {
                let tok = &self.base_tokens[idx];
                out.push(VisualToken {
                    visual_index,
                    start_token: idx,
                    end_token: idx,
                    text: tok.text.clone(),
                    kind: tok.kind,
                    is_merged: false,
                    gap_before: tok.gap_before,
                    role,
                });
                idx += 1;
            }
        }

        out
    }

    /// Assigns a role to `visual_index`, automatically enforcing single-Amount and single-Currency constraints.
    pub fn set_role(&mut self, visual_index: usize, role: TokenRole) {
        let len = self.visual_tokens().len();
        if visual_index >= len {
            return;
        }
        if self.roles.len() != len {
            self.roles.resize(len, TokenRole::Ignore);
        }
        if matches!(role, TokenRole::Amount | TokenRole::Currency) {
            for (i, existing) in self.roles.iter_mut().enumerate() {
                if i != visual_index && *existing == role {
                    *existing = TokenRole::Ignore;
                }
            }
        }
        self.roles[visual_index] = role;
    }

    /// Cycles a token's role on tap (`Ignore -> Anchor -> Amount -> Currency -> Ignore`),
    /// smartly defaulting numbers straight to `Amount` first when no `Amount` is assigned yet.
    pub fn cycle_role(&mut self, visual_index: usize) -> TokenRole {
        let tokens = self.visual_tokens();
        let Some(tok) = tokens.get(visual_index) else {
            return TokenRole::Ignore;
        };
        let has_amount = tokens.iter().any(|t| t.role == TokenRole::Amount);
        let next = match tok.role {
            TokenRole::Ignore => {
                if tok.kind == TokenKind::Number && !has_amount {
                    TokenRole::Amount
                } else {
                    TokenRole::Anchor
                }
            }
            TokenRole::Anchor => {
                if tok.kind == TokenKind::Number {
                    TokenRole::Amount
                } else {
                    TokenRole::Currency
                }
            }
            TokenRole::Amount => TokenRole::Ignore,
            TokenRole::Currency => TokenRole::Ignore,
        };
        self.set_role(visual_index, next);
        next
    }

    /// Merges contiguous visual tokens `[a..=b]` into one compound token, preserving roles elsewhere.
    pub fn merge_visual_range(&mut self, a: usize, b: usize) -> bool {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        if lo == hi {
            return false;
        }
        let tokens = self.visual_tokens();
        if hi >= tokens.len() {
            return false;
        }

        let base_start = tokens[lo].start_token;
        let base_end = tokens[hi].end_token;
        if base_end <= base_start {
            return false;
        }

        // Preserve the strongest non-Ignore role among merged tokens (defaulting to Anchor if any was Anchor/Currency).
        let merged_role = tokens[lo..=hi]
            .iter()
            .map(|t| t.role)
            .find(|r| *r != TokenRole::Ignore)
            .unwrap_or(TokenRole::Ignore);

        let mut new_roles = Vec::with_capacity(tokens.len() - (hi - lo));
        for (i, t) in tokens.iter().enumerate() {
            if i < lo || i > hi {
                new_roles.push(t.role);
            } else if i == lo {
                new_roles.push(merged_role);
            }
        }

        self.merges
            .retain(|m| m.end_token < base_start || m.start_token > base_end);
        self.merges.push(MergedSpan {
            start_token: base_start,
            end_token: base_end,
        });
        self.merges.sort_by_key(|m| m.start_token);
        self.roles = new_roles;
        true
    }

    /// Splits a merged visual token back into its constituent base tokens.
    pub fn unmerge_visual(&mut self, visual_index: usize) -> bool {
        let tokens = self.visual_tokens();
        let Some(tok) = tokens.get(visual_index) else {
            return false;
        };
        if !tok.is_merged {
            return false;
        }
        let count = tok.end_token - tok.start_token + 1;
        let old_role = tok.role;

        let mut new_roles = Vec::with_capacity(tokens.len() + count - 1);
        for (i, t) in tokens.iter().enumerate() {
            if i == visual_index {
                for j in 0..count {
                    // Only keep Amount/Currency on the first sub-token; Anchor stays Anchor across split pieces.
                    let sub_role = match old_role {
                        TokenRole::Anchor => TokenRole::Anchor,
                        TokenRole::Ignore => TokenRole::Ignore,
                        other => {
                            if j == 0 {
                                other
                            } else {
                                TokenRole::Ignore
                            }
                        }
                    };
                    new_roles.push(sub_role);
                }
            } else {
                new_roles.push(t.role);
            }
        }

        self.merges
            .retain(|m| !(m.start_token == tok.start_token && m.end_token == tok.end_token));
        self.roles = new_roles;
        true
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_glued_currencies_numbers_and_trailing_periods() {
        let text = "Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291";
        let tokens = tokenize(text);
        let texts: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(
            texts,
            vec![
                "Pembayaran",
                "Rp",
                "35.000",
                "di",
                "Kopi",
                "Kenangan",
                "berhasil",
                ".",
                "Ref",
                ":",
                "88291",
            ]
        );
        assert_eq!(tokens[1].kind, TokenKind::Word);
        assert_eq!(tokens[1].gap_before, Some(GapKind::Whitespace));
        assert_eq!(tokens[2].kind, TokenKind::Number);
        assert_eq!(tokens[2].gap_before, Some(GapKind::Adjacent));
        assert_eq!(tokens[7].kind, TokenKind::Symbol);
        assert_eq!(tokens[7].gap_before, Some(GapKind::Adjacent));
    }

    #[test]
    fn tokenizes_decimal_formats_without_eating_trailing_period() {
        let tokens = tokenize("Paid $42.50 at cafe. Total IDR120.000,00.");
        let texts: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(
            texts,
            vec!["Paid", "$", "42.50", "at", "cafe", ".", "Total", "IDR", "120.000,00", "."]
        );
        assert_eq!(tokens[2].kind, TokenKind::Number);
        assert_eq!(tokens[8].kind, TokenKind::Number);
        assert_eq!(tokens[9].kind, TokenKind::Symbol);
    }

    #[test]
    fn merge_and_unmerge_are_lossless() {
        let mut spec = VisualSpec::from_text("Transfer Virtual Account Rp. 50.000");
        // Tokens: 0=Transfer, 1=Virtual, 2=Account, 3=Rp, 4=., 5=50.000
        assert_eq!(spec.visual_tokens().len(), 6);
        assert!(spec.merge_visual_range(1, 2)); // Virtual Account
        assert!(spec.merge_visual_range(2, 3)); // Rp.
        let merged = spec.visual_tokens();
        assert_eq!(merged.len(), 4);
        assert_eq!(merged[1].text, "Virtual Account");
        assert!(merged[1].is_merged);
        assert_eq!(merged[2].text, "Rp.");
        assert!(merged[2].is_merged);

        assert!(spec.unmerge_visual(1));
        assert!(spec.unmerge_visual(3));
        assert_eq!(spec.visual_tokens().len(), 6);
        assert_eq!(spec.visual_tokens()[1].text, "Virtual");
        assert_eq!(spec.visual_tokens()[2].text, "Account");
    }
}
