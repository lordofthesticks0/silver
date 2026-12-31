use std::f32::consts::PI;

use rune::{col, el, icon, row, text, El, Haptic, Tx};
use silver_core::model::SplitStatus;
use silver_core::number::format_amount_minor;

use crate::icons;
use crate::motion;
use crate::state::{AppState, FriendsSegment};
use crate::theme::{fonts, radii, space, BezelAccent, SilverPalette};
use crate::views::{
    avatar_circle, bottom_sheet, flat_card, flat_text_field, format_currency_parts,
    format_timestamp_short, hero_card, inline_pill, primary_cta_button, section_label,
    segmented_control, silver_checkbox, tonal_button,
};

pub fn friends_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let cur = &s.summary.currency;
    let total_owed = s.summary.total_owed_to_you_minor;
    let (cur_prefix, digits) = format_currency_parts(total_owed, cur);

    // 1. Friends Hero Card (sole Tier-1 WGSL SDF bezel on Friends — Gold strictly for owed money)
    let hero_inner = col()
        .key("friends-hero")
        .w_full()
        .padding(space::CARD_PAD)
        .gap(8.0)
        .child(section_label("TOTAL OWED TO YOU", p))
        .child(
            row()
                .gap(6.0)
                .items_end()
                .child(
                    text(cur_prefix)
                        .font(fonts::HERO_CURRENCY)
                        .color(if total_owed > 0 {
                            p.gold.alpha(0.72)
                        } else {
                            p.text_muted
                        })
                        .pb(5.0),
                )
                .child(
                    text(digits)
                        .font(fonts::HERO_AMOUNT)
                        .color(if total_owed > 0 { p.gold } else { p.text_primary }),
                ),
        )
        .child(
            text("Link an incoming transfer or mark paid to settle without inflating personal income.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );

    let hero = hero_card(
        hero_inner,
        p,
        if total_owed > 0 {
            BezelAccent::Gold
        } else {
            BezelAccent::Silver
        },
        &s.light_dir,
        &s.friends_pulse,
    )
    .transition(motion::card_enter());

    // 2. Real segmented control (Owes you / Settled) with sliding thumb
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

    let seg_opts = [
        (
            FriendsSegment::OwesYou,
            "seg-owes-you",
            format!("Owes you ({owes_count})"),
        ),
        (
            FriendsSegment::Settled,
            "seg-settled",
            format!("Settled ({settled_count})"),
        ),
    ];
    let seg_row = segmented_control(
        "friends-seg",
        &seg_opts,
        s.friends_segment,
        p,
        |st, seg, tx| {
            tx.haptic(Haptic::Selection);
            st.friends_segment = seg;
        },
    );

    let mut content = col()
        .w_full()
        .gap(space::GROUP_GAP)
        .child(hero)
        .child(seg_row);

    // Inline Add Friend form (smooth height reveal)
    if s.show_add_friend {
        let name_field = flat_text_field(
            "new-friend-name",
            &s.new_friend_name,
            "Friend's name (e.g. Budi)",
            fonts::BODY,
            p,
            42.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_friend_name);

        let notes_field = flat_text_field(
            "new-friend-notes",
            &s.new_friend_notes,
            "Optional note (e.g. BCA / GoPay)",
            fonts::CAPTION,
            p,
            40.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_friend_notes);

        let add_card = col()
            .key("add-friend-card")
            .w_full()
            .padding(space::CARD_PAD)
            .gap(10.0)
            .child(section_label("ADD FRIEND", p))
            .child(name_field)
            .child(notes_field)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        primary_cta_button("add-friend-save", "Save Friend", p, light_angle)
                            .grow(1.0)
                            .h(40.0)
                            .on_press(|st: &mut AppState| st.add_friend_from_form()),
                    )
                    .child(
                        tonal_button("add-friend-cancel", "Cancel", p, None)
                            .h(40.0)
                            .on_press(|st: &mut AppState| st.show_add_friend = false),
                    ),
            );
        content = content.child(flat_card(add_card, p).transition(motion::card_enter()));
    }

    // 3. Friend Rows inside flat elevation cards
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
            .padding(20.0)
            .child(text(msg).w_full().wrap().font(fonts::BODY).color(p.text_secondary));
        content = content.child(flat_card(empty, p));
    } else {
        for (idx, fb) in visible.into_iter().enumerate() {
            let fid = fb.friend.id;
            let fname = fb.friend.name.clone();
            let expanded = s.expanded_friend_id == Some(fid);
            let owes = fb.owes_you_minor > 0;
            let pulsed = s.verdigris_pulse_active && s.verdigris_pulse_friend_id == Some(fid);

            let (avatar_bg, avatar_fg, amount_text, amount_color, sub_label) = if pulsed {
                (
                    p.verdigris_tint,
                    p.verdigris,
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
                    p.gold_tint,
                    p.gold,
                    format_amount_minor(fb.owes_you_minor, &fb.currency),
                    p.gold,
                    format!(
                        "{} unpaid {}{}",
                        fb.unpaid_count,
                        if fb.unpaid_count == 1 { "item" } else { "items" },
                        if fb.friend.notes.is_empty() {
                            String::new()
                        } else {
                            format!(" · {}", fb.friend.notes)
                        }
                    ),
                )
            } else {
                (
                    p.verdigris_tint,
                    p.verdigris,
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

            let header_row = row()
                .key(format!("friend-header-{fid}"))
                .w_full()
                .px(14.0)
                .py(13.0)
                .justify_between()
                .center_y()
                .gap(12.0)
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    if st.expanded_friend_id == Some(fid) {
                        st.expanded_friend_id = None;
                    } else {
                        st.expanded_friend_id = Some(fid);
                    }
                    st.refresh_all();
                })
                .child(avatar_circle(&fb.friend.name, avatar_bg, avatar_fg, 38.0))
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
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            text(amount_text)
                                .font(fonts::AMOUNT_MD)
                                .color(amount_color),
                        )
                        .child(
                            icon(&icons::CHEVRON_DOWN, 16.0)
                                .color(p.text_muted)
                                .rotate(if expanded { PI } else { 0.0 })
                                .rotate_motion(motion::UI),
                        ),
                );

            let mut detail_inner = col()
                .w_full()
                .px(14.0)
                .pt(10.0)
                .pb(14.0)
                .gap(10.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.divider);

            if expanded {
                if owes {
                    let fname_for_all = fname.clone();
                    let fname_for_link = fname.clone();
                    detail_inner = detail_inner.child(
                        row()
                            .w_full()
                            .gap(8.0)
                            .child(
                                // Mark all paid = Verdigris tonal fill (zero gold button!)
                                tonal_button(
                                    format!("mark-all-paid-{fid}"),
                                    "Mark all paid",
                                    p,
                                    Some(BezelAccent::Verdigris),
                                )
                                .grow(1.0)
                                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                                    tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                                    st.mark_all_paid_for_friend(fid, &fname_for_all);
                                }),
                            )
                            .child(
                                // Link income = Neutral silver tonal fill
                                tonal_button(format!("link-income-{fid}"), "Link income", p, None)
                                    .grow(1.0)
                                    .on_press(move |st: &mut AppState, tx: &mut Tx| {
                                        tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                                        st.open_link_repayment_modal(fid, fname_for_link.clone());
                                    }),
                            ),
                    );
                }

                for (s_idx, sp) in s.expanded_friend_splits.iter().enumerate() {
                    let sid = sp.split.id;
                    let is_unpaid = sp.split.status == SplitStatus::Unpaid;
                    let mut split_row = row()
                        .key(format!("friend-split-{sid}"))
                        .w_full()
                        .py(8.0)
                        .justify_between()
                        .center_y()
                        .gap(10.0)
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
                                    .font(fonts::MICRO)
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
                            inline_pill(
                                format!("mark-paid-{sid}"),
                                "Paid",
                                p,
                                Some(BezelAccent::Verdigris),
                            )
                            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                                tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                                st.mark_split_paid(sid, fid);
                            }),
                        );
                    }
                    if s_idx > 0 {
                        split_row = split_row.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
                    }
                    detail_inner = detail_inner.child(split_row);
                }
            }

            let animated_detail = el()
                .key(format!("friend-detail-{fid}"))
                .w_full()
                .animated_height_auto(expanded, motion::UI)
                .child(detail_inner);

            let card_body = col()
                .key(format!("friend-card-{fid}"))
                .w_full()
                .child(header_row)
                .child(animated_detail);

            let mut card = flat_card(card_body, p)
                .transition(motion::card_enter())
                .enter_delay(motion::card_stagger_delay(idx + 1));

            if pulsed {
                card = card
                    .fill(p.verdigris_tint)
                    .border(1.0, p.verdigris.alpha(0.38));
            }
            content = content.child(card);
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

    let mut splits_col = col()
        .w_full()
        .radius(radii::INNER)
        .fill(p.surface_1)
        .border(1.0, p.border_subtle);
    for (idx, sp) in modal.unpaid_splits.iter().enumerate() {
        let sid = sp.split.id;
        let checked = modal.selected_split_ids.contains(&sid);
        let mut r = row()
            .key(format!("link-sp-{sid}"))
            .w_full()
            .px(12.0)
            .py(11.0)
            .justify_between()
            .center_y()
            .gap(10.0)
            .opacity(if checked { 1.0 } else { 0.58 })
            .opacity_motion(motion::SNAP)
            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                if let Some(m) = st.link_repayment_modal.as_mut()
                    && !m.selected_split_ids.remove(&sid)
                {
                    m.selected_split_ids.insert(sid);
                }
            })
            .child(
                row()
                    .gap(10.0)
                    .center_y()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .child(silver_checkbox(checked, BezelAccent::Gold, p))
                    .child(
                        text(sp.transaction_notes.clone())
                            .font(fonts::BODY)
                            .color(p.text_primary)
                            .grow(1.0)
                            .shrink()
                            .wrap(),
                    ),
            )
            .child(
                text(format_amount_minor(
                    sp.split.amount_minor,
                    &sp.transaction_currency,
                ))
                .font(fonts::AMOUNT_SM)
                .color(p.gold),
            );
        if idx > 0 {
            r = r.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
        }
        splits_col = splits_col.child(r);
    }

    let mut income_col = col()
        .w_full()
        .radius(radii::INNER)
        .fill(p.surface_1)
        .border(1.0, p.border_subtle);
    if modal.candidate_incomes.is_empty() {
        income_col = income_col.padding(14.0).child(
            text("No unlinked incoming transfers found. Log or parse an Income alert first, or use Mark paid.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        for (idx, inc) in modal.candidate_incomes.iter().enumerate() {
            let tid = inc.transaction.id;
            let selected = modal.selected_income_tx_id == Some(tid);
            let mut r = row()
                .key(format!("link-inc-{tid}"))
                .w_full()
                .px(12.0)
                .py(11.0)
                .justify_between()
                .center_y()
                .gap(10.0)
                .opacity(if selected { 1.0 } else { 0.58 })
                .opacity_motion(motion::SNAP)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    if let Some(m) = st.link_repayment_modal.as_mut() {
                        m.selected_income_tx_id = Some(tid);
                    }
                })
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .child(silver_checkbox(selected, BezelAccent::Verdigris, p))
                        .child(
                            text(inc.transaction.notes.clone())
                                .font(fonts::BODY)
                                .color(p.text_primary)
                                .grow(1.0)
                                .shrink()
                                .wrap(),
                        ),
                )
                .child(
                    text(format_amount_minor(
                        inc.transaction.total_amount_minor,
                        &inc.transaction.currency,
                    ))
                    .font(fonts::AMOUNT_SM)
                    .color(p.verdigris),
                );
            if idx > 0 {
                r = r.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
            }
            income_col = income_col.child(r);
        }
    }

    let body = col()
        .w_full()
        .gap(12.0)
        .child(section_label("1. SELECT UNPAID ITEMS", p))
        .child(splits_col)
        .child(section_label("2. PICK INCOMING TRANSFER", p))
        .child(income_col)
        .child(
            primary_cta_button(
                "link-repay-confirm",
                "Link & Settle",
                p,
                light_angle,
            )
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                st.confirm_link_repayment();
            }),
        );

    bottom_sheet(
        "link-repayment-modal",
        format!("Link Repayment · {}", modal.friend_name),
        Some("Repayments settle splits without inflating your personal income".into()),
        "link-repay-close",
        p,
        bottom_inset,
        s.sheet_drag_y,
        |st| st.link_repayment_modal = None,
        body,
    )
}
