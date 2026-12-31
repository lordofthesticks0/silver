use std::f32::consts::PI;

use rune::{col, el, icon, row, text, Color, El, Haptic, ScrollSpec, Tx};
use silver_core::model::{NumberFormat, RuleType, TokenRole};
use silver_core::number::format_amount_minor;
use silver_core::tutorial::TutorialStep;

use crate::icons;
use crate::motion;
use crate::shader::edge_bezel;
use crate::state::AppState;
use crate::theme::{fonts, radii, space, BezelAccent, SilverPalette};
use crate::views::{
    flat_card, flat_text_field, hero_card, icon_button, primary_cta_button, section_label,
    segmented_control, tonal_button,
};

pub fn builder_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };

    let header_title = if b.tutorial_mode {
        "How It Works"
    } else if b.editing_rule_id.is_some() {
        "Edit Rule"
    } else {
        "Teach Silver"
    };

    let top_bar = row()
        .w_full()
        .pb(8.0)
        .justify_between()
        .center_y()
        .gap(10.0)
        .child(
            icon_button(
                "builder-back",
                &icons::BACK,
                if b.tutorial_mode { "Skip tutorial" } else { "Back" },
                p,
            )
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                if st.builder.as_ref().is_some_and(|x| x.tutorial_mode) {
                    st.finish_tutorial();
                } else {
                    st.builder = None;
                }
            }),
        )
        .child(
            text(header_title)
                .font(fonts::COMPACT_TITLE)
                .color(p.text_primary),
        )
        .child(if b.tutorial_mode {
            tonal_button("tutorial-finish-top", "Done", p, None)
                .h(34.0)
                .px(14.0)
                .on_press(|st: &mut AppState| st.finish_tutorial())
        } else {
            tonal_button(
                "builder-adv-toggle",
                if b.advanced_mode { "Visual" } else { "Regex" },
                p,
                if b.advanced_mode {
                    Some(BezelAccent::SilverBright)
                } else {
                    None
                },
            )
            .h(34.0)
            .px(13.0)
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                st.builder_toggle_advanced_mode();
            })
        });

    let mut body = col().w_full().gap(14.0);

    // 1. Tutorial Step Card (Silver theme + 3-segment progress bar — zero gold/verdigris misuse)
    if b.tutorial_mode {
        body = body.child(tutorial_banner(s, b.tutorial_step, p));
    }

    // 2. Collapsible Rule Config Header (hidden in tutorial mode)
    if !b.tutorial_mode {
        let summary_text = format!(
            "{} · {} · {}",
            b.app_name,
            b.rule_type.label(),
            b.number_format.label()
        );
        let config_header = row()
            .key("builder-config-toggle")
            .w_full()
            .px(14.0)
            .py(12.0)
            .justify_between()
            .center_y()
            .gap(10.0)
            .press(p.surface_pressed)
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                if let Some(builder) = st.builder.as_mut() {
                    builder.config_expanded = !builder.config_expanded;
                }
            })
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .grow(1.0)
                    .shrink()
                    .child(icon(&icons::EDIT, 14.0).color(p.text_muted))
                    .child(
                        text(summary_text)
                            .font(fonts::BODY)
                            .color(p.text_primary)
                            .wrap(),
                    ),
            )
            .child(
                icon(&icons::CHEVRON_DOWN, 16.0)
                    .color(p.text_muted)
                    .rotate(if b.config_expanded { PI } else { 0.0 })
                    .rotate_motion(motion::disclose()),
            );

        let name_field = flat_text_field(
            "builder-rule-name",
            &b.rule_name,
            "Rule name (e.g. BCA QRIS Payment)",
            fonts::BODY,
            p,
            40.0,
        )
        .on_edit_opt(|st: &mut AppState| st.builder.as_mut().map(|x| &mut x.rule_name));

        let type_opts = [
            (RuleType::Expense, "rule-type-expense", "Expense".to_string()),
            (RuleType::Income, "rule-type-income", "Income".to_string()),
            (RuleType::Transfer, "rule-type-transfer", "Transfer".to_string()),
            (RuleType::Ignore, "rule-type-ignore", "Ignore".to_string()),
        ];
        let type_seg = segmented_control("rule-type", &type_opts, b.rule_type, p, |st, rt, tx| {
            tx.haptic(Haptic::Selection);
            st.builder_set_rule_type(rt);
        });

        let fmt_opts = [
            (NumberFormat::Auto, "num-fmt-auto", "Auto".to_string()),
            (
                NumberFormat::DotThousandsCommaDecimal,
                "num-fmt-dot_thousands_comma_decimal",
                "1.234,56".to_string(),
            ),
            (
                NumberFormat::CommaThousandsDotDecimal,
                "num-fmt-comma_thousands_dot_decimal",
                "1,234.56".to_string(),
            ),
        ];
        let fmt_seg = segmented_control(
            "num-fmt",
            &fmt_opts,
            b.number_format,
            p,
            |st, fmt, tx| {
                tx.haptic(Haptic::Selection);
                st.builder_set_number_format(fmt);
            },
        );

        let mut config_body = col()
            .w_full()
            .px(14.0)
            .pt(10.0)
            .pb(14.0)
            .gap(10.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
            .child(name_field)
            .child(type_seg);

        if b.rule_type != RuleType::Ignore {
            config_body = config_body
                .child(section_label("NUMBER FORMAT", p))
                .child(fmt_seg);
        }

        let config_card = col()
            .w_full()
            .child(config_header)
            .child(
                el().key("builder-config-body")
                    .w_full()
                    .animated_height_auto(b.config_expanded, motion::disclose())
                    .child(config_body),
            );

        body = body.child(flat_card(config_card, p));
    }

    // 3. Visual Token Editor Canvas — filled, stroke-free role chips + contextual inspector bar
    let visual_tokens = b.visual_spec.visual_tokens();

    // Compact contextual bar directly above the tokens when a token is selected
    let contextual_bar = if let Some(sel_idx) = b.selected_token
        && let Some(sel_tok) = visual_tokens.get(sel_idx)
    {
        let mut role_row = row().w_full().gap(5.0);
        for role in [
            TokenRole::Amount,
            TokenRole::Anchor,
            TokenRole::Currency,
            TokenRole::Ignore,
        ] {
            let active = sel_tok.role == role;
            let (bg, fg) = if active {
                match role {
                    TokenRole::Amount => (p.gold_tint, p.gold),
                    TokenRole::Anchor => (p.cta_bg, p.cta_fg),
                    TokenRole::Currency => (p.verdigris_tint, p.verdigris),
                    TokenRole::Ignore => (p.surface_3, p.text_primary),
                }
            } else {
                (p.surface_1, p.text_secondary)
            };

            let role_label = match role {
                TokenRole::Amount => "Price",
                TokenRole::Anchor => "Clue word",
                TokenRole::Currency => "Currency",
                TokenRole::Ignore => "Skip",
            };

            role_row = role_row.child(
                el().key(format!("role-set-{role:?}"))
                    .grow(1.0)
                    .h(30.0)
                    .center()
                    .radius(radii::CONTROL - 2.0)
                    .fill(bg)
                    .press(p.surface_pressed)
                    .press_scale(0.97)
                    .press_motion(motion::press(), motion::press())
                    .on_press(move |st: &mut AppState, tx: &mut Tx| {
                        tx.haptic(Haptic::Selection);
                        st.builder_set_selected_role(role);
                    })
                    .child(text(role_label).font(fonts::MICRO).color(fg)),
            );
        }

        let mut merge_row = row().w_full().gap(6.0).flex_wrap();
        if sel_idx > 0 {
            merge_row = merge_row.child(
                tonal_button("token-merge-prev", "← Join Left", p, None)
                    .h(28.0)
                    .px(10.0)
                    .on_press(|st: &mut AppState, tx: &mut Tx| {
                        tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                        st.builder_merge_selected_with_delta(-1);
                    }),
            );
        }
        if sel_idx + 1 < visual_tokens.len() {
            merge_row = merge_row.child(
                tonal_button("token-merge-next", "Join Right →", p, None)
                    .h(28.0)
                    .px(10.0)
                    .on_press(|st: &mut AppState, tx: &mut Tx| {
                        tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                        st.builder_merge_selected_with_delta(1);
                    }),
            );
        }
        merge_row = merge_row.child(
            tonal_button(
                "token-merge-range",
                if b.merge_range_start.is_some() {
                    "Tap last word…"
                } else {
                    "Join Many"
                },
                p,
                if b.merge_range_start.is_some() {
                    Some(BezelAccent::SilverBright)
                } else {
                    None
                },
            )
            .h(28.0)
            .px(10.0)
            .on_press(|st: &mut AppState| st.builder_toggle_merge_range()),
        );
        if sel_tok.is_merged {
            merge_row = merge_row.child(
                tonal_button("token-unmerge", "Split Apart", p, Some(BezelAccent::Danger))
                    .h(28.0)
                    .px(10.0)
                    .on_press(|st: &mut AppState| st.builder_unmerge_selected()),
            );
        }

        Some(
            col()
                .key("token-context-bar")
                .w_full()
                .padding(10.0)
                .gap(8.0)
                .radius(radii::INNER)
                .fill(p.surface_2)
                .border(1.0, p.border_subtle)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            text(format!("Picked “{}”", sel_tok.text))
                                .font(fonts::CAPTION)
                                .color(p.text_primary),
                        )
                        .child(
                            text("What is this?")
                                .font(fonts::MICRO)
                                .color(p.text_muted),
                        ),
                )
                .child(role_row)
                .child(merge_row),
        )
    } else {
        None
    };

    // Plain-English color legend
    let legend = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(legend_dot("Price", p.gold, p))
        .child(legend_dot("Clue word", p.text_primary, p))
        .child(legend_dot("Currency", p.verdigris, p));

    // Filled, stroke-free word chips
    let mut chip_wrap = row().w_full().gap(7.0).flex_wrap();
    for tok in &visual_tokens {
        let idx = tok.visual_index;
        let selected = b.selected_token == Some(idx);
        let merge_start = b.merge_range_start == Some(idx);
        let is_tutorial_target = b.tutorial_mode && is_tutorial_hint_token(b.tutorial_step, &tok.text, tok.role);

        let (chip_bg, chip_fg, role_caption) = match tok.role {
            TokenRole::Amount => (p.gold_tint, p.gold, Some("Price")),
            TokenRole::Anchor => (p.silver_tint, p.text_primary, Some("Clue")),
            TokenRole::Currency => (p.verdigris_tint, p.verdigris, Some("Currency")),
            TokenRole::Ignore => (Color::TRANSPARENT, p.text_muted, None),
        };

        let mut chip_inner = col()
            .center()
            .gap(1.0)
            .child(
                row()
                    .center_y()
                    .gap(4.0)
                    .child(text(tok.text.clone()).font(fonts::TOKEN_CHIP).color(chip_fg))
                    .child(if tok.is_merged {
                        icon(&icons::MERGE, 11.0).color(p.text_muted)
                    } else {
                        el()
                    }),
            );

        if let Some(cap) = role_caption {
            chip_inner = chip_inner.child(
                text(cap)
                    .font(fonts::MICRO)
                    .color(chip_fg.alpha(0.78)),
            );
        }

        let mut chip_el = el()
            .key(format!("token-chip-{idx}"))
            .px(10.0)
            .py(if role_caption.is_some() { 5.0 } else { 7.0 })
            .min_h(34.0)
            .center()
            .radius(radii::CONTROL)
            .fill(if tok.role == TokenRole::Ignore && (selected || is_tutorial_target) {
                p.surface_2
            } else {
                chip_bg
            })
            .press(p.surface_pressed)
            .press_scale(0.96)
            .press_motion(motion::press(), motion::press())
            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                st.builder_tap_token(idx);
            })
            .child(chip_inner);

        if is_tutorial_target {
            chip_el = edge_bezel(chip_el, p, BezelAccent::SilverBright, radii::CONTROL, 1.35, light_angle)
                .cycle(motion::TUTORIAL_PULSE_CYCLE);
        } else if selected || merge_start {
            let ring_accent = if merge_start {
                BezelAccent::SilverBright
            } else {
                match tok.role {
                    TokenRole::Amount => BezelAccent::Gold,
                    TokenRole::Currency => BezelAccent::Verdigris,
                    _ => BezelAccent::SilverBright,
                }
            };
            chip_el = edge_bezel(chip_el, p, ring_accent, radii::CONTROL, 1.3, light_angle);
        } else if tok.role == TokenRole::Ignore {
            // Very soft structural hint so tappable ignore chips remain discoverable without outline noise
            chip_el = chip_el.border(1.0, p.divider);
        }

        chip_wrap = chip_wrap.child(chip_el);
    }

    let mut token_card = col()
        .key("token-canvas-card")
        .w_full()
        .padding(space::CARD_PAD)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(section_label("TAP WORDS IN THIS MESSAGE", p)),
        )
        .child(legend);

    if let Some(bar) = contextual_bar {
        token_card = token_card.child(bar);
    }
    token_card = token_card.child(chip_wrap);

    // Use Hero tier only in real Builder (in Tutorial, the Step banner is the sole Hero card)
    let token_section = if b.tutorial_mode {
        flat_card(token_card, p)
    } else {
        hero_card(
            token_card,
            p,
            BezelAccent::SilverBright,
            &s.light_dir,
            &s.hero_pulse,
        )
    };
    body = body.child(token_section);

    // 4. Advanced Regex Editor (only in Regex mode) OR collapsed "Advanced" disclosure for compiled pattern
    if b.advanced_mode && !b.tutorial_mode {
        let regex_field = flat_text_field(
            "advanced-regex-input",
            &b.advanced_regex,
            "(?is)...(?P<amount>\\d+(?:[.,]\\d+)*)...",
            fonts::CODE,
            p,
            68.0,
        )
        .on_edit_opt(|st: &mut AppState| st.builder.as_mut().map(|x| &mut x.advanced_regex));

        let adv_card = col()
            .w_full()
            .padding(space::CARD_PAD)
            .gap(10.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(section_label("RUST REGEX", p))
                    .child(
                        tonal_button("apply-advanced-regex", "Test Regex", p, None)
                            .h(30.0)
                            .px(12.0)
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
        body = body.child(flat_card(adv_card, p));
    } else if !b.tutorial_mode && !b.compiled_regex.is_empty() {
        let disclosure = col()
            .w_full()
            .child(
                row()
                    .key("builder-regex-disclosure")
                    .w_full()
                    .px(14.0)
                    .py(11.0)
                    .justify_between()
                    .center_y()
                    .press(p.surface_pressed)
                    .on_press(|st: &mut AppState| {
                        if let Some(builder) = st.builder.as_mut() {
                            builder.show_compiled_regex = !builder.show_compiled_regex;
                        }
                    })
                    .child(
                        row()
                            .gap(8.0)
                            .center_y()
                            .child(icon(&icons::CODE, 14.0).color(p.text_muted))
                            .child(
                                text("Advanced · Compiled regex")
                                    .font(fonts::CAPTION)
                                    .color(p.text_secondary),
                            ),
                    )
                    .child(
                        icon(&icons::CHEVRON_DOWN, 15.0)
                            .color(p.text_muted)
                            .rotate(if b.show_compiled_regex { PI } else { 0.0 })
                            .rotate_motion(motion::disclose()),
                    ),
            )
            .child(
                el().key("builder-regex-body")
                    .w_full()
                    .animated_height_auto(b.show_compiled_regex, motion::disclose())
                    .child(
                        el().w_full()
                            .px(14.0)
                            .pt(8.0)
                            .pb(12.0)
                            .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
                            .child(
                                text(b.compiled_regex.clone())
                                    .w_full()
                                    .wrap_anywhere()
                                    .font(fonts::CODE)
                                    .color(p.text_secondary),
                            ),
                    ),
            );
        body = body.child(flat_card(disclosure, p));
    }

    if let Some(ref err) = b.compile_error
        && !(b.tutorial_mode && b.tutorial_step == TutorialStep::MarkAmount)
    {
        body = body.child(
            row()
                .w_full()
                .px(12.0)
                .py(9.0)
                .gap(8.0)
                .center_y()
                .radius(radii::CONTROL)
                .fill(p.amber_tint)
                .child(icon(&icons::ALERT, 15.0).color(p.amber))
                .child(
                    text(err.clone())
                        .grow(1.0)
                        .shrink()
                        .wrap()
                        .font(fonts::CAPTION)
                        .color(p.amber),
                ),
        );
    }

    // 5. Live Preview Section
    if b.tutorial_mode {
        body = body.child(tutorial_live_preview(s, p));
    } else {
        body = body.child(historical_live_preview(s, p));
    }

    // 6. Sticky Solid Primary CTA over smooth gradient fade (`mask_fade_y`)
    let footer_cta = if b.tutorial_mode {
        primary_cta_button(
            "tutorial-finish-cta",
            if b.tutorial_step == TutorialStep::Complete {
                "Start Using Silver →"
            } else {
                "Finish"
            },
            p,
            light_angle,
        )
        .on_press(|st: &mut AppState, tx: &mut Tx| {
            tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
            st.finish_tutorial();
        })
    } else {
        primary_cta_button(
            "builder-save-rule",
            "Save & Update Past Alerts",
            p,
            light_angle,
        )
        .on_press(|st: &mut AppState, tx: &mut Tx| {
            tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
            st.save_builder_rule();
        })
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
                .pb(20.0)
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(14.0)
                .mask_fade_y(0.0, 22.0),
        )
        .child(el().w_full().pt(4.0).child(footer_cta))
}

fn legend_dot(label: &str, col: Color, p: SilverPalette) -> El {
    row()
        .gap(5.0)
        .center_y()
        .child(el().size(6.0, 6.0).radius(radii::PILL).fill(col))
        .child(text(label).font(fonts::MICRO).color(p.text_muted))
}

fn is_tutorial_hint_token(step: TutorialStep, text: &str, role: TokenRole) -> bool {
    match step {
        TutorialStep::MarkAmount => text == "35.000" && role != TokenRole::Amount,
        TutorialStep::AddAnchors => {
            (text == "Pembayaran" || text == "berhasil") && role != TokenRole::Anchor
        }
        TutorialStep::MergeTokens => text == "Rp" || text == ".",
        TutorialStep::Complete => false,
    }
}

fn tutorial_banner(s: &AppState, step: TutorialStep, p: SilverPalette) -> El {
    // Clean 3-segment silver progress bar
    let mut progress_bar = row().w_full().gap(6.0);
    for num in 1..=3 {
        let filled = step == TutorialStep::Complete || step.number() >= num;
        progress_bar = progress_bar.child(
            el().grow(1.0)
                .h(3.5)
                .radius(2.0)
                .fill(if filled { p.text_primary } else { p.divider }),
        );
    }

    let step_badge = if step == TutorialStep::Complete {
        row()
            .gap(5.0)
            .center_y()
            .child(icon(&icons::CHECK, 14.0).color(p.verdigris))
            .child(text("READY").font(fonts::MICRO).color(p.verdigris))
    } else {
        text(format!("STEP {} OF 3", step.number()))
            .font(fonts::SECTION_LABEL)
            .color(p.text_muted)
    };

    let clean_title = step
        .title()
        .split_once(" — ")
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| step.title());

    let card = col()
        .key("tutorial-banner")
        .w_full()
        .padding(space::CARD_PAD)
        .gap(10.0)
        .child(progress_bar)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(step_badge)
                .child(icon(&icons::SPARKLES, 15.0).color(p.text_secondary)),
        )
        .child(
            text(clean_title)
                .font(fonts::CARD_TITLE)
                .color(p.text_primary),
        )
        .child(
            text(step.instruction())
                .w_full()
                .wrap()
                .font(fonts::BODY)
                .color(p.text_secondary),
        );

    hero_card(
        card,
        p,
        if step == TutorialStep::Complete {
            BezelAccent::Verdigris
        } else {
            BezelAccent::SilverBright
        },
        &s.light_dir,
        &s.hero_pulse,
    )
}

fn tutorial_live_preview(s: &AppState, p: SilverPalette) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };

    let mut group = col().w_full().py(4.0);
    for (idx, (mock, preview)) in b.tutorial_preview.iter().enumerate() {
        let false_positive = preview.matched && !mock.is_real_payment;
        let good_match = preview.matched && mock.is_real_payment;

        let (ic, status, status_col) = if good_match {
            let amt = preview
                .amount_minor
                .map(|m| format!("Caught · {}", format_amount_minor(m, "IDR")))
                .unwrap_or_else(|| "Caught".into());
            (&icons::CHECK, amt, p.verdigris)
        } else if false_positive {
            (&icons::ALERT, "Wrong catch!".into(), p.danger)
        } else if !mock.is_real_payment {
            (&icons::CHECK, "Skipped".into(), p.text_muted)
        } else {
            (&icons::INFO, "Not yet".into(), p.text_secondary)
        };

        let mut item = col()
            .key(format!("tut-mock-{}", mock.id))
            .w_full()
            .px(14.0)
            .py(12.0)
            .gap(6.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(8.0)
                    .child(text(mock.label).font(fonts::CARD_TITLE).color(p.text_primary))
                    .child(
                        row()
                            .gap(5.0)
                            .center_y()
                            .child(icon(ic, 13.0).color(status_col))
                            .child(text(status).font(fonts::MICRO).color(status_col)),
                    ),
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

        if idx > 0 {
            item = item.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
        }
        group = group.child(item);
    }

    col()
        .w_full()
        .gap(8.0)
        .child(section_label("SEE WHAT SILVER CATCHES", p))
        .child(flat_card(group, p))
}

fn historical_live_preview(s: &AppState, p: SilverPalette) -> El {
    let Some(b) = s.builder.as_ref() else {
        return el();
    };
    let matched_count = b
        .historical_preview
        .iter()
        .filter(|r| r.preview.matched)
        .count();
    let total = b.historical_preview.len();

    let mut group = col().w_full().py(4.0);
    for (idx, row_item) in b.historical_preview.iter().enumerate() {
        let hit = row_item.preview.matched;
        let (ic, badge, badge_col) = if hit {
            if b.rule_type == RuleType::Ignore {
                (&icons::CHECK, "Will skip".to_string(), p.text_secondary)
            } else if let Some(amt) = row_item.preview.amount_minor {
                let cur = row_item
                    .preview
                    .currency
                    .as_deref()
                    .unwrap_or(&s.active_currency);
                (
                    &icons::CHECK,
                    format_amount_minor(amt, cur),
                    p.verdigris,
                )
            } else {
                (&icons::ALERT, "Can't read price".to_string(), p.danger)
            }
        } else {
            (&icons::INFO, "Skipped".to_string(), p.text_muted)
        };

        let mut item = col()
            .key(format!("hist-prev-{}", row_item.notification.id))
            .w_full()
            .px(14.0)
            .py(11.0)
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(8.0)
                    .child(
                        text(row_item.notification.title.clone())
                            .font(fonts::CAPTION)
                            .color(if hit { p.text_primary } else { p.text_muted }),
                    )
                    .child(
                        row()
                            .gap(5.0)
                            .center_y()
                            .child(icon(ic, 12.0).color(badge_col))
                            .child(text(badge).font(fonts::AMOUNT_SM).color(badge_col)),
                    ),
            )
            .child(
                text(row_item.notification.body.clone())
                    .w_full()
                    .wrap()
                    .font(fonts::CODE)
                    .color(if hit { p.text_secondary } else { p.text_muted }),
            );

        if idx > 0 {
            item = item.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
        }
        group = group.child(item);
    }

    col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(section_label("PAST MESSAGES", p))
                .child(
                    text(format!("{matched_count} of {total} caught"))
                        .font(fonts::MICRO)
                        .color(if matched_count > 0 {
                            p.verdigris
                        } else {
                            p.text_muted
                        }),
                ),
        )
        .child(flat_card(group, p))
}
