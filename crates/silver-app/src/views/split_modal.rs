use rune::{col, el, row, text, El, Spring};
use silver_core::number::format_amount_minor;

use crate::shader::etched_chip;
use crate::state::{AppState, SplitMode};
use crate::theme::{fonts, BezelAccent, SilverPalette};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field, modal_backdrop,
    section_label,
};

pub fn split_modal_overlay(
    s: &AppState,
    p: SilverPalette,
    light_angle: f32,
    bottom_inset: f32,
) -> El {
    let Some(modal) = s.split_modal.as_ref() else {
        return el();
    };

    let preview = AppState::compute_split_preview(modal);
    let (your_share, friend_total, preview_err) = match &preview {
        Ok((yours, shares)) => {
            let fsum: i64 = shares.iter().map(|(_, amt)| *amt).sum();
            (*yours, fsum, None)
        }
        Err(e) => (modal.total_amount_minor, 0, Some(e.clone())),
    };

    let total_f = modal.total_amount_minor.max(1) as f32;
    let your_ratio = (your_share as f32 / total_f).clamp(0.0, 1.0);
    let friend_ratio = (friend_total as f32 / total_f).clamp(0.0, 1.0);
    // 120 Hz spring-animated proportion bar splitting Your Share vs Friends Owe You
    let mut split_bar = row()
        .key("split-proportion-bar")
        .w_full()
        .h(6.0)
        .gap(3.0)
        .child(
            el()
                .key("your-share-bar")
                .grow(your_ratio.max(0.04))
                .h(6.0)
                .radius(3.0)
                .fill(p.text_primary)
                .motion(Spring::new(0.28, 0.82)),
        );
    if friend_ratio > 0.001 {
        split_bar = split_bar.child(
            el()
                .key("friend-share-bar")
                .grow(friend_ratio)
                .h(6.0)
                .radius(3.0)
                .fill(p.gold)
                .motion(Spring::new(0.28, 0.82)),
        );
    }

    let mode_row = row()
        .w_full()
        .gap(8.0)
        .child(
            etched_pill_button(
                "split-mode-equal",
                "Equal split",
                p,
                if modal.mode == SplitMode::Equal {
                    BezelAccent::SilverBright
                } else {
                    BezelAccent::Subtle
                },
                if modal.mode == SplitMode::Equal {
                    p.text_primary
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .grow(1.0)
            .on_press(|st: &mut AppState| {
                if let Some(m) = st.split_modal.as_mut() {
                    m.mode = SplitMode::Equal;
                    m.error = None;
                }
            }),
        )
        .child(
            etched_pill_button(
                "split-mode-custom",
                "Custom shares",
                p,
                if modal.mode == SplitMode::Custom {
                    BezelAccent::Gold
                } else {
                    BezelAccent::Subtle
                },
                if modal.mode == SplitMode::Custom {
                    p.gold
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .grow(1.0)
            .on_press(|st: &mut AppState| {
                if let Some(m) = st.split_modal.as_mut() {
                    m.mode = SplitMode::Custom;
                    m.error = None;
                }
            }),
        );

    let mut friend_list = col().w_full().gap(8.0);
    if s.friend_balances.is_empty() {
        friend_list = friend_list.child(
            text("Add a friend in the Friends tab first to split bills with them.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        let people_count = modal.selected_friend_ids.len() as i64 + 1;
        let equal_share = modal.total_amount_minor / people_count.max(1);

        for fb in &s.friend_balances {
            let fid = fb.friend.id;
            let selected = modal.selected_friend_ids.contains(&fid);

            let mut row_box = col().w_full().gap(6.0);
            let toggle_row = etched_chip(
                row()
                    .key(format!("split-friend-{fid}"))
                    .w_full()
                    .padding(10.0)
                    .justify_between()
                    .center_y()
                    .fill(p.surface)
                    .on_press(move |st: &mut AppState| {
                        if let Some(m) = st.split_modal.as_mut() {
                            if !m.selected_friend_ids.remove(&fid) {
                                m.selected_friend_ids.insert(fid);
                            }
                            m.error = None;
                        }
                    })
                    .child(
                        text(format!(
                            "{} {}",
                            if selected { "●" } else { "○" },
                            fb.friend.name
                        ))
                        .font(fonts::BODY)
                        .color(if selected {
                            p.text_primary
                        } else {
                            p.text_secondary
                        }),
                    )
                    .child(
                        text(if selected && modal.mode == SplitMode::Equal {
                            format_amount_minor(equal_share, &modal.currency)
                        } else if selected {
                            "Custom".to_string()
                        } else {
                            "Tap to add".to_string()
                        })
                        .font(fonts::AMOUNT_SM)
                        .color(if selected { p.gold } else { p.text_muted }),
                    ),
                p,
                if selected {
                    BezelAccent::Gold
                } else {
                    BezelAccent::Subtle
                },
                10.0,
                1.15,
                light_angle,
            );
            row_box = row_box.child(toggle_row);

            if selected && modal.mode == SplitMode::Custom
                && let Some((_, edit)) = modal.custom_inputs.iter().find(|(id, _)| *id == fid)
            {
                let custom_field = etched_text_field(
                    format!("split-custom-input-{fid}"),
                    edit,
                    "Friend's share (e.g. 40.000)",
                    fonts::AMOUNT_SM,
                    p,
                    light_angle,
                    38.0,
                )
                .on_edit_opt(move |st: &mut AppState| {
                    st.split_modal.as_mut().and_then(|m| {
                        m.custom_inputs
                            .iter_mut()
                            .find(|(id, _)| *id == fid)
                            .map(|(_, e)| e)
                    })
                });
                row_box = row_box.child(custom_field);
            }

            friend_list = friend_list.child(row_box);
        }
    }

    let mut sheet = col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Split With Friends")
                                .font(fonts::SCREEN_TITLE)
                                .color(p.text_primary),
                        )
                        .child(
                            text(format!(
                                "{} · Total {}",
                                modal.transaction_notes,
                                format_amount_minor(modal.total_amount_minor, &modal.currency)
                            ))
                            .font(fonts::CAPTION)
                            .color(p.text_secondary),
                        ),
                )
                .child(
                    text("Close")
                        .key("split-modal-close")
                        .font(fonts::BUTTON)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.split_modal = None),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            col()
                                .gap(2.0)
                                .child(section_label("YOUR SHARE", p))
                                .child(
                                    text(format_amount_minor(your_share, &modal.currency))
                                        .key("split-your-share")
                                        .font(fonts::AMOUNT_LG)
                                        .color(p.text_primary),
                                ),
                        )
                        .child(
                            col()
                                .gap(2.0)
                                .child(section_label("FRIENDS OWE YOU", p))
                                .child(
                                    text(format_amount_minor(friend_total, &modal.currency))
                                        .key("split-friends-total")
                                        .font(fonts::AMOUNT_LG)
                                        .color(p.gold),
                                ),
                        ),
                )
                .child(split_bar),
        )
        .child(mode_row)
        .child(section_label("WHO WAS ON THIS BILL?", p))
        .child(friend_list);

    if let Some(err) = modal.error.clone().or(preview_err) {
        sheet = sheet.child(text(err).font(fonts::CAPTION).color(p.danger));
    }

    sheet = sheet.child(
        etched_action_button(
            "split-save-btn",
            "Save Split",
            p,
            BezelAccent::Gold,
            p.gold,
            light_angle,
        )
        .on_press(|st: &mut AppState| st.save_split_modal()),
    );

    let card = etched_card(sheet, p, BezelAccent::Gold, &s.light_dir, 0.0);
    modal_backdrop(
        "split-modal",
        p,
        bottom_inset,
        |st| st.split_modal = None,
        card,
    )
}
