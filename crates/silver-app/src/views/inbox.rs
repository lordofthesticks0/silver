use rune::{col, el, icon, row, text, El, Haptic, Tx};
use silver_core::model::NotificationStatus;

use crate::icons;
use crate::motion;
use crate::state::{AppState, InboxFilter};
use crate::theme::{fonts, radii, space, BezelAccent, SilverPalette};
use crate::views::{
    bottom_sheet, flat_card, flat_text_field, format_timestamp_short, inline_pill,
    primary_cta_button, section_label, tonal_button,
};

pub fn inbox_view(s: &AppState, p: SilverPalette, _light_angle: f32) -> El {
    let actionable = s.actionable_inbox_count();

    // Compact summary & quick actions card (flat elevation, zero gold misuse)
    let action_card = col()
        .w_full()
        .padding(space::CARD_PAD)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(3.0)
                        .child(section_label("CAPTURE QUEUE", p))
                        .child(
                            text(if actionable == 0 {
                                "All alerts matched by rules".to_string()
                            } else if actionable == 1 {
                                "1 alert waiting for a rule".to_string()
                            } else {
                                format!("{actionable} alerts waiting for a rule")
                            })
                            .font(fonts::CARD_TITLE)
                            .color(p.text_primary),
                        ),
                )
                .child(
                    tonal_button("inbox-tutorial-btn", "20s Tutorial", p, None)
                        .on_press(|st: &mut AppState| st.open_tutorial()),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    tonal_button("inbox-reparse-btn", "Re-parse Queue", p, None)
                        .grow(1.0)
                        .on_press(|st: &mut AppState, tx: &mut Tx| {
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                            st.reparse_all_pending();
                        }),
                )
                .child(
                    tonal_button("inbox-sim-btn", "+ Test Alert", p, None)
                        .on_press(|st: &mut AppState| st.open_simulate_modal()),
                ),
        );

    // Status filter chips (single-line horizontal strip — zero orphan wrap)
    let mut filter_row = row().gap(6.0);
    for filter in [
        InboxFilter::Actionable,
        InboxFilter::Pending,
        InboxFilter::Parsed,
        InboxFilter::Ignored,
        InboxFilter::All,
    ] {
        let active = s.inbox_filter == filter;
        filter_row = filter_row.child(
            el().key(format!("inbox-filter-{filter:?}"))
                .px(11.0)
                .h(30.0)
                .center()
                .radius(radii::PILL)
                .fill(if active { p.cta_bg } else { p.surface_2 })
                .press(p.surface_pressed)
                .press_scale(0.96)
                .press_motion(motion::SNAP, motion::SNAP)
                .motion(motion::SNAP)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    st.inbox_filter = filter;
                })
                .child(
                    text(filter.label())
                        .font(fonts::CAPTION)
                        .color(if active { p.cta_fg } else { p.text_secondary }),
                ),
        );
    }
    let filter_strip = el()
        .w_full()
        .scroll_x()
        .scroll_edge_fade(12.0)
        .child(filter_row);

    // App filter strip (single-line horizontal scroll)
    let mut app_row = row().gap(6.0);
    let all_apps_active = s.inbox_app_filter.is_none();
    app_row = app_row.child(
        el().key("inbox-app-all")
            .px(10.0)
            .h(26.0)
            .center()
            .radius(radii::PILL)
            .fill(if all_apps_active { p.surface_3 } else { p.surface_1 })
            .border(1.0, p.border_subtle)
            .press(p.surface_pressed)
            .on_press(|st: &mut AppState| st.inbox_app_filter = None)
            .child(
                text("All apps")
                    .font(fonts::MICRO)
                    .color(if all_apps_active {
                        p.text_primary
                    } else {
                        p.text_muted
                    }),
            ),
    );
    for app in &s.watched_apps {
        let pkg = app.package_id.clone();
        let active = s.inbox_app_filter.as_deref() == Some(pkg.as_str());
        app_row = app_row.child(
            el().key(format!("inbox-app-{pkg}"))
                .px(10.0)
                .h(26.0)
                .center()
                .radius(radii::PILL)
                .fill(if active { p.surface_3 } else { p.surface_1 })
                .border(1.0, p.border_subtle)
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState| st.inbox_app_filter = Some(pkg.clone()))
                .child(
                    text(app.display_name.clone())
                        .font(fonts::MICRO)
                        .color(if active {
                            p.text_primary
                        } else {
                            p.text_muted
                        }),
                ),
        );
    }
    let app_strip = el()
        .w_full()
        .scroll_x()
        .scroll_edge_fade(12.0)
        .child(app_row);

    let items = s.filtered_notifications();
    let mut content = col()
        .w_full()
        .gap(space::GROUP_GAP)
        .child(
            flat_card(action_card, p)
                .key("inbox-summary-card")
                .transition(motion::card_enter()),
        )
        .child(col().w_full().gap(8.0).child(filter_strip).child(app_strip));

    if items.is_empty() {
        let empty = col()
            .w_full()
            .padding(20.0)
            .gap(8.0)
            .child(
                text("Inbox queue is clear")
                    .font(fonts::CARD_TITLE)
                    .color(p.text_primary),
            )
            .child(
                text("Selected banking and e-wallet alerts appear here automatically in the background. Tap + to test an alert.")
                    .w_full()
                    .wrap()
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
            );
        content = content.child(flat_card(empty, p));
    } else {
        // Flat grouped notification list with hairline dividers & amber dots for unparsed items
        let mut list_box = col().w_full().py(4.0);
        for (idx, notif) in items.into_iter().enumerate() {
            let nid = notif.id;
            let app_name = s.app_display_name(&notif.package_id);
            let is_actionable = matches!(
                notif.status,
                NotificationStatus::Pending | NotificationStatus::Unmatched
            );
            let (dot_color, status_label) = match notif.status {
                NotificationStatus::Pending => (p.amber, "Needs rule"),
                NotificationStatus::Unmatched => (p.amber, "Unmatched"),
                NotificationStatus::Parsed => (p.verdigris, "Parsed"),
                NotificationStatus::Ignored => (p.text_muted, "Ignored"),
            };

            let mut item_row = col()
                .key(format!("notif-{nid}"))
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(7.0)
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    st.open_builder_for_notification(nid);
                })
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(8.0)
                        .child(
                            row()
                                .gap(8.0)
                                .center_y()
                                .grow(1.0)
                                .shrink()
                                .child(
                                    el().size(8.0, 8.0)
                                        .radius(radii::PILL)
                                        .fill(dot_color),
                                )
                                .child(
                                    text(app_name)
                                        .font(fonts::CARD_TITLE)
                                        .color(p.text_primary),
                                )
                                .child(
                                    text(format!("· {status_label}"))
                                        .font(fonts::MICRO)
                                        .color(dot_color),
                                ),
                        )
                        .child(
                            text(format_timestamp_short(notif.received_at))
                                .font(fonts::MICRO)
                                .color(p.text_muted),
                        ),
                )
                .child(
                    text(notif.combined_text())
                        .w_full()
                        .wrap()
                        .font(fonts::CODE)
                        .color(p.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            text(notif.package_id.clone())
                                .font(fonts::MICRO)
                                .color(p.text_muted),
                        )
                        .child(if is_actionable {
                            inline_pill(
                                format!("build-rule-{nid}"),
                                "Build rule",
                                p,
                                Some(BezelAccent::SilverBright),
                            )
                        } else {
                            row()
                                .gap(3.0)
                                .center_y()
                                .child(
                                    text("Inspect")
                                        .font(fonts::MICRO)
                                        .color(p.text_muted),
                                )
                                .child(icon(&icons::CHEVRON_RIGHT, 12.0).color(p.text_muted))
                        }),
                );

            if idx > 0 {
                item_row = item_row.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
            }
            list_box = list_box.child(item_row);
        }

        content = content.child(
            flat_card(list_box, p)
                .key("inbox-list-card")
                .transition(motion::card_enter())
                .enter_delay(motion::card_stagger_delay(1)),
        );
    }

    content
}

pub fn simulate_modal_overlay(
    s: &AppState,
    p: SilverPalette,
    light_angle: f32,
    bottom_inset: f32,
) -> El {
    let Some(modal) = s.simulate_modal.as_ref() else {
        return el();
    };

    let mut pkg_row = row().w_full().gap(6.0).flex_wrap();
    let presets = [
        ("com.bca", "BCA mobile"),
        ("com.gojek.app", "GoPay"),
        ("ovo.id", "OVO"),
    ];
    for (pkg, label) in presets {
        let active = modal.package_id == pkg;
        pkg_row = pkg_row.child(
            tonal_button(
                format!("sim-pkg-{pkg}"),
                label,
                p,
                if active { Some(BezelAccent::SilverBright) } else { None },
            )
            .h(32.0)
            .px(12.0)
            .on_press(move |st: &mut AppState| {
                if let Some(m) = st.simulate_modal.as_mut() {
                    m.package_id = pkg.to_string();
                }
            }),
        );
    }

    let title_field = flat_text_field(
        "sim-title-input",
        &modal.title_input,
        "Notification title",
        fonts::BODY,
        p,
        42.0,
    )
    .on_edit_opt(|st: &mut AppState| st.simulate_modal.as_mut().map(|m| &mut m.title_input));

    let body_field = flat_text_field(
        "sim-body-input",
        &modal.body_input,
        "Notification body (e.g. Pembayaran Rp35.000 berhasil)",
        fonts::CODE,
        p,
        68.0,
    )
    .on_edit_opt(|st: &mut AppState| st.simulate_modal.as_mut().map(|m| &mut m.body_input));

    let body = col()
        .w_full()
        .gap(12.0)
        .child(section_label("SOURCE APP", p))
        .child(pkg_row)
        .child(title_field)
        .child(body_field)
        .child(
            primary_cta_button("sim-submit-btn", "Capture Notification", p, light_angle)
                .on_press(|st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Medium));
                    st.submit_simulated_notification();
                }),
        );

    bottom_sheet(
        "simulate-notif-modal",
        "Simulate Alert",
        Some("Test how Silver buffers and parses incoming notifications".into()),
        "sim-close",
        p,
        bottom_inset,
        s.sheet_drag_y,
        |st| st.simulate_modal = None,
        body,
    )
}
