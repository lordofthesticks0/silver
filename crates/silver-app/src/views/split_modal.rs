use rune::{col, el, row, text, El, Haptic, Tx};
use silver_core::number::format_amount_minor;

use crate::motion;
use crate::state::{AppState, SplitMode};
use crate::theme::{fonts, radii, BezelAccent, SilverPalette};
use crate::views::{
    avatar_circle, bottom_sheet, flat_text_field, primary_cta_button, section_label,
    segmented_control, silver_checkbox,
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

    // Smooth ease-out 6px proportion bar (Your Share vs Friends Owe You — zero wobble)
    let mut split_bar = row()
        .key("split-proportion-bar")
        .w_full()
        .h(6.0)
        .gap(2.5)
        .child(
            el().key("your-share-bar")
                .grow(your_ratio.max(0.04))
                .h(6.0)
                .radius(3.0)
                .fill(p.text_primary)
                .frame_motion(motion::disclose()),
        );
    if friend_ratio > 0.001 {
        split_bar = split_bar.child(
            el().key("friend-share-bar")
                .grow(friend_ratio)
                .h(6.0)
                .radius(3.0)
                .fill(p.gold)
                .frame_motion(motion::disclose()),
        );
    }

    // Real segmented control for Equal / Custom
    let mode_opts = [
        (SplitMode::Equal, "split-mode-equal", "Equal split".to_string()),
        (SplitMode::Custom, "split-mode-custom", "Custom shares".to_string()),
    ];
    let mode_seg = segmented_control(
        "split-mode",
        &mode_opts,
        modal.mode,
        p,
        |st, mode, tx| {
            tx.haptic(Haptic::Selection);
            if let Some(m) = st.split_modal.as_mut() {
                m.mode = mode;
                m.error = None;
            }
        },
    );

    let mut friend_list = col()
        .w_full()
        .radius(radii::INNER)
        .fill(p.surface_1)
        .border(1.0, p.border_subtle);

    if s.friend_balances.is_empty() {
        friend_list = friend_list.padding(14.0).child(
            text("Add a friend in the Friends tab first to split bills with them.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        let people_count = modal.selected_friend_ids.len() as i64 + 1;
        let equal_share = modal.total_amount_minor / people_count.max(1);

        for (idx, fb) in s.friend_balances.iter().enumerate() {
            let fid = fb.friend.id;
            let selected = modal.selected_friend_ids.contains(&fid);

            let mut row_box = col().w_full();
            let toggle_row = row()
                .key(format!("split-friend-{fid}"))
                .w_full()
                .px(12.0)
                .py(11.0)
                .justify_between()
                .center_y()
                .gap(10.0)
                .opacity(if selected { 1.0 } else { 0.52 })
                .opacity_motion(motion::micro())
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    if let Some(m) = st.split_modal.as_mut() {
                        if !m.selected_friend_ids.remove(&fid) {
                            m.selected_friend_ids.insert(fid);
                        }
                        m.error = None;
                    }
                })
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .grow(1.0)
                        .shrink()
                        .child(silver_checkbox(selected, BezelAccent::Gold, p))
                        .child(avatar_circle(
                            &fb.friend.name,
                            if selected { p.gold_tint } else { p.surface_3 },
                            if selected { p.gold } else { p.text_secondary },
                            30.0,
                        ))
                        .child(
                            text(fb.friend.name.clone())
                                .font(fonts::BODY)
                                .color(p.text_primary),
                        ),
                )
                .child(
                    text(if selected && modal.mode == SplitMode::Equal {
                        format_amount_minor(equal_share, &modal.currency)
                    } else if selected {
                        "Custom".to_string()
                    } else {
                        "Add".to_string()
                    })
                    .font(fonts::AMOUNT_SM)
                    .color(if selected { p.gold } else { p.text_muted }),
                );

            row_box = row_box.child(toggle_row);

            if selected
                && modal.mode == SplitMode::Custom
                && let Some((_, edit)) = modal.custom_inputs.iter().find(|(id, _)| *id == fid)
            {
                let custom_field = el().w_full().px(12.0).pb(10.0).child(
                    flat_text_field(
                        format!("split-custom-input-{fid}"),
                        edit,
                        "Friend's share (e.g. 40.000)",
                        fonts::AMOUNT_SM,
                        p,
                        38.0,
                    )
                    .on_edit_opt(move |st: &mut AppState| {
                        st.split_modal.as_mut().and_then(|m| {
                            m.custom_inputs
                                .iter_mut()
                                .find(|(id, _)| *id == fid)
                                .map(|(_, e)| e)
                        })
                    }),
                );
                row_box = row_box.child(custom_field);
            }

            if idx > 0 {
                row_box = row_box.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
            }
            friend_list = friend_list.child(row_box);
        }
    }

    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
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
                                .items_end()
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
        .child(mode_seg)
        .child(section_label("WHO WAS ON THIS BILL?", p))
        .child(friend_list);

    if let Some(err) = modal.error.clone().or(preview_err) {
        body = body.child(text(err).font(fonts::CAPTION).color(p.danger));
    }

    body = body.child(
        primary_cta_button("split-save-btn", "Save Split", p, light_angle)
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                st.save_split_modal();
            }),
    );

    bottom_sheet(
        "split-modal",
        "Split With Friends",
        Some(format!(
            "{} · Total {}",
            modal.transaction_notes,
            format_amount_minor(modal.total_amount_minor, &modal.currency)
        )),
        "split-modal-close",
        p,
        bottom_inset,
        s.sheet_drag_y,
        |st| st.split_modal = None,
        body,
    )
}
