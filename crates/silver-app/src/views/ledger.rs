use rune::{col, el, row, text, El, Spring};
use silver_core::model::Direction;
use silver_core::number::format_amount_minor;

use crate::shader::etched_chip;
use crate::state::{AppState, Tab};
use crate::theme::{fonts, BezelAccent, SilverPalette};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field,
    format_timestamp_short, modal_backdrop, section_label,
};

pub fn ledger_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let cur = &s.summary.currency;

    // 1. Flagship Hero Card: Honest Personal Net Spend (never skewed by group bills!)
    let hero_inner = col()
        .key("hero-spend-card")
        .w_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(section_label("YOUR SPEND", p))
                .child(
                    text(cur.clone())
                        .font(fonts::AMOUNT_SM)
                        .color(p.text_muted),
                ),
        )
        .child(
            text(format_amount_minor(s.summary.net_personal_expense_minor, cur))
                .key("hero-net-spend")
                .font(fonts::HERO_AMOUNT)
                .color(p.text_primary),
        )
        .child(
            text("Only your share counts. Friend splits sit cleanly on their Owes you tab.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        )
        .child(
            row()
                .w_full()
                .pt(8.0)
                .gap(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.subtle_rim)
                .child(metric_stat(
                    "GROSS PAID",
                    format_amount_minor(s.summary.gross_expense_minor, cur),
                    p.text_secondary,
                    p,
                ))
                .child(metric_stat(
                    "EXCLUDED SPLITS",
                    format_amount_minor(s.summary.friend_splits_minor, cur),
                    p.gold,
                    p,
                ))
                .child(metric_stat(
                    "TRUE INCOME",
                    format_amount_minor(s.summary.true_personal_income_minor, cur),
                    p.verdigris,
                    p,
                )),
        );

    let hero_card = etched_card(hero_inner, p, BezelAccent::SilverBright, &s.light_dir, 0.0);

    // 2. Champagne Gold "Owes You" Summary Card (jumps straight to Friends tab)
    let owed = s.summary.total_owed_to_you_minor;
    let unpaid_friends_count = s
        .friend_balances
        .iter()
        .filter(|f| f.owes_you_minor > 0)
        .count();

    let owes_inner = row()
        .key("owes-you-banner")
        .w_full()
        .padding(14.0)
        .justify_between()
        .center_y()
        .press(p.surface_pressed)
        .on_press(|st: &mut AppState| st.tab = Tab::Friends)
        .child(
            col()
                .gap(3.0)
                .child(section_label("OWES YOU", p))
                .child(
                    text(if unpaid_friends_count == 0 {
                        "Everyone is settled up".to_string()
                    } else if unpaid_friends_count == 1 {
                        "1 friend has unpaid splits".to_string()
                    } else {
                        format!("{unpaid_friends_count} friends have unpaid splits")
                    })
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    text(format_amount_minor(owed, cur))
                        .font(fonts::AMOUNT_LG)
                        .color(if owed > 0 { p.gold } else { p.text_secondary }),
                )
                .child(text("›").font(fonts::AMOUNT_LG).color(p.text_muted)),
        );
    let owes_card = etched_card(
        owes_inner,
        p,
        if owed > 0 {
            BezelAccent::Gold
        } else {
            BezelAccent::Subtle
        },
        &s.light_dir,
        0.0,
    );

    let mut content = col().w_full().gap(14.0).child(hero_card).child(owes_card);

    // 3. Category Breakdown (Net personal spend per category)
    if !s.summary.by_category.is_empty() {
        let max_cat = s
            .summary
            .by_category
            .iter()
            .map(|c| c.net_amount_minor)
            .max()
            .unwrap_or(1)
            .max(1);
        let mut cat_col = col().w_full().padding(14.0).gap(10.0).child(section_label(
            "BY CATEGORY (YOUR SHARE)",
            p,
        ));
        for cat in s.summary.by_category.iter().take(5) {
            let ratio = (cat.net_amount_minor as f32 / max_cat as f32).clamp(0.06, 1.0);
            let bar_fill = el()
                .key(format!("cat-bar-{}", cat.category_name))
                .w(220.0 * ratio)
                .h(3.0)
                .radius(2.0)
                .fill(p.text_primary)
                .motion(Spring::new(0.32, 0.85));
            let track = el()
                .w_full()
                .h(3.0)
                .radius(2.0)
                .fill(p.subtle_rim)
                .child(bar_fill);

            cat_col = cat_col.child(
                col()
                    .w_full()
                    .gap(5.0)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .child(
                                text(format!(
                                    "{} ({})",
                                    cat.category_name, cat.transaction_count
                                ))
                                .font(fonts::BODY)
                                .color(p.text_primary),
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
        content = content.child(etched_card(
            cat_col,
            p,
            BezelAccent::Silver,
            &s.light_dir,
            0.0,
        ));
    }

    // 4. Ledger Activity Rows
    content = content.child(
        row()
            .w_full()
            .justify_between()
            .center_y()
            .child(section_label(
                &format!("TRANSACTIONS ({})", s.transactions.len()),
                p,
            ))
            .child(
                text("Tap Split on any expense")
                    .font(fonts::CAPTION)
                    .color(p.text_muted),
            ),
    );

    if s.transactions.is_empty() {
        let empty_card = col()
            .w_full()
            .padding(18.0)
            .gap(10.0)
            .child(
                text("No transactions logged yet")
                    .font(fonts::CARD_TITLE)
                    .color(p.text_primary),
            )
            .child(
                text("Captured notifications appear in your Inbox, or load sample data to explore splits and rules right away.")
                    .w_full()
                    .wrap()
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(
                        etched_pill_button(
                            "empty-load-demo",
                            "Load Sample Data",
                            p,
                            BezelAccent::SilverBright,
                            p.text_primary,
                            light_angle,
                        )
                        .on_press(|st: &mut AppState| st.load_demo_dataset()),
                    )
                    .child(
                        etched_pill_button(
                            "empty-open-tutorial",
                            "20s Tutorial",
                            p,
                            BezelAccent::Gold,
                            p.gold,
                            light_angle,
                        )
                        .on_press(|st: &mut AppState| st.open_tutorial()),
                    ),
            );
        content = content.child(etched_card(
            empty_card,
            p,
            BezelAccent::Silver,
            &s.light_dir,
            0.0,
        ));
    } else {
        for tx_view in &s.transactions {
            content = content.child(transaction_row(tx_view, p, light_angle, &s.light_dir));
        }
    }

    content
}

fn metric_stat(label: &str, value: String, value_color: rune::Color, p: SilverPalette) -> El {
    col()
        .grow(1.0)
        .gap(3.0)
        .child(text(label).font(fonts::SECTION_LABEL).color(p.text_muted))
        .child(text(value).font(fonts::AMOUNT_SM).color(value_color))
}

fn transaction_row(
    tv: &silver_core::model::TransactionView,
    p: SilverPalette,
    light_angle: f32,
    light_dir: &rune::Live<[f32; 2]>,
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

    let cat_label = tv.category_name.as_deref().unwrap_or("Uncategorized");
    let app_label = tv.app_name.as_deref().unwrap_or("Manual");
    let when = format_timestamp_short(tx.occurred_at);

    let mut meta_row = row()
        .w_full()
        .justify_between()
        .center_y()
        .gap(8.0)
        .child(
            text(format!("{cat_label} · {app_label} · {when}"))
                .font(fonts::CAPTION)
                .color(p.text_muted)
                .shrink(),
        );

    if tx.direction == Direction::Expense {
        let split_label = if has_splits {
            format!("Split ({})", tv.splits.len())
        } else {
            "Split".to_string()
        };
        let split_btn = etched_chip(
            el()
                .key(format!("split-tx-{tx_id}"))
                .px(10.0)
                .h(26.0)
                .center()
                .fill(p.surface)
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState| st.open_split_modal(tx_id))
                .child(
                    text(split_label)
                        .font(fonts::CAPTION)
                        .color(if has_splits { p.gold } else { p.text_secondary }),
                ),
            p,
            if has_splits {
                BezelAccent::Gold
            } else {
                BezelAccent::Subtle
            },
            999.0,
            1.1,
            light_angle,
        );
        meta_row = meta_row.child(split_btn);
    }

    let mut card = col()
        .key(format!("tx-row-{tx_id}"))
        .w_full()
        .padding(14.0)
        .gap(6.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    text(tx.notes.clone())
                        .font(fonts::CARD_TITLE)
                        .color(p.text_primary)
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                )
                .child(text(amount_str).font(fonts::AMOUNT_MD).color(amount_color)),
        );

    if has_splits {
        let split_names = tv
            .splits
            .iter()
            .map(|s| format!("{} {}", s.friend_name, format_amount_minor(s.split.amount_minor, cur)))
            .collect::<Vec<_>>()
            .join(" · ");
        card = card.child(
            text(format!(
                "Paid {} total · Friends: {split_names}",
                format_amount_minor(tx.total_amount_minor, cur)
            ))
            .w_full()
            .wrap()
            .font(fonts::CAPTION)
            .color(p.gold),
        );
    } else if is_repayment_income {
        card = card.child(
            text(format!(
                "Linked repayment ({}) · Excluded from personal income",
                format_amount_minor(tv.linked_repayment_minor, cur)
            ))
            .w_full()
            .wrap()
            .font(fonts::CAPTION)
            .color(p.verdigris),
        );
    }

    card = card.child(meta_row);

    let bezel = if has_splits {
        BezelAccent::Gold
    } else if is_repayment_income {
        BezelAccent::Verdigris
    } else {
        BezelAccent::Subtle
    };

    etched_card(card, p, bezel, light_dir, 0.0)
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

    let mut dir_row = row().w_full().gap(8.0);
    for dir in [Direction::Expense, Direction::Income, Direction::Transfer] {
        let active = modal.direction == dir;
        let accent = if active {
            match dir {
                Direction::Income => BezelAccent::Verdigris,
                _ => BezelAccent::SilverBright,
            }
        } else {
            BezelAccent::Subtle
        };
        dir_row = dir_row.child(
            etched_pill_button(
                format!("manual-dir-{}", dir.as_str()),
                dir.label(),
                p,
                accent,
                if active { p.text_primary } else { p.text_secondary },
                light_angle,
            )
            .grow(1.0)
            .on_press(move |st: &mut AppState| {
                if let Some(m) = st.manual_tx_modal.as_mut() {
                    m.direction = dir;
                }
            }),
        );
    }

    let mut cur_row = row().w_full().gap(6.0);
    for cur in ["IDR", "USD", "SGD", "EUR", "MYR"] {
        let active = modal.currency == cur;
        cur_row = cur_row.child(
            etched_pill_button(
                format!("manual-cur-{cur}"),
                cur,
                p,
                if active {
                    BezelAccent::SilverBright
                } else {
                    BezelAccent::Subtle
                },
                if active { p.text_primary } else { p.text_secondary },
                light_angle,
            )
            .on_press(move |st: &mut AppState| {
                if let Some(m) = st.manual_tx_modal.as_mut() {
                    m.currency = cur.to_string();
                }
            }),
        );
    }

    let mut cat_row = row().w_full().gap(6.0).flex_wrap();
    for cat in s.categories.iter().take(6) {
        let cid = cat.id;
        let active = modal.category_id == Some(cid);
        cat_row = cat_row.child(
            etched_pill_button(
                format!("manual-cat-{cid}"),
                cat.name.clone(),
                p,
                if active {
                    BezelAccent::SilverBright
                } else {
                    BezelAccent::Subtle
                },
                if active { p.text_primary } else { p.text_secondary },
                light_angle,
            )
            .on_press(move |st: &mut AppState| {
                if let Some(m) = st.manual_tx_modal.as_mut() {
                    m.category_id = Some(cid);
                }
            }),
        );
    }

    let amount_field = etched_text_field(
        "manual-amount-input",
        &modal.amount_input,
        "Amount (e.g. 45.000)",
        fonts::AMOUNT_MD,
        p,
        light_angle,
        42.0,
    )
    .on_edit_opt(|st: &mut AppState| st.manual_tx_modal.as_mut().map(|m| &mut m.amount_input));

    let notes_field = etched_text_field(
        "manual-notes-input",
        &modal.notes_input,
        "Notes (e.g. Coffee with Budi)",
        fonts::BODY,
        p,
        light_angle,
        42.0,
    )
    .on_edit_opt(|st: &mut AppState| st.manual_tx_modal.as_mut().map(|m| &mut m.notes_input));

    let mut sheet = col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(text("Log Transaction").font(fonts::SCREEN_TITLE).color(p.text_primary))
                .child(
                    text("Close")
                        .key("manual-close")
                        .font(fonts::BUTTON)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.manual_tx_modal = None),
                ),
        )
        .child(dir_row)
        .child(amount_field)
        .child(cur_row)
        .child(section_label("CATEGORY", p))
        .child(cat_row)
        .child(notes_field);

    if let Some(ref err) = modal.error {
        sheet = sheet.child(text(err.clone()).font(fonts::CAPTION).color(p.danger));
    }

    sheet = sheet.child(
        etched_action_button(
            "manual-save-btn",
            "Save Entry",
            p,
            BezelAccent::SilverBright,
            p.text_primary,
            light_angle,
        )
        .on_press(|st: &mut AppState| st.save_manual_tx()),
    );

    let card = etched_card(sheet, p, BezelAccent::SilverBright, &s.light_dir, 0.0);
    modal_backdrop(
        "manual-tx-modal",
        p,
        bottom_inset,
        |st| st.manual_tx_modal = None,
        card,
    )
}
