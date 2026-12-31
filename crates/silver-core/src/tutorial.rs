use crate::compiler::{compile_regex_checked, compile_visual_spec, evaluate_regex, MatchPreview};
use crate::model::{NumberFormat, RuleType, TokenRole, VisualSpec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialMockNotification {
    pub id: &'static str,
    pub label: &'static str,
    pub is_real_payment: bool,
    pub title: &'static str,
    pub body: &'static str,
}

impl TutorialMockNotification {
    pub fn combined_text(&self) -> String {
        format!("{}\n{}", self.title, self.body)
    }
}

/// Phase 2 built-in 3 mock notifications for the ~20-second interactive tutorial:
/// 1) Real payment, 2) Promo/cashback alert, 3) Failed transaction.
pub fn tutorial_mock_notifications() -> [TutorialMockNotification; 3] {
    [
        TutorialMockNotification {
            id: "payment",
            label: "Real payment",
            is_real_payment: true,
            title: "GoPay",
            body: "Pembayaran Rp. 35.000 di Kopi Kenangan berhasil. Ref: 88291",
        },
        TutorialMockNotification {
            id: "promo",
            label: "Promo ad",
            is_real_payment: false,
            title: "GoPay Promo",
            body: "Promo Cashback Rp. 50.000! Klaim sekarang di aplikasi.",
        },
        TutorialMockNotification {
            id: "failed",
            label: "Failed payment",
            is_real_payment: false,
            title: "GoPay",
            body: "Pembayaran Rp. 35.000 di Kopi Kenangan gagal. Saldo tidak cukup.",
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TutorialStep {
    MarkAmount,
    AddAnchors,
    MergeTokens,
    Complete,
}

impl TutorialStep {
    pub fn number(self) -> usize {
        match self {
            Self::MarkAmount => 1,
            Self::AddAnchors => 2,
            Self::MergeTokens => 3,
            Self::Complete => 3,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::MarkAmount => "Tap the price",
            Self::AddAnchors => "Pick the clue words",
            Self::MergeTokens => "Glue pieces together (optional)",
            Self::Complete => "You got it!",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Self::MarkAmount => "Tap 35.000 to show Silver where the price is.",
            Self::AddAnchors => "Uh oh — Silver caught the ad and failed payment too! Tap Pembayaran and berhasil so Silver knows which ones are real.",
            Self::MergeTokens => "Need to stick two split pieces like Rp and . together? Tap Rp, then Join Right. Or just tap Finish!",
            Self::Complete => "Silver now catches only the real payment and skips ads and failed messages.",
        }
    }
}

pub fn tutorial_initial_spec() -> VisualSpec {
    let mocks = tutorial_mock_notifications();
    VisualSpec::from_text(mocks[0].body)
}

/// Evaluates the user's current tutorial visual spec against the 3 built-in mock notifications.
pub fn evaluate_tutorial_mocks(spec: &VisualSpec) -> Vec<(TutorialMockNotification, MatchPreview)> {
    let mocks = tutorial_mock_notifications();
    let compiled = compile_visual_spec(spec, RuleType::Expense)
        .ok()
        .and_then(|pat| compile_regex_checked(&pat, RuleType::Expense).ok());

    mocks
        .into_iter()
        .map(|mock| {
            let preview = match &compiled {
                Some(re) => evaluate_regex(
                    re,
                    RuleType::Expense,
                    NumberFormat::DotThousandsCommaDecimal,
                    "IDR",
                    &mock.combined_text(),
                ),
                None => MatchPreview {
                    matched: false,
                    raw_amount: None,
                    amount_minor: None,
                    currency: None,
                    parse_error: None,
                },
            };
            (mock, preview)
        })
        .collect()
}

/// Checks whether the tutorial state satisfies advancing from `current`.
pub fn tutorial_step_satisfied(spec: &VisualSpec, current: TutorialStep) -> bool {
    let tokens = spec.visual_tokens();
    let has_amount = tokens.iter().any(|t| t.role == TokenRole::Amount);
    match current {
        TutorialStep::MarkAmount => has_amount,
        TutorialStep::AddAnchors => {
            if !has_amount {
                return false;
            }
            let results = evaluate_tutorial_mocks(spec);
            results.len() == 3
                && results[0].1.matched
                && !results[1].1.matched
                && !results[2].1.matched
        }
        TutorialStep::MergeTokens => tokens.iter().any(|t| t.is_merged),
        TutorialStep::Complete => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_progression_filters_promo_and_failed_alerts() {
        let mut spec = tutorial_initial_spec();
        // Body: "Pembayaran Rp. 35.000 di Kopi Kenangan berhasil. Ref: 88291"
        // Tokens: 0=Pembayaran, 1=Rp, 2=., 3=35.000, 4=di, 5=Kopi, 6=Kenangan, 7=berhasil, 8=., 9=Ref, 10=:, 11=88291
        assert!(!tutorial_step_satisfied(&spec, TutorialStep::MarkAmount));

        // Step 1: Mark 35.000 as Amount -> all 3 mocks match!
        spec.set_role(3, TokenRole::Amount);
        assert!(tutorial_step_satisfied(&spec, TutorialStep::MarkAmount));
        let r1 = evaluate_tutorial_mocks(&spec);
        assert!(r1[0].1.matched && r1[1].1.matched && r1[2].1.matched);

        // Step 2: Mark Pembayaran & berhasil as Anchors -> promo & failed drop out!
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(7, TokenRole::Anchor);
        assert!(tutorial_step_satisfied(&spec, TutorialStep::AddAnchors));
        let r2 = evaluate_tutorial_mocks(&spec);
        assert!(r2[0].1.matched);
        assert!(!r2[1].1.matched);
        assert!(!r2[2].1.matched);

        // Step 3: Merge Rp + . -> Rp.
        assert!(spec.merge_visual_range(1, 2));
        assert!(tutorial_step_satisfied(&spec, TutorialStep::MergeTokens));
    }
}
