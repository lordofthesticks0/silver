use rune::{col, el, icon, row, text, El, Haptic, Tx};
use silver_core::model::Direction;
use silver_core::number::format_amount_minor;

use crate::icons;
use crate::motion;
use crate::state::{AppState, SpendPeriod, Tab};
use crate::theme::{fonts, radii, space, BezelAccent, SilverPalette};
use crate::views::{
    bottom_sheet, extract_merchant_title, flat_card, flat_text_field, format_currency_parts,
    format_date_group, format_time_only, hero_card, inline_pill, primary_cta_button,
    section_label, segmented_control, tonal_button,
};

pub fn ledger_view(s: &AppState, p: SilverPalette, _light_angle: f32) -> El {
    let cur = &s.summary.currency;
    let (cur_prefix, hero_digits) = format_currency_parts(s.summary.net_personal_expense_minor, cur);

    // Period switcher (Week / Month / Year)
    let period_opts = [
        (SpendPeriod::Week, "period-week", SpendPeriod::Week.label().to_string()),
        (SpendPeriod::Month, "period-month", SpendPeriod::Month.label().to_string()),
        (SpendPeriod::Year, "period-year", SpendPeriod::Year.label().to_string()),
    ];
    let period_seg = segmented_control(
        "spend-period",
        &period_opts,
        s.spend_period,
        p,
        |st, val, tx| st.set_spend_period(val, tx),
    );

    // Delta chip comparing current period vs previous period (or concise net-of-splits pill)
    let delta_chip = if s.prev_period_net_spend_minor > 0 {
        let diff = s.summary.net_personal_expense_minor - s.prev_period_net_spend_minor;
        let pct = ((diff.abs() as f64 / s.prev_period_net_spend_minor as f64) * 100.0).round() as i64;
        let (arrow, col, bg) = if diff > 0 {
            ("▲", p.amber, p.amber_tint)
        } else {
            ("▼", p.verdigris, p.verdigris_tint)
        };
        el().px(9.0)
            .h(22.0)
            .center()
            .radius(radii::PILL)
            .fill(bg)
            .child(
                text(format!("{arrow} {pct}% vs prior {}", s.spend_period.label().to_lowercase()))
                    .font(fonts::MICRO)
                    .color(col),
            )
    } else if s.summary.friend_splits_minor > 0 {
        el().px(9.0)
            .h(22.0)
            .center()
            .radius(radii::PILL)
            .fill(p.silver_tint)
            .child(
                text("Net of friend splits")
                    .font(fonts::MICRO)
                    .color(p.text_secondary),
            )
    } else {
        el().px(9.0)
            .h(22.0)
            .center()
            .radius(radii::PILL)
            .fill(p.silver_tint)
            .child(text(cur.clone()).font(fonts::MICRO).color(p.text_secondary))
    };

    // Integrated Owes You footer row inside the Hero card
    let owed = s.summary.total_owed_to_you_minor;
    let unpaid_friends_count = s
        .friend_balances
        .iter()
        .filter(|f| f.owes_you_minor > 0)
        .count();

    let owes_footer = row()
        .key("owes-you-banner")
        .w_full()
        .pt(12.0)
        .justify_between()
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .press(p.surface_pressed)
        .on_press(|st: &mut AppState, tx: &mut Tx| st.switch_tab(Tab::Friends, tx))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    el().size(7.0, 7.0)
                        .radius(radii::PILL)
                        .fill(if owed > 0 { p.gold } else { p.text_muted }),
                )
                .child(
                    text(if unpaid_friends_count == 0 {
                        "Everyone settled up".to_string()
                    } else if unpaid_friends_count == 1 {
                        "Owed to you · 1 friend".to_string()
                    } else {
                        format!("Owed to you · {unpaid_friends_count} friends")
                    })
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
                ),
        )
        .child(
            row()
                .gap(5.0)
                .center_y()
                .child(
                    text(format_amount_minor(owed, cur))
                        .font(fonts::AMOUNT_MD)
                        .color(if owed > 0 { p.gold } else { p.text_secondary }),
                )
                .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(p.text_muted)),
        );

    // 1. Flagship Hero Card (sole Tier-1 WGSL SDF bezel on Spend)
    let mut hero_inner = col()
        .key("hero-spend-card")
        .w_full()
        .padding(space::CARD_PAD)
        .gap(14.0)
        .child(period_seg)
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(section_label(s.spend_period.hero_title(), p))
                        .child(
                            el().key("spend-explainer-toggle")
                                .label("How personal spend is calculated")
                                .size(24.0, 24.0)
                                .center()
                                .radius(radii::PILL)
                                .press(p.surface_pressed)
                                .on_press(|st: &mut AppState| {
                                    st.show_spend_explainer = !st.show_spend_explainer;
                                })
                                .child(icon(&icons::INFO, 15.0).color(if s.show_spend_explainer {
                                    p.text_primary
                                } else {
                                    p.text_muted
                                })),
                        ),
                )
                .child(
                    row()
                        .gap(6.0)
                        .items_end()
                        .child(
                            text(cur_prefix)
                                .font(fonts::HERO_CURRENCY)
                                .color(p.text_muted)
                                .pb(5.0),
                        )
                        .child(
                            text(hero_digits)
                                .key("hero-net-spend")
                                .font(fonts::HERO_AMOUNT)
                                .color(p.text_primary),
                        ),
                )
                .child(row().gap(8.0).center_y().child(delta_chip)),
        );

    // Collapsible explainer (hidden by default so hero stays clean & uncluttered)
    let explainer = el()
        .key("spend-explainer-box")
        .w_full()
        .animated_height_auto(s.show_spend_explainer, motion::UI)
        .child(
            el().w_full()
                .px(12.0)
                .py(9.0)
                .radius(radii::CONTROL)
                .fill(p.surface_2)
                .child(
                    text("Only your share counts toward personal spend. Friend splits sit cleanly in Friends and never inflate your expenses or income.")
                        .w_full()
                        .wrap()
                        .font(fonts::CAPTION)
                        .color(p.text_secondary),
                ),
        );
    hero_inner = hero_inner.child(explainer);

    // 3 compact metric tiles (Paid / Splits / Income)
    hero_inner = hero_inner
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(metric_tile(
                    "Paid",
                    format_amount_minor(s.summary.gross_expense_minor, cur),
                    p.text_secondary,
                    p.text_primary,
                    p,
                ))
                .child(metric_tile(
                    "Splits",
                    format_amount_minor(s.summary.friend_splits_minor, cur),
                    p.gold,
                    p.gold,
                    p,
                ))
                .child(metric_tile(
                    "Income",
                    format_amount_minor(s.summary.true_personal_income_minor, cur),
                    p.verdigris,
                    p.verdigris,
                    p,
                )),
        )
        .child(owes_footer);

    let hero = hero_card(
        hero_inner,
        p,
        BezelAccent::SilverBright,
        &s.light_dir,
        &s.hero_pulse,
    )
    .transition(motion::card_enter());

    let mut content = col().w_full().gap(space::SECTION_GAP).child(hero);

    // 2. Category Breakdown (flat elevated card: stacked horizontal bar + full-width rows)
    if !s.summary.by_category.is_empty() {
        let top_cats: Vec<_> = s.summary.by_category.iter().take(5).collect();
        let total_cat: i64 = top_cats
            .iter()
            .map(|c| c.net_amount_minor)
            .sum::<i64>()
            .max(1);
        let max_cat = top_cats
            .iter()
            .map(|c| c.net_amount_minor)
            .max()
            .unwrap_or(1)
            .max(1);

        // Stacked single horizontal proportion bar using neutral silver tones
        let mut stacked_bar = row().key("cat-stacked-bar").w_full().h(6.0).gap(2.5);
        for (i, cat) in top_cats.iter().enumerate() {
            let share = (cat.net_amount_minor as f32 / total_cat as f32).clamp(0.04, 1.0);
            let tone = p.cat_tones[i % p.cat_tones.len()];
            stacked_bar = stacked_bar.child(
                el().key(format!("cat-seg-{}", cat.category_name))
                    .grow(share)
                    .h(6.0)
                    .radius(3.0)
                    .fill(tone)
                    .motion(motion::UI),
            );
        }

        let mut cat_col = col()
            .w_full()
            .padding(space::CARD_PAD)
            .gap(12.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(section_label("BY CATEGORY", p))
                    .child(text("Your share").font(fonts::MICRO).color(p.text_muted)),
            )
            .child(stacked_bar);

        for (i, cat) in top_cats.iter().enumerate() {
            let ratio = (cat.net_amount_minor as f32 / max_cat as f32).clamp(0.04, 1.0);
            let remainder = (1.0 - ratio).max(0.001);
            let tone = p.cat_tones[i % p.cat_tones.len()];
            let cat_icon = icons::icon_for_category(&cat.category_name);

            // Full-width responsive track (fixes old hardcoded 220*ratio bug!)
            let track = row()
                .w_full()
                .h(3.0)
                .radius(2.0)
                .fill(p.divider)
                .child(
                    el().key(format!("cat-bar-{}", cat.category_name))
                        .grow(ratio)
                        .h(3.0)
                        .radius(2.0)
                        .fill(tone)
                        .motion(motion::UI),
                )
                .child(el().grow(remainder).h(3.0));

            cat_col = cat_col.child(
                col()
                    .w_full()
                    .gap(6.0)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(10.0)
                            .child(
                                row()
                                    .gap(8.0)
                                    .center_y()
                                    .grow(1.0)
                                    .shrink()
                                    .child(icon(cat_icon, 15.0).color(tone))
                                    .child(
                                        text(cat.category_name.clone())
                                            .font(fonts::BODY)
                                            .color(p.text_primary),
                                    )
                                    .child(
                                        text(format!("{}", cat.transaction_count))
                                            .font(fonts::MICRO)
                                            .color(p.text_muted),
                                    ),
                            )
                            .child(
                                text(format_amount_minor(cat.net_amount_minor, cur))
                                    .font(fonts::AMOUNT_SM)
                                    .color(p.text_primary),
                            ),
                    )
                    .child(track),
            );
        }

        content = content.child(
            flat_card(cat_col, p)
                .key("category-card")
                .transition(motion::card_enter())
                .enter_delay(motion::card_stagger_delay(1)),
        );
    }

    // 3. Flat Grouped Activity List with Sticky Date Headers
    let mut activity = col().w_full().gap(10.0).child(
        row()
            .w_full()
            .justify_between()
            .center_y()
            .child(section_label(
                &format!("ACTIVITY · {}", s.transactions.len()),
                p,
            )),
    );

    if s.transactions.is_empty() {
        let empty = col()
            .w_full()
            .padding(20.0)
            .gap(12.0)
            .child(
                text("No transactions yet")
                    .font(fonts::CARD_TITLE)
                    .color(p.text_primary),
            )
            .child(
                text("Captured banking alerts land in Inbox, or load realistic sample data to explore splits and rules.")
                    .w_full()
                    .wrap()
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(
                        tonal_button("empty-load-demo", "Load Sample Data", p, None)
                            .on_press(|st: &mut AppState| st.load_demo_dataset()),
                    )
                    .child(
                        tonal_button("empty-open-tutorial", "20s Tutorial", p, None)
                            .on_press(|st: &mut AppState| st.open_tutorial()),
                    ),
            );
        activity = activity.child(flat_card(empty, p));
    } else {
        // Group consecutive transactions by formatted date label
        let mut groups: Vec<(String, Vec<&silver_core::model::TransactionView>)> = Vec::new();
        for tv in &s.transactions {
            let day = format_date_group(tv.transaction.occurred_at);
            if let Some(last) = groups.last_mut()
                && last.0 == day
            {
                last.1.push(tv);
            } else {
                groups.push((day, vec![tv]));
            }
        }

        for (g_idx, (day_label, rows)) in groups.into_iter().enumerate() {
            let sticky_day = row()
                .key(format!("date-hdr-{g_idx}-{day_label}"))
                .w_full()
                .py(5.0)
                .fill(p.canvas)
                .sticky_top(0.0)
                .child(text(day_label).font(fonts::CAPTION).color(p.text_muted));

            let mut group_box = col().w_full().py(4.0);
            for (r_idx, tv) in rows.iter().enumerate() {
                let is_first = r_idx == 0;
                group_box = group_box.child(transaction_row(tv, p, is_first));
            }

            activity = activity.child(
                col()
                    .w_full()
                    .gap(6.0)
                    .transition(motion::card_enter())
                    .enter_delay(motion::card_stagger_delay(2 + g_idx))
                    .child(sticky_day)
                    .child(flat_card(group_box, p)),
            );
        }
    }

    content = content.child(activity);
    content
}

fn metric_tile(
    label: &str,
    value: String,
    dot_color: rune::Color,
    value_color: rune::Color,
    p: SilverPalette,
) -> El {
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .px(9.0)
        .py(9.0)
        .gap(4.0)
        .radius(radii::CONTROL + 2.0)
        .fill(p.surface_2)
        .child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(5.5, 5.5).radius(radii::PILL).fill(dot_color))
                .child(text(label).font(fonts::MICRO).color(p.text_muted)),
        )
        .child(
            text(value)
                .font(rune::TextStyle::new(12.0, 600.0).features("'tnum' 1"))
                .color(value_color),
        )
}

fn transaction_row(
    tv: &silver_core::model::TransactionView,
    p: SilverPalette,
    is_first: bool,
) -> El {
    let tx = &tv.transaction;
    let cur = &tx.currency;
    let tx_id = tx.id;
    let has_splits = tv.friend_splits_total_minor > 0;
    let is_repayment_income =
        tx.direction == Direction::Income && tv.linked_repayment_minor > 0;

    let amount_str = match tx.direction {
        Direction::Expense => format_amount_minor(tv.net_amount_minor, cur),
        Direction::Income => format!("+{}", format_amount_minor(tx.total_amount_minor, cur)),
        Direction::Transfer => format_amount_minor(tx.total_amount_minor, cur),
    };

    let amount_color = match tx.direction {
        Direction::Expense => p.text_primary,
        Direction::Income => p.verdigris,
        Direction::Transfer => p.text_secondary,
    };

    let title = extract_merchant_title(&tx.notes);
    let time_str = format_time_only(tx.occurred_at);

    // Clean subtitle: skip redundant "Uncategorized ·" noise
    let mut sub_parts: Vec<&str> = Vec::new();
    if let Some(ref c) = tv.category_name
        && !c.eq_ignore_ascii_case("uncategorized")
    {
        sub_parts.push(c.as_str());
    }
    if let Some(ref app) = tv.app_name {
        sub_parts.push(app.as_str());
    } else if sub_parts.is_empty() {
        sub_parts.push("Manual");
    }
    let subtitle = if time_str.is_empty() {
        sub_parts.join(" · ")
    } else {
        format!("{} · {time_str}", sub_parts.join(" · "))
    };

    // Leading 36px category/direction glyph badge
    let (glyph_icon, glyph_bg, glyph_fg) = match tx.direction {
        Direction::Income => (&icons::CAT_INCOME, p.verdigris_tint, p.verdigris),
        _ => {
            let cat_name = tv.category_name.as_deref().unwrap_or("");
            let bg = if has_splits { p.gold_tint } else { p.surface_3 };
            let fg = if has_splits { p.gold } else { p.text_secondary };
            (icons::icon_for_category(cat_name), bg, fg)
        }
    };

    let leading = el()
        .size(36.0, 36.0)
        .center()
        .radius(radii::PILL)
        .fill(glyph_bg)
        .child(icon(glyph_icon, 16.0).color(glyph_fg));

    let mut text_col = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(
            text(title)
                .font(fonts::CARD_TITLE)
                .color(p.text_primary)
                .wrap(),
        )
        .child(text(subtitle).font(fonts::CAPTION).color(p.text_muted));

    if has_splits {
        let names = tv
            .splits
            .iter()
            .map(|s| s.friend_name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        text_col = text_col.child(
            text(format!(
                "Split with {names} · Paid {}",
                format_amount_minor(tx.total_amount_minor, cur)
            ))
            .font(fonts::MICRO)
            .color(p.gold)
            .wrap(),
        );
    } else if is_repayment_income {
        text_col = text_col.child(
            text("Linked repayment · Excluded from income")
                .font(fonts::MICRO)
                .color(p.verdigris),
        );
    }

    let mut right_col = col().items_end().gap(5.0).child(
        text(amount_str)
            .font(fonts::AMOUNT_MD)
            .color(amount_color),
    );

    // Inline Split pill on expense rows (kept per user preference #2!)
    if tx.direction == Direction::Expense {
        let split_label = if has_splits {
            format!("Split · {}", tv.splits.len())
        } else {
            "Split".to_string()
        };
        let split_pill = inline_pill(
            format!("split-tx-{tx_id}"),
            split_label,
            p,
            if has_splits {
                Some(BezelAccent::Gold)
            } else {
                None
            },
        )
        .on_press(move |st: &mut AppState, tx: &mut Tx| {
            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
            st.open_split_modal(tx_id);
        });
        right_col = right_col.child(split_pill);
    }

    let mut row_el = row()
        .key(format!("tx-row-{tx_id}"))
        .w_full()
        .px(14.0)
        .py(12.0)
        .gap(12.0)
        .center_y()
        .child(leading)
        .child(text_col)
        .child(right_col);

    if !is_first {
        row_el = row_el.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
    }

    row_el
}

pub fn manual_tx_overlay(
    s: &AppState,
    p: SilverPalette,
    light_angle: f32,
    bottom_inset: f32,
) -> El {
    let Some(modal) = s.manual_tx_modal.as_ref() else {
        return el();
    };

    let dir_opts = [
        (Direction::Expense, "manual-dir-expense", "Expense".to_string()),
        (Direction::Income, "manual-dir-income", "Income".to_string()),
        (Direction::Transfer, "manual-dir-transfer", "Transfer".to_string()),
    ];
    let dir_seg = segmented_control(
        "manual-dir",
        &dir_opts,
        modal.direction,
        p,
        |st, dir, tx| {
            tx.haptic(Haptic::Selection);
            if let Some(m) = st.manual_tx_modal.as_mut() {
                m.direction = dir;
            }
        },
    );

    let mut cur_row = row().w_full().gap(6.0);
    for cur in ["IDR", "USD", "SGD", "EUR", "MYR"] {
        let active = modal.currency == cur;
        cur_row = cur_row.child(
            el().key(format!("manual-cur-{cur}"))
                .grow(1.0)
                .h(32.0)
                .center()
                .radius(radii::CONTROL)
                .fill(if active { p.cta_bg } else { p.surface_3 })
                .press(p.surface_pressed)
                .press_scale(0.96)
                .press_motion(motion::SNAP, motion::SNAP)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    if let Some(m) = st.manual_tx_modal.as_mut() {
                        m.currency = cur.to_string();
                    }
                })
                .child(
                    text(cur)
                        .font(fonts::BUTTON)
                        .color(if active { p.cta_fg } else { p.text_secondary }),
                ),
        );
    }

    let mut cat_row = row().w_full().gap(6.0).flex_wrap();
    for cat in s.categories.iter().take(6) {
        let cid = cat.id;
        let active = modal.category_id == Some(cid);
        cat_row = cat_row.child(
            el().key(format!("manual-cat-{cid}"))
                .px(12.0)
                .h(32.0)
                .center()
                .radius(radii::CONTROL)
                .fill(if active { p.cta_bg } else { p.surface_3 })
                .press(p.surface_pressed)
                .press_scale(0.96)
                .press_motion(motion::SNAP, motion::SNAP)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    if let Some(m) = st.manual_tx_modal.as_mut() {
                        m.category_id = Some(cid);
                    }
                })
                .child(
                    text(cat.name.clone())
                        .font(fonts::CAPTION)
                        .color(if active { p.cta_fg } else { p.text_secondary }),
                ),
        );
    }

    let amount_field = flat_text_field(
        "manual-amount-input",
        &modal.amount_input,
        "Amount (e.g. 45.000)",
        fonts::AMOUNT_MD,
        p,
        44.0,
    )
    .on_edit_opt(|st: &mut AppState| st.manual_tx_modal.as_mut().map(|m| &mut m.amount_input));

    let notes_field = flat_text_field(
        "manual-notes-input",
        &modal.notes_input,
        "Merchant or note (e.g. Coffee with Budi)",
        fonts::BODY,
        p,
        44.0,
    )
    .on_edit_opt(|st: &mut AppState| st.manual_tx_modal.as_mut().map(|m| &mut m.notes_input));

    let mut body = col()
        .w_full()
        .gap(12.0)
        .child(dir_seg)
        .child(amount_field)
        .child(cur_row)
        .child(section_label("CATEGORY", p))
        .child(cat_row)
        .child(notes_field);

    if let Some(ref err) = modal.error {
        body = body.child(text(err.clone()).font(fonts::CAPTION).color(p.danger));
    }

    body = body.child(
        primary_cta_button("manual-save-btn", "Save Entry", p, light_angle)
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Medium));
                st.save_manual_tx();
            }),
    );

    bottom_sheet(
        "manual-tx-modal",
        "Log Transaction",
        None,
        "manual-close",
        p,
        bottom_inset,
        s.sheet_drag_y,
        |st| st.manual_tx_modal = None,
        body,
    )
}
