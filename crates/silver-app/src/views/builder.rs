use rune::{col, el, row, text, El, ScrollSpec, Spring};
use silver_core::model::{NumberFormat, RuleType, TokenRole};
use silver_core::number::format_amount_minor;
use silver_core::tutorial::TutorialStep;

use crate::shader::etched_chip;
use crate::state::AppState;
use crate::theme::{fonts, BezelAccent, SilverPalette};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field, section_label,
};

pub fn builder_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };

    let header_title = if b.tutorial_mode {
        "INTERACTIVE TUTORIAL"
    } else if b.editing_rule_id.is_some() {
        "EDIT RULE"
    } else {
        "VISUAL RULE BUILDER"
    };

    let top_bar = row()
        .w_full()
        .pb(10.0)
        .justify_between()
        .center_y()
        .child(
            etched_pill_button(
                "builder-back",
                if b.tutorial_mode { "Skip" } else { "‹ Back" },
                p,
                BezelAccent::Silver,
                p.text_secondary,
                light_angle,
            )
            .on_press(|st: &mut AppState| {
                if st.builder.as_ref().is_some_and(|x| x.tutorial_mode) {
                    st.finish_tutorial();
                } else {
                    st.builder = None;
                }
            }),
        )
        .child(text(header_title).font(fonts::BRAND).color(p.text_primary))
        .child(if b.tutorial_mode {
            etched_pill_button(
                "tutorial-finish-top",
                "Done",
                p,
                BezelAccent::Verdigris,
                p.verdigris,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.finish_tutorial())
        } else {
            etched_pill_button(
                "builder-adv-toggle",
                if b.advanced_mode { "Visual" } else { "Regex" },
                p,
                if b.advanced_mode {
                    BezelAccent::Gold
                } else {
                    BezelAccent::Silver
                },
                if b.advanced_mode { p.gold } else { p.text_secondary },
                light_angle,
            )
            .on_press(|st: &mut AppState| st.builder_toggle_advanced_mode())
        });

    let mut body = col().w_full().gap(12.0);

    // Phase 2: 20-second Interactive Tutorial Guide Banner
    if b.tutorial_mode {
        body = body.child(tutorial_banner(s, b.tutorial_step, p, light_angle));
    }

    // Rule Name & Rule Type (hidden during tutorial to keep onboarding ultra-focused)
    if !b.tutorial_mode {
        let name_field = etched_text_field(
            "builder-rule-name",
            &b.rule_name,
            "Rule name (e.g. BCA QRIS Payment)",
            fonts::BODY,
            p,
            light_angle,
            40.0,
        )
        .on_edit_opt(|st: &mut AppState| st.builder.as_mut().map(|x| &mut x.rule_name));

        let mut type_row = row().w_full().gap(6.0);
        for rt in [
            RuleType::Expense,
            RuleType::Income,
            RuleType::Transfer,
            RuleType::Ignore,
        ] {
            let active = b.rule_type == rt;
            let accent = if active {
                match rt {
                    RuleType::Income => BezelAccent::Verdigris,
                    RuleType::Ignore => BezelAccent::Danger,
                    _ => BezelAccent::SilverBright,
                }
            } else {
                BezelAccent::Subtle
            };
            type_row = type_row.child(
                etched_pill_button(
                    format!("rule-type-{}", rt.as_str()),
                    rt.label(),
                    p,
                    accent,
                    if active { p.text_primary } else { p.text_secondary },
                    light_angle,
                )
                .grow(1.0)
                .on_press(move |st: &mut AppState| st.builder_set_rule_type(rt)),
            );
        }

        let mut fmt_row = row().w_full().gap(6.0);
        for fmt in [
            NumberFormat::Auto,
            NumberFormat::DotThousandsCommaDecimal,
            NumberFormat::CommaThousandsDotDecimal,
        ] {
            let active = b.number_format == fmt;
            fmt_row = fmt_row.child(
                etched_pill_button(
                    format!("num-fmt-{}", fmt.as_str()),
                    fmt.label(),
                    p,
                    if active {
                        BezelAccent::SilverBright
                    } else {
                        BezelAccent::Subtle
                    },
                    if active { p.text_primary } else { p.text_secondary },
                    light_angle,
                )
                .grow(1.0)
                .on_press(move |st: &mut AppState| st.builder_set_number_format(fmt)),
            );
        }

        let mut meta_card = col()
            .w_full()
            .padding(14.0)
            .gap(10.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(section_label("RULE CONFIG", p))
                    .child(
                        text(b.app_name.clone())
                            .font(fonts::CAPTION)
                            .color(p.text_secondary),
                    ),
            )
            .child(name_field)
            .child(type_row);

        if b.rule_type != RuleType::Ignore {
            meta_card = meta_card
                .child(section_label("NUMBER FORMAT", p))
                .child(fmt_row);
        }

        body = body.child(etched_card(
            meta_card,
            p,
            BezelAccent::Silver,
            &s.light_dir,
            0.0,
        ));
    }

    // Visual Token Editor Canvas (tappable + mergeable tabular monospace chips)
    let visual_tokens = b.visual_spec.visual_tokens();
    let mut chip_wrap = row().w_full().gap(7.0).flex_wrap();
    for tok in &visual_tokens {
        let idx = tok.visual_index;
        let selected = b.selected_token == Some(idx);
        let merge_start = b.merge_range_start == Some(idx);
        let (chip_bg, chip_fg, bezel, tag) = match tok.role {
            TokenRole::Ignore => (p.chip_ignore_bg, p.text_secondary, BezelAccent::Subtle, None),
            TokenRole::Anchor => (
                p.chip_anchor_bg,
                p.text_primary,
                BezelAccent::SilverBright,
                Some("ANC"),
            ),
            TokenRole::Amount => (p.chip_amount_bg, p.gold, BezelAccent::Gold, Some("AMT")),
            TokenRole::Currency => (
                p.chip_currency_bg,
                p.verdigris,
                BezelAccent::Verdigris,
                Some("CUR"),
            ),
        };

        let effective_bezel = if merge_start {
            BezelAccent::Gold
        } else if selected && tok.role == TokenRole::Ignore {
            BezelAccent::Silver
        } else {
            bezel
        };

        let mut chip_content = row().center_y().gap(5.0).child(
            text(tok.text.clone())
                .font(fonts::TOKEN_CHIP)
                .color(chip_fg),
        );
        if let Some(tag_text) = tag {
            chip_content = chip_content.child(
                text(tag_text)
                    .font(fonts::SECTION_LABEL)
                    .color(chip_fg),
            );
        }
        if tok.is_merged {
            chip_content = chip_content.child(
                text("⊕")
                    .font(fonts::CAPTION)
                    .color(p.text_muted),
            );
        }

        let chip_el = el()
            .key(format!("token-chip-{idx}"))
            .px(10.0)
            .h(34.0)
            .center()
            .fill(chip_bg)
            .press(p.surface_pressed)
            .press_scale(0.95)
            .motion(Spring::new(0.20, 0.82))
            .on_press(move |st: &mut AppState| st.builder_tap_token(idx))
            .child(chip_content);

        let thickness = if selected || merge_start { 1.65 } else { 1.15 };
        chip_wrap = chip_wrap.child(etched_chip(
            chip_el,
            p,
            effective_bezel,
            9.0,
            thickness,
            light_angle,
        ));
    }

    // Selected Token Inspector (explicit role pills + Merge Prev / Merge Next / Range / Unmerge)
    let inspector = if let Some(sel_idx) = b.selected_token
        && let Some(sel_tok) = visual_tokens.get(sel_idx)
    {
        let mut role_row = row().w_full().gap(6.0);
        for role in [
            TokenRole::Amount,
            TokenRole::Anchor,
            TokenRole::Currency,
            TokenRole::Ignore,
        ] {
            let active = sel_tok.role == role;
            let (accent, fg) = match role {
                TokenRole::Amount => (BezelAccent::Gold, p.gold),
                TokenRole::Anchor => (BezelAccent::SilverBright, p.text_primary),
                TokenRole::Currency => (BezelAccent::Verdigris, p.verdigris),
                TokenRole::Ignore => (BezelAccent::Subtle, p.text_secondary),
            };
            role_row = role_row.child(
                etched_pill_button(
                    format!("role-set-{role:?}"),
                    role.label(),
                    p,
                    if active { accent } else { BezelAccent::Subtle },
                    if active { fg } else { p.text_muted },
                    light_angle,
                )
                .grow(1.0)
                .on_press(move |st: &mut AppState| st.builder_set_selected_role(role)),
            );
        }

        let mut merge_row = row().w_full().gap(6.0);
        if sel_idx > 0 {
            merge_row = merge_row.child(
                etched_pill_button(
                    "token-merge-prev",
                    "← Merge Prev",
                    p,
                    BezelAccent::Silver,
                    p.text_primary,
                    light_angle,
                )
                .on_press(|st: &mut AppState| st.builder_merge_selected_with_delta(-1)),
            );
        }
        if sel_idx + 1 < visual_tokens.len() {
            merge_row = merge_row.child(
                etched_pill_button(
                    "token-merge-next",
                    "Merge Next →",
                    p,
                    BezelAccent::Silver,
                    p.text_primary,
                    light_angle,
                )
                .on_press(|st: &mut AppState| st.builder_merge_selected_with_delta(1)),
            );
        }
        merge_row = merge_row.child(
            etched_pill_button(
                "token-merge-range",
                if b.merge_range_start.is_some() {
                    "Tap end chip…"
                } else {
                    "Merge Range"
                },
                p,
                if b.merge_range_start.is_some() {
                    BezelAccent::Gold
                } else {
                    BezelAccent::Subtle
                },
                if b.merge_range_start.is_some() {
                    p.gold
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .on_press(|st: &mut AppState| st.builder_toggle_merge_range()),
        );
        if sel_tok.is_merged {
            merge_row = merge_row.child(
                etched_pill_button(
                    "token-unmerge",
                    "Unmerge",
                    p,
                    BezelAccent::Danger,
                    p.danger,
                    light_angle,
                )
                .on_press(|st: &mut AppState| st.builder_unmerge_selected()),
            );
        }

        Some(
            col()
                .w_full()
                .pt(10.0)
                .gap(8.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.subtle_rim)
                .child(
                    text(format!("Selected: {}", sel_tok.text))
                        .font(fonts::CAPTION)
                        .color(p.text_secondary),
                )
                .child(role_row)
                .child(merge_row),
        )
    } else {
        None
    };

    let mut token_card = col()
        .key("token-canvas-card")
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(section_label("TAP TOKENS TO MARK ROLES", p))
                .child(
                    text("Tap chips to assign roles · select to merge adjacent tokens")
                        .w_full()
                        .wrap()
                        .font(fonts::CAPTION)
                        .color(p.text_muted),
                ),
        )
        .child(chip_wrap);

    if let Some(insp) = inspector {
        token_card = token_card.child(insp);
    }

    body = body.child(etched_card(
        token_card,
        p,
        BezelAccent::SilverBright,
        &s.light_dir,
        0.0,
    ));

    // Advanced Mode: editable compiled Rust regex
    if b.advanced_mode && !b.tutorial_mode {
        let regex_field = etched_text_field(
            "advanced-regex-input",
            &b.advanced_regex,
            "(?is)...(?P<amount>\\d+(?:[.,]\\d+)*)...",
            fonts::CODE,
            p,
            light_angle,
            64.0,
        )
        .on_edit_opt(|st: &mut AppState| st.builder.as_mut().map(|x| &mut x.advanced_regex));

        let adv_card = col()
            .w_full()
            .padding(14.0)
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(section_label("ADVANCED RUST REGEX", p))
                    .child(
                        etched_pill_button(
                            "apply-advanced-regex",
                            "Test Regex",
                            p,
                            BezelAccent::Gold,
                            p.gold,
                            light_angle,
                        )
                        .on_press(|st: &mut AppState| st.recompute_builder_preview()),
                    ),
            )
            .child(regex_field)
            .child(
                text("Linear-time Rust regex engine (ReDoS-safe). Use (?P<amount>...) and optional (?P<currency>...).")
                    .w_full()
                    .wrap()
                    .font(fonts::CAPTION)
                    .color(p.text_muted),
            );
        body = body.child(etched_card(adv_card, p, BezelAccent::Gold, &s.light_dir, 0.0));
    } else if !b.compiled_regex.is_empty() {
        let compiled_pill = col()
            .w_full()
            .padding(12.0)
            .gap(4.0)
            .child(section_label("COMPILED PATTERN", p))
            .child(
                text(b.compiled_regex.clone())
                    .w_full()
                    .wrap_anywhere()
                    .font(fonts::CODE)
                    .color(p.text_secondary),
            );
        body = body.child(etched_card(
            compiled_pill,
            p,
            BezelAccent::Subtle,
            &s.light_dir,
            0.0,
        ));
    }

    if let Some(ref err) = b.compile_error {
        body = body.child(
            text(err.clone())
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.gold),
        );
    }

    // Live Preview Section (3 mock notifications in Tutorial Mode, OR all historical app alerts in Real Mode!)
    if b.tutorial_mode {
        body = body.child(tutorial_live_preview(s, p, light_angle));
    } else {
        body = body.child(historical_live_preview(s, p, light_angle));
    }

    // Footer primary CTA
    let footer_cta = if b.tutorial_mode {
        etched_action_button(
            "tutorial-finish-cta",
            if b.tutorial_step == TutorialStep::Complete {
                "Start Using Silver →"
            } else {
                "Finish Tutorial"
            },
            p,
            BezelAccent::Verdigris,
            p.verdigris,
            light_angle,
        )
        .on_press(|st: &mut AppState| st.finish_tutorial())
    } else {
        etched_action_button(
            "builder-save-rule",
            "Save Rule & Re-parse App",
            p,
            BezelAccent::SilverBright,
            p.text_primary,
            light_angle,
        )
        .on_press(|st: &mut AppState| st.save_builder_rule())
    };

    col()
        .w_full()
        .h_full()
        .gap(8.0)
        .child(top_bar)
        .child(
            body.grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(12.0),
        )
        .child(el().pt(6.0).child(footer_cta))
}

fn tutorial_banner(
    s: &AppState,
    step: TutorialStep,
    p: SilverPalette,
    light_angle: f32,
) -> El {
    let steps = [
        (1, "1. Amount"),
        (2, "2. Anchors"),
        (3, "3. Merge"),
    ];
    let mut step_pills = row().w_full().gap(6.0);
    for (num, label) in steps {
        let done = step == TutorialStep::Complete || step.number() > num;
        let current = step != TutorialStep::Complete && step.number() == num;
        let (accent, fg) = if done {
            (BezelAccent::Verdigris, p.verdigris)
        } else if current {
            (BezelAccent::Gold, p.gold)
        } else {
            (BezelAccent::Subtle, p.text_muted)
        };
        step_pills = step_pills.child(
            etched_chip(
                el().grow(1.0).h(26.0).center().fill(p.surface).child(
                    text(label).font(fonts::CAPTION).color(fg),
                ),
                p,
                accent,
                999.0,
                1.1,
                light_angle,
            ),
        );
    }

    let card = col()
        .key("tutorial-banner")
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .child(step_pills)
        .child(
            text(step.title())
                .font(fonts::CARD_TITLE)
                .color(if step == TutorialStep::Complete {
                    p.verdigris
                } else {
                    p.gold
                }),
        )
        .child(
            text(step.instruction())
                .w_full()
                .wrap()
                .font(fonts::BODY)
                .color(p.text_secondary),
        );

    etched_card(
        card,
        p,
        if step == TutorialStep::Complete {
            BezelAccent::Verdigris
        } else {
            BezelAccent::Gold
        },
        &s.light_dir,
        0.0,
    )
}

fn tutorial_live_preview(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };
    let mut list = col()
        .w_full()
        .gap(8.0)
        .child(section_label("LIVE PREVIEW (3 BUILT-IN MOCKS)", p));

    for (mock, preview) in &b.tutorial_preview {
        let false_positive = preview.matched && !mock.is_real_payment;
        let good_match = preview.matched && mock.is_real_payment;
        let (status, status_col, accent) = if good_match {
            let amt = preview
                .amount_minor
                .map(|m| format!("MATCHED · {}", format_amount_minor(m, "IDR")))
                .unwrap_or_else(|| "MATCHED".into());
            (amt, p.verdigris, BezelAccent::Verdigris)
        } else if false_positive {
            (
                "FALSE POSITIVE — ADD ANCHORS".into(),
                p.danger,
                BezelAccent::Danger,
            )
        } else if !mock.is_real_payment {
            ("REJECTED (GOOD)".into(), p.text_muted, BezelAccent::Subtle)
        } else {
            ("NOT MATCHED YET".into(), p.gold, BezelAccent::Subtle)
        };

        let row_card = col()
            .key(format!("tut-mock-{}", mock.id))
            .w_full()
            .padding(12.0)
            .gap(5.0)
            .fill(p.surface)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(text(mock.label).font(fonts::BUTTON).color(p.text_primary))
                    .child(text(status).font(fonts::AMOUNT_SM).color(status_col)),
            )
            .child(
                text(mock.body)
                    .w_full()
                    .wrap()
                    .font(fonts::CODE)
                    .color(if preview.matched {
                        p.text_primary
                    } else {
                        p.text_muted
                    }),
            );
        list = list.child(etched_chip(row_card, p, accent, 12.0, 1.15, light_angle));
    }

    list
}

fn historical_live_preview(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };
    let matched_count = b
        .historical_preview
        .iter()
        .filter(|r| r.preview.matched)
        .count();
    let total = b.historical_preview.len();

    let mut list = col().w_full().gap(8.0).child(
        row()
            .w_full()
            .justify_between()
            .center_y()
            .child(section_label("LIVE HISTORICAL PREVIEW", p))
            .child(
                text(format!("{matched_count} of {total} matched"))
                    .font(fonts::AMOUNT_SM)
                    .color(if matched_count > 0 {
                        p.verdigris
                    } else {
                        p.text_muted
                    }),
            ),
    );

    for row_item in &b.historical_preview {
        let hit = row_item.preview.matched;
        let badge = if hit {
            if b.rule_type == RuleType::Ignore {
                "WILL IGNORE".to_string()
            } else if let Some(amt) = row_item.preview.amount_minor {
                let cur = row_item
                    .preview
                    .currency
                    .as_deref()
                    .unwrap_or(&s.active_currency);
                format!("→ {}", format_amount_minor(amt, cur))
            } else {
                "PARSE ERROR".to_string()
            }
        } else {
            "UNMATCHED".to_string()
        };

        let badge_col = if hit {
            if b.rule_type == RuleType::Ignore {
                p.gold
            } else if row_item.preview.amount_minor.is_some() {
                p.verdigris
            } else {
                p.danger
            }
        } else {
            p.text_muted
        };

        let card = col()
            .key(format!("hist-prev-{}", row_item.notification.id))
            .w_full()
            .padding(10.0)
            .gap(4.0)
            .fill(p.surface)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(
                        text(row_item.notification.title.clone())
                            .font(fonts::CAPTION)
                            .color(if hit { p.text_primary } else { p.text_muted }),
                    )
                    .child(text(badge).font(fonts::AMOUNT_SM).color(badge_col)),
            )
            .child(
                text(row_item.notification.body.clone())
                    .w_full()
                    .wrap()
                    .font(fonts::CODE)
                    .color(if hit { p.text_primary } else { p.text_muted }),
            );

        list = list.child(etched_chip(
            card,
            p,
            if hit {
                BezelAccent::Verdigris
            } else {
                BezelAccent::Subtle
            },
            10.0,
            1.1,
            light_angle,
        ));
    }

    list
}
