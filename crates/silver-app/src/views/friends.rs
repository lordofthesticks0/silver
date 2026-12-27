use rune::{col, el, row, text, El};
use silver_core::model::SplitStatus;
use silver_core::number::format_amount_minor;

use crate::shader::etched_chip;
use crate::state::{AppState, FriendsSegment};
use crate::theme::{fonts, BezelAccent, SilverPalette};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field,
    format_timestamp_short, modal_backdrop, section_label,
};

pub fn friends_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let cur = &s.summary.currency;
    let total_owed = s.summary.total_owed_to_you_minor;

    // Total Owes You hero card in warm champagne brass / gold
    let hero = col()
        .key("friends-hero")
        .w_full()
        .padding(18.0)
        .gap(8.0)
        .child(section_label("TOTAL OWED TO YOU", p))
        .child(
            text(format_amount_minor(total_owed, cur))
                .font(fonts::HERO_AMOUNT)
                .color(if total_owed > 0 { p.gold } else { p.text_primary }),
        )
        .child(
            text("Link an incoming transfer or tap Mark paid when someone pays you back. Repayments never inflate your personal income.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );

    let hero_card = etched_card(
        hero,
        p,
        if total_owed > 0 {
            BezelAccent::Gold
        } else {
            BezelAccent::Silver
        },
        &s.light_dir,
        0.0,
    );

    // Segment switcher: Owes you / Settled
    let owes_count = s
        .friend_balances
        .iter()
        .filter(|f| f.owes_you_minor > 0)
        .count();
    let settled_count = s
        .friend_balances
        .iter()
        .filter(|f| f.owes_you_minor == 0)
        .count();

    let seg_row = row()
        .w_full()
        .gap(8.0)
        .child(
            etched_pill_button(
                "seg-owes-you",
                format!("Owes you ({owes_count})"),
                p,
                if s.friends_segment == FriendsSegment::OwesYou {
                    BezelAccent::Gold
                } else {
                    BezelAccent::Subtle
                },
                if s.friends_segment == FriendsSegment::OwesYou {
                    p.gold
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .grow(1.0)
            .on_press(|st: &mut AppState| st.friends_segment = FriendsSegment::OwesYou),
        )
        .child(
            etched_pill_button(
                "seg-settled",
                format!("Settled ({settled_count})"),
                p,
                if s.friends_segment == FriendsSegment::Settled {
                    BezelAccent::Verdigris
                } else {
                    BezelAccent::Subtle
                },
                if s.friends_segment == FriendsSegment::Settled {
                    p.verdigris
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .grow(1.0)
            .on_press(|st: &mut AppState| st.friends_segment = FriendsSegment::Settled),
        );

    let mut content = col()
        .w_full()
        .gap(12.0)
        .child(hero_card)
        .child(seg_row);

    // Inline Add Friend form
    if s.show_add_friend {
        let name_field = etched_text_field(
            "new-friend-name",
            &s.new_friend_name,
            "Friend's name (e.g. Budi)",
            fonts::BODY,
            p,
            light_angle,
            40.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_friend_name);

        let notes_field = etched_text_field(
            "new-friend-notes",
            &s.new_friend_notes,
            "Optional note (e.g. BCA / GoPay)",
            fonts::CAPTION,
            p,
            light_angle,
            38.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_friend_notes);

        let add_card = col()
            .key("add-friend-card")
            .w_full()
            .padding(14.0)
            .gap(8.0)
            .child(section_label("ADD FRIEND", p))
            .child(name_field)
            .child(notes_field)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        etched_action_button(
                            "add-friend-save",
                            "Save Friend",
                            p,
                            BezelAccent::Gold,
                            p.gold,
                            light_angle,
                        )
                        .grow(1.0)
                        .on_press(|st: &mut AppState| st.add_friend_from_form()),
                    )
                    .child(
                        etched_pill_button(
                            "add-friend-cancel",
                            "Cancel",
                            p,
                            BezelAccent::Subtle,
                            p.text_secondary,
                            light_angle,
                        )
                        .h(42.0)
                        .on_press(|st: &mut AppState| st.show_add_friend = false),
                    ),
            );
        content = content.child(etched_card(
            add_card,
            p,
            BezelAccent::Gold,
            &s.light_dir,
            0.0,
        ));
    }

    // Filtered Friend Cards
    let visible: Vec<_> = s
        .friend_balances
        .iter()
        .filter(|fb| match s.friends_segment {
            FriendsSegment::OwesYou => fb.owes_you_minor > 0,
            FriendsSegment::Settled => fb.owes_you_minor == 0,
        })
        .collect();

    if visible.is_empty() {
        let msg = match s.friends_segment {
            FriendsSegment::OwesYou => {
                "Nobody owes you right now. Tap Split on any expense in Spend to track shared bills."
            }
            FriendsSegment::Settled => "No settled friends yet.",
        };
        let empty = col()
            .w_full()
            .padding(16.0)
            .child(text(msg).w_full().wrap().font(fonts::BODY).color(p.text_secondary));
        content = content.child(etched_card(empty, p, BezelAccent::Subtle, &s.light_dir, 0.0));
    } else {
        for fb in visible {
            let fid = fb.friend.id;
            let fname = fb.friend.name.clone();
            let expanded = s.expanded_friend_id == Some(fid);
            let owes = fb.owes_you_minor > 0;
            let pulsed = s.verdigris_pulse_active && s.verdigris_pulse_friend_id == Some(fid);

            let (accent, amount_text, amount_color, sub_label) = if pulsed {
                (
                    BezelAccent::Verdigris,
                    if owes {
                        format_amount_minor(fb.owes_you_minor, &fb.currency)
                    } else {
                        "Settled".to_string()
                    },
                    p.verdigris,
                    "Just settled".to_string(),
                )
            } else if owes {
                (
                    BezelAccent::Gold,
                    format_amount_minor(fb.owes_you_minor, &fb.currency),
                    p.gold,
                    format!(
                        "{} unpaid {} · {}",
                        fb.unpaid_count,
                        if fb.unpaid_count == 1 { "item" } else { "items" },
                        if fb.friend.notes.is_empty() {
                            "Owes you"
                        } else {
                            &fb.friend.notes
                        }
                    ),
                )
            } else {
                (
                    BezelAccent::Subtle,
                    "Settled".to_string(),
                    p.verdigris,
                    if fb.settled_count > 0 {
                        format!(
                            "{} settled · {} lifetime",
                            fb.settled_count,
                            format_amount_minor(fb.settled_total_minor, &fb.currency)
                        )
                    } else {
                        fb.friend.notes.clone()
                    },
                )
            };

            let mut card = col()
                .key(format!("friend-card-{fid}"))
                .w_full()
                .padding(14.0)
                .gap(10.0)
                .child(
                    row()
                        .key(format!("friend-header-{fid}"))
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(10.0)
                        .press(p.surface_pressed)
                        .on_press(move |st: &mut AppState| {
                            if st.expanded_friend_id == Some(fid) {
                                st.expanded_friend_id = None;
                            } else {
                                st.expanded_friend_id = Some(fid);
                            }
                            st.refresh_all();
                        })
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(
                                    text(fb.friend.name.clone())
                                        .font(fonts::CARD_TITLE)
                                        .color(p.text_primary),
                                )
                                .child(
                                    text(sub_label)
                                        .w_full()
                                        .wrap()
                                        .font(fonts::CAPTION)
                                        .color(p.text_secondary),
                                ),
                        )
                        .child(
                            col()
                                .gap(2.0)
                                .child(
                                    text(amount_text)
                                        .font(fonts::AMOUNT_MD)
                                        .color(amount_color),
                                )
                                .child(
                                    text(if expanded { "Hide ▴" } else { "Details ▾" })
                                        .font(fonts::CAPTION)
                                        .color(p.text_muted),
                                ),
                        ),
                );

            if expanded {
                let mut detail = col()
                    .w_full()
                    .pt(8.0)
                    .gap(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], p.subtle_rim);

                if owes {
                    let fname_for_all = fname.clone();
                    let fname_for_link = fname.clone();
                    detail = detail.child(
                        row()
                            .w_full()
                            .gap(8.0)
                            .child(
                                etched_pill_button(
                                    format!("mark-all-paid-{fid}"),
                                    "Mark all paid",
                                    p,
                                    BezelAccent::Verdigris,
                                    p.verdigris,
                                    light_angle,
                                )
                                .grow(1.0)
                                .on_press(move |st: &mut AppState| {
                                    st.mark_all_paid_for_friend(fid, &fname_for_all);
                                }),
                            )
                            .child(
                                etched_pill_button(
                                    format!("link-income-{fid}"),
                                    "Link income",
                                    p,
                                    BezelAccent::Gold,
                                    p.gold,
                                    light_angle,
                                )
                                .grow(1.0)
                                .on_press(move |st: &mut AppState| {
                                    st.open_link_repayment_modal(fid, fname_for_link.clone());
                                }),
                            ),
                    );
                }

                for sp in &s.expanded_friend_splits {
                    let sid = sp.split.id;
                    let is_unpaid = sp.split.status == SplitStatus::Unpaid;
                    let mut split_row = row()
                        .key(format!("friend-split-{sid}"))
                        .w_full()
                        .py(6.0)
                        .justify_between()
                        .center_y()
                        .gap(8.0)
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(
                                    text(sp.transaction_notes.clone())
                                        .font(fonts::BODY)
                                        .color(if is_unpaid {
                                            p.text_primary
                                        } else {
                                            p.text_muted
                                        })
                                        .wrap(),
                                )
                                .child(
                                    text(format!(
                                        "{} · {}",
                                        format_timestamp_short(sp.transaction_occurred_at),
                                        if sp.split.settled_by_transaction_id.is_some() {
                                            "Linked repayment"
                                        } else if is_unpaid {
                                            "Owes you"
                                        } else {
                                            "Marked paid"
                                        }
                                    ))
                                    .font(fonts::CAPTION)
                                    .color(p.text_muted),
                                ),
                        )
                        .child(
                            text(format_amount_minor(
                                sp.split.amount_minor,
                                &sp.transaction_currency,
                            ))
                            .font(fonts::AMOUNT_SM)
                            .color(if is_unpaid { p.gold } else { p.verdigris }),
                        );

                    if is_unpaid {
                        split_row = split_row.child(
                            etched_chip(
                                el()
                                    .key(format!("mark-paid-{sid}"))
                                    .px(9.0)
                                    .h(26.0)
                                    .center()
                                    .fill(p.surface)
                                    .press(p.surface_pressed)
                                    .on_press(move |st: &mut AppState| {
                                        st.mark_split_paid(sid, fid);
                                    })
                                    .child(
                                        text("Paid")
                                            .font(fonts::CAPTION)
                                            .color(p.verdigris),
                                    ),
                                p,
                                BezelAccent::Verdigris,
                                999.0,
                                1.1,
                                light_angle,
                            ),
                        );
                    }
                    detail = detail.child(split_row);
                }

                card = card.child(detail);
            }

            content = content.child(etched_card(
                card,
                p,
                accent,
                &s.light_dir,
                if pulsed { 0.85 } else { 0.0 },
            ));
        }
    }

    content
}

pub fn link_repayment_overlay(
    s: &AppState,
    p: SilverPalette,
    light_angle: f32,
    bottom_inset: f32,
) -> El {
    let Some(modal) = s.link_repayment_modal.as_ref() else {
        return el();
    };

    let mut splits_col = col().w_full().gap(6.0);
    for sp in &modal.unpaid_splits {
        let sid = sp.split.id;
        let checked = modal.selected_split_ids.contains(&sid);
        let row_el = etched_chip(
            row()
                .key(format!("link-sp-{sid}"))
                .w_full()
                .padding(10.0)
                .justify_between()
                .center_y()
                .fill(p.surface)
                .on_press(move |st: &mut AppState| {
                    if let Some(m) = st.link_repayment_modal.as_mut() {
                        if !m.selected_split_ids.remove(&sid) {
                            m.selected_split_ids.insert(sid);
                        }
                    }
                })
                .child(
                    text(format!(
                        "{} {}",
                        if checked { "●" } else { "○" },
                        sp.transaction_notes
                    ))
                    .font(fonts::BODY)
                    .color(if checked { p.text_primary } else { p.text_secondary }),
                )
                .child(
                    text(format_amount_minor(
                        sp.split.amount_minor,
                        &sp.transaction_currency,
                    ))
                    .font(fonts::AMOUNT_SM)
                    .color(p.gold),
                ),
            p,
            if checked {
                BezelAccent::Gold
            } else {
                BezelAccent::Subtle
            },
            10.0,
            1.1,
            light_angle,
        );
        splits_col = splits_col.child(row_el);
    }

    let mut income_col = col().w_full().gap(6.0);
    if modal.candidate_incomes.is_empty() {
        income_col = income_col.child(
            text("No unlinked incoming transfers found. Log or parse an Income alert first, or use Mark paid.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        for inc in &modal.candidate_incomes {
            let tid = inc.transaction.id;
            let selected = modal.selected_income_tx_id == Some(tid);
            let row_el = etched_chip(
                row()
                    .key(format!("link-inc-{tid}"))
                    .w_full()
                    .padding(10.0)
                    .justify_between()
                    .center_y()
                    .fill(p.surface)
                    .on_press(move |st: &mut AppState| {
                        if let Some(m) = st.link_repayment_modal.as_mut() {
                            m.selected_income_tx_id = Some(tid);
                        }
                    })
                    .child(
                        text(format!(
                            "{} {}",
                            if selected { "●" } else { "○" },
                            inc.transaction.notes
                        ))
                        .font(fonts::BODY)
                        .color(if selected { p.text_primary } else { p.text_secondary })
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                    )
                    .child(
                        text(format_amount_minor(
                            inc.transaction.total_amount_minor,
                            &inc.transaction.currency,
                        ))
                        .font(fonts::AMOUNT_SM)
                        .color(p.verdigris),
                    ),
                p,
                if selected {
                    BezelAccent::Verdigris
                } else {
                    BezelAccent::Subtle
                },
                10.0,
                1.15,
                light_angle,
            );
            income_col = income_col.child(row_el);
        }
    }

    let sheet = col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text(format!("Link Repayment · {}", modal.friend_name))
                        .font(fonts::CARD_TITLE)
                        .color(p.text_primary),
                )
                .child(
                    text("Close")
                        .key("link-repay-close")
                        .font(fonts::BUTTON)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.link_repayment_modal = None),
                ),
        )
        .child(section_label("1. SELECT UNPAID ITEMS", p))
        .child(splits_col)
        .child(section_label("2. PICK INCOMING TRANSFER", p))
        .child(income_col)
        .child(
            etched_action_button(
                "link-repay-confirm",
                "Link & Settle Without Inflating Income",
                p,
                BezelAccent::Verdigris,
                p.verdigris,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.confirm_link_repayment()),
        );

    let card = etched_card(sheet, p, BezelAccent::Verdigris, &s.light_dir, 0.0);
    modal_backdrop(
        "link-repayment-modal",
        p,
        bottom_inset,
        |st| st.link_repayment_modal = None,
        card,
    )
}
