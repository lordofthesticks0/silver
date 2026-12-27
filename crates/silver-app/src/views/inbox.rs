use rune::{col, el, row, text, El};
use silver_core::model::NotificationStatus;

use crate::shader::etched_chip;
use crate::state::{AppState, InboxFilter};
use crate::theme::{fonts, BezelAccent, SilverPalette};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field,
    format_timestamp_short, modal_backdrop, section_label,
};

pub fn inbox_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let actionable = s.actionable_inbox_count();

    // Header summary + quick actions
    let action_card = col()
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(2.0)
                        .child(section_label("CAPTURE & BUFFER QUEUE", p))
                        .child(
                            text(format!("{actionable} waiting for a visual rule"))
                                .font(fonts::BODY)
                                .color(p.text_secondary),
                        ),
                )
                .child(
                    etched_pill_button(
                        "inbox-tutorial-btn",
                        "20s Tutorial",
                        p,
                        BezelAccent::Gold,
                        p.gold,
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| st.open_tutorial()),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    etched_pill_button(
                        "inbox-reparse-btn",
                        "Re-parse Queue",
                        p,
                        BezelAccent::SilverBright,
                        p.text_primary,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| st.reparse_all_pending()),
                )
                .child(
                    etched_pill_button(
                        "inbox-sim-btn",
                        "+ Test Alert",
                        p,
                        BezelAccent::Silver,
                        p.text_secondary,
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| st.open_simulate_modal()),
                ),
        );

    // Status filter chips
    let mut filter_row = row().w_full().gap(6.0).flex_wrap();
    for filter in [
        InboxFilter::Actionable,
        InboxFilter::Pending,
        InboxFilter::Parsed,
        InboxFilter::Ignored,
        InboxFilter::All,
    ] {
        let active = s.inbox_filter == filter;
        filter_row = filter_row.child(
            etched_pill_button(
                format!("inbox-filter-{filter:?}"),
                filter.label(),
                p,
                if active {
                    BezelAccent::SilverBright
                } else {
                    BezelAccent::Subtle
                },
                if active {
                    p.text_primary
                } else {
                    p.text_secondary
                },
                light_angle,
            )
            .on_press(move |st: &mut AppState| st.inbox_filter = filter),
        );
    }

    // App filter chips
    let mut app_row = row().w_full().gap(6.0).flex_wrap();
    let all_apps_active = s.inbox_app_filter.is_none();
    app_row = app_row.child(
        etched_pill_button(
            "inbox-app-all",
            "All apps",
            p,
            if all_apps_active {
                BezelAccent::Silver
            } else {
                BezelAccent::Subtle
            },
            if all_apps_active {
                p.text_primary
            } else {
                p.text_muted
            },
            light_angle,
        )
        .on_press(|st: &mut AppState| st.inbox_app_filter = None),
    );
    for app in &s.watched_apps {
        let pkg = app.package_id.clone();
        let active = s.inbox_app_filter.as_deref() == Some(pkg.as_str());
        app_row = app_row.child(
            etched_pill_button(
                format!("inbox-app-{pkg}"),
                app.display_name.clone(),
                p,
                if active {
                    BezelAccent::SilverBright
                } else {
                    BezelAccent::Subtle
                },
                if active { p.text_primary } else { p.text_secondary },
                light_angle,
            )
            .on_press(move |st: &mut AppState| st.inbox_app_filter = Some(pkg.clone())),
        );
    }

    let items = s.filtered_notifications();
    let mut content = col()
        .w_full()
        .gap(12.0)
        .child(etched_card(
            action_card,
            p,
            BezelAccent::Silver,
            &s.light_dir,
            0.0,
        ))
        .child(filter_row)
        .child(app_row);

    if items.is_empty() {
        let empty = col()
            .w_full()
            .padding(18.0)
            .gap(8.0)
            .child(
                text("Inbox queue is clear")
                    .font(fonts::CARD_TITLE)
                    .color(p.text_primary),
            )
            .child(
                text("Selected banking & e-wallet alerts appear here automatically in the background. Tap '+ Test Alert' to simulate a notification.")
                    .w_full()
                    .wrap()
                    .font(fonts::CAPTION)
                    .color(p.text_secondary),
            );
        content = content.child(etched_card(empty, p, BezelAccent::Subtle, &s.light_dir, 0.0));
    } else {
        for notif in items {
            let nid = notif.id;
            let app_name = s.app_display_name(&notif.package_id);
            let (status_label, status_color, bezel) = match notif.status {
                NotificationStatus::Pending => ("PENDING", p.gold, BezelAccent::Silver),
                NotificationStatus::Unmatched => ("UNMATCHED", p.danger, BezelAccent::Gold),
                NotificationStatus::Parsed => ("PARSED", p.verdigris, BezelAccent::Subtle),
                NotificationStatus::Ignored => ("IGNORED", p.text_muted, BezelAccent::Subtle),
            };
            let badge = etched_chip(
                el().px(8.0).h(22.0).center().fill(p.surface).child(
                    text(status_label)
                        .font(fonts::SECTION_LABEL)
                        .color(status_color),
                ),
                p,
                match notif.status {
                    NotificationStatus::Parsed => BezelAccent::Verdigris,
                    NotificationStatus::Pending => BezelAccent::Gold,
                    NotificationStatus::Unmatched => BezelAccent::Danger,
                    NotificationStatus::Ignored => BezelAccent::Subtle,
                },
                999.0,
                1.0,
                light_angle,
            );

            let card = col()
                .key(format!("notif-{nid}"))
                .w_full()
                .padding(14.0)
                .gap(8.0)
                .press(p.surface_pressed)
                .on_press(move |st: &mut AppState| st.open_builder_for_notification(nid))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    text(app_name)
                                        .font(fonts::CARD_TITLE)
                                        .color(p.text_primary),
                                )
                                .child(badge),
                        )
                        .child(
                            text(format_timestamp_short(notif.received_at))
                                .font(fonts::CAPTION)
                                .color(p.text_muted),
                        ),
                )
                .child(
                    text(notif.combined_text())
                        .w_full()
                        .wrap()
                        .font(fonts::CODE)
                        .color(p.text_primary),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            text(notif.package_id.clone())
                                .font(fonts::CAPTION)
                                .color(p.text_muted),
                        )
                        .child(
                            text("Build visual rule ›")
                                .font(fonts::BUTTON)
                                .color(p.text_primary),
                        ),
                );
            content = content.child(etched_card(card, p, bezel, &s.light_dir, 0.0));
        }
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
            etched_pill_button(
                format!("sim-pkg-{pkg}"),
                label,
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
                if let Some(m) = st.simulate_modal.as_mut() {
                    m.package_id = pkg.to_string();
                }
            }),
        );
    }

    let title_field = etched_text_field(
        "sim-title-input",
        &modal.title_input,
        "Notification title",
        fonts::BODY,
        p,
        light_angle,
        40.0,
    )
    .on_edit_opt(|st: &mut AppState| st.simulate_modal.as_mut().map(|m| &mut m.title_input));

    let body_field = etched_text_field(
        "sim-body-input",
        &modal.body_input,
        "Notification body (e.g. Pembayaran Rp35.000 berhasil)",
        fonts::CODE,
        p,
        light_angle,
        64.0,
    )
    .on_edit_opt(|st: &mut AppState| st.simulate_modal.as_mut().map(|m| &mut m.body_input));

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
                    text("Simulate Notification")
                        .font(fonts::SCREEN_TITLE)
                        .color(p.text_primary),
                )
                .child(
                    text("Close")
                        .key("sim-close")
                        .font(fonts::BUTTON)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.simulate_modal = None),
                ),
        )
        .child(section_label("SOURCE APP", p))
        .child(pkg_row)
        .child(title_field)
        .child(body_field)
        .child(
            etched_action_button(
                "sim-submit-btn",
                "Capture Notification",
                p,
                BezelAccent::SilverBright,
                p.text_primary,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.submit_simulated_notification()),
        );

    let card = etched_card(sheet, p, BezelAccent::SilverBright, &s.light_dir, 0.0);
    modal_backdrop(
        "simulate-notif-modal",
        p,
        bottom_inset,
        |st| st.simulate_modal = None,
        card,
    )
}
