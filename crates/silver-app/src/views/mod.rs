pub mod builder;
pub mod friends;
pub mod inbox;
pub mod ledger;
pub mod settings;
pub mod split_modal;

use chrono::{DateTime, Local};
use rune::{
    col, el, row, text, text_input, Color, Cx, El, Live, ScrollSpec, Spring, TextEdit, TextStyle,
    Tx,
};

use crate::shader::{etched_bezel, etched_chip};
use crate::state::{AppState, Tab};
use crate::theme::{fonts, BezelAccent, SilverPalette, ThemeMode};

pub fn root_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let p = SilverPalette::for_mode(s.theme);
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_inset = bottom.max(cx.keyboard_inset());
    let light_angle = current_light_angle(&s.light_dir);

    let mut root = el()
        .key("silver-root")
        .w_full()
        .h_full()
        .fill(p.canvas)
        .on_pointer_move_local(|st: &mut AppState, ev, tx: &mut Tx| {
            st.update_light_from_pointer(ev.x, ev.y, ev.w, ev.h);
            tx.live_only();
        });

    // Full-screen Visual Rule Builder (or Interactive 20-second Tutorial)
    if s.builder.is_some() {
        let builder_el = col()
            .key("builder-shell")
            .w_full()
            .h_full()
            .pt(top + 10.0)
            .pr(right + 16.0)
            .pb(bottom_inset + 14.0)
            .pl(left + 16.0)
            .child(builder::builder_view(s, p, light_angle));
        root = root.child(builder_el);
        if let Some((ref msg, accent)) = s.toast {
            root = root.child(toast_overlay(msg, accent, p, bottom_inset + 64.0, light_angle));
        }
        return root;
    }

    // Main 4-tab mobile shell
    let mut main_col = col()
        .key("main-shell")
        .w_full()
        .h_full()
        .pt(top + 10.0)
        .pr(right)
        .pb(bottom_inset)
        .pl(left);

    // Top bar: SILVER monogram + Theme toggle + tab primary CTA
    main_col = main_col.child(top_header(s, p, light_angle));

    // Optional Android `:listener` kill detection banner (ApplicationExitInfo)
    if s.host_status.listener_killed {
        main_col = main_col.child(kill_detection_banner(s, p, light_angle));
    }

    // Scrollable main content viewport (scroll velocity glides the specular light vector)
    let tab_body = match s.tab {
        Tab::Spend => ledger::ledger_view(s, p, light_angle),
        Tab::Inbox => inbox::inbox_view(s, p, light_angle),
        Tab::Friends => friends::friends_view(s, p, light_angle),
        Tab::Settings => settings::settings_view(s, p, light_angle),
    };

    let light_for_scroll = s.light_dir.clone();
    let scroll_area = col()
        .key(format!("tab-scroll-{:?}", s.tab))
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(16.0)
        .pt(6.0)
        .pb(20.0)
        .gap(14.0)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(16.0)
        .on_scroll_offset(move |pos| {
            let y = pos.offset[1];
            let angle = -1.12 + (y * 0.0045).sin() * 0.62;
            light_for_scroll.set([angle.cos(), angle.sin()]);
        })
        .child(tab_body);

    main_col = main_col.child(scroll_area);
    main_col = main_col.child(bottom_nav_bar(s, p, light_angle));

    root = root.child(main_col);

    // Floating modal sheets
    if s.split_modal.is_some() {
        root = root.child(split_modal::split_modal_overlay(s, p, light_angle, bottom_inset));
    }
    if s.link_repayment_modal.is_some() {
        root = root.child(friends::link_repayment_overlay(s, p, light_angle, bottom_inset));
    }
    if s.manual_tx_modal.is_some() {
        root = root.child(ledger::manual_tx_overlay(s, p, light_angle, bottom_inset));
    }
    if s.simulate_modal.is_some() {
        root = root.child(inbox::simulate_modal_overlay(s, p, light_angle, bottom_inset));
    }
    if s.pack_modal.is_some() {
        root = root.child(settings::pack_modal_overlay(s, p, light_angle, bottom_inset));
    }

    if let Some((ref msg, accent)) = s.toast {
        root = root.child(toast_overlay(msg, accent, p, bottom_inset + 64.0, light_angle));
    }

    root
}

pub fn current_light_angle(light_dir: &Live<[f32; 2]>) -> f32 {
    let d = light_dir.get();
    d[1].atan2(d[0]) + std::f32::consts::FRAC_PI_2
}

fn top_header(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let title = match s.tab {
        Tab::Spend => "SILVER",
        Tab::Inbox => "INBOX",
        Tab::Friends => "FRIENDS",
        Tab::Settings => "SETTINGS",
    };

    let theme_label = match s.theme {
        ThemeMode::Dark => "Light",
        ThemeMode::Light => "Dark",
    };

    let theme_btn = etched_pill_button(
        "theme-toggle",
        theme_label,
        p,
        BezelAccent::Silver,
        p.text_secondary,
        light_angle,
    )
    .on_press(|st: &mut AppState| st.toggle_theme());

    let right_action = match s.tab {
        Tab::Spend => Some(
            etched_pill_button(
                "add-tx-btn",
                "+ Log",
                p,
                BezelAccent::SilverBright,
                p.text_primary,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.open_manual_tx_modal()),
        ),
        Tab::Inbox => Some(
            etched_pill_button(
                "simulate-notif-btn",
                "+ Capture",
                p,
                BezelAccent::SilverBright,
                p.text_primary,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.open_simulate_modal()),
        ),
        Tab::Friends => Some(
            etched_pill_button(
                "add-friend-toggle",
                "+ Friend",
                p,
                BezelAccent::Gold,
                p.gold,
                light_angle,
            )
            .on_press(|st: &mut AppState| st.show_add_friend = !st.show_add_friend),
        ),
        Tab::Settings => None,
    };

    let mut actions = row().gap(8.0).center_y().child(theme_btn);
    if let Some(btn) = right_action {
        actions = actions.child(btn);
    }

    row()
        .key("top-header")
        .w_full()
        .px(16.0)
        .pb(10.0)
        .justify_between()
        .center_y()
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    etched_chip(
                        el().size(10.0, 10.0).fill(p.surface),
                        p,
                        BezelAccent::SilverBright,
                        5.0,
                        1.4,
                        light_angle,
                    ),
                )
                .child(text(title).font(fonts::BRAND).color(p.text_primary)),
        )
        .child(actions)
}

fn kill_detection_banner(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let oem = s.host_status.oem_manufacturer.clone();
    let reason = match s.host_status.listener_exit_reason.as_str() {
        "REASON_LOW_MEMORY" => "Low memory",
        "REASON_OTHER" => "System kill",
        "REASON_EXCESSIVE_RESOURCE_USAGE" => "Battery manager",
        "REASON_FREEZER" => "App freezer",
        "" => "System kill",
        other => other,
    };
    let url = s.host_status.dontkillmyapp_url.clone();

    let card = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .fill(p.surface)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    text(format!("Listener paused · {reason}"))
                        .font(fonts::CARD_TITLE)
                        .color(p.gold)
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                )
                .child(
                    text("Dismiss")
                        .key("dismiss-kill-banner")
                        .font(fonts::CAPTION)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.dismiss_kill_banner()),
                ),
        )
        .child(
            text(format!(
                "{oem} stopped Silver's :listener process. Follow the battery checklist or enable silent keep-alive."
            ))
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
                        "kill-banner-fix",
                        "OEM Checklist",
                        p,
                        BezelAccent::Gold,
                        p.gold,
                        light_angle,
                    )
                    .on_press(move |st: &mut AppState, tx: &mut Tx| {
                        st.tab = Tab::Settings;
                        st.show_oem_guide = true;
                        let _ = tx.open_url(&url);
                    }),
                )
                .child(
                    etched_pill_button(
                        "kill-banner-keepalive",
                        "Enable Keep-Alive",
                        p,
                        BezelAccent::Silver,
                        p.text_primary,
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| {
                        if !st.host_status.keep_alive_enabled {
                            st.toggle_keep_alive();
                        }
                        st.dismiss_kill_banner();
                    }),
                ),
        );

    el().px(16.0).pb(8.0).child(etched_bezel(
        card,
        p,
        BezelAccent::Gold,
        14.0,
        1.25,
        &s.light_dir,
        0.2,
    ))
}

fn bottom_nav_bar(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let inbox_count = s.actionable_inbox_count();
    let owed_minor = s.summary.total_owed_to_you_minor;

    let tabs = [
        (Tab::Spend, "tab-spend", "Spend", None, BezelAccent::SilverBright),
        (
            Tab::Inbox,
            "tab-inbox",
            "Inbox",
            (inbox_count > 0).then(|| inbox_count.to_string()),
            BezelAccent::SilverBright,
        ),
        (
            Tab::Friends,
            "tab-friends",
            "Friends",
            (owed_minor > 0).then(|| "•".to_string()),
            BezelAccent::Gold,
        ),
        (Tab::Settings, "tab-settings", "Settings", None, BezelAccent::SilverBright),
    ];

    let mut bar_row = row().w_full().gap(6.0).px(12.0).py(8.0);
    for (tab, key, label, badge, active_accent) in tabs {
        let active = s.tab == tab;
        let label_color = if active {
            if tab == Tab::Friends && owed_minor > 0 {
                p.gold
            } else {
                p.text_primary
            }
        } else {
            p.text_muted
        };

        let mut inner = row().center().gap(5.0).child(
            text(label)
                .font(fonts::TAB)
                .color(label_color),
        );
        if let Some(b) = badge {
            let badge_color = if tab == Tab::Friends { p.gold } else { p.text_primary };
            inner = inner.child(
                text(b)
                    .font(fonts::AMOUNT_SM)
                    .color(badge_color),
            );
        }

        let item_base = el()
            .key(key)
            .grow(1.0)
            .h(38.0)
            .center()
            .fill(p.surface)
            .press(p.surface_pressed)
            .press_scale(0.97)
            .motion(Spring::new(0.22, 0.85))
            .on_press(move |st: &mut AppState| {
                st.tab = tab;
                st.toast = None;
            })
            .child(inner);

        let item = if active {
            etched_chip(item_base, p, active_accent, 11.0, 1.35, light_angle)
        } else {
            item_base.radius(11.0)
        };
        bar_row = bar_row.child(item);
    }

    let container = el()
        .key("bottom-nav")
        .w_full()
        .fill(p.nav_bg)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.subtle_rim)
        .child(bar_row);

    container
}

fn toast_overlay(
    msg: &str,
    accent: BezelAccent,
    p: SilverPalette,
    bottom_offset: f32,
    light_angle: f32,
) -> El {
    let text_col = match accent {
        BezelAccent::Gold => p.gold,
        BezelAccent::Verdigris => p.verdigris,
        BezelAccent::Danger => p.danger,
        _ => p.text_primary,
    };
    let pill = etched_chip(
        row()
            .key("toast-pill")
            .px(14.0)
            .py(8.0)
            .gap(10.0)
            .center_y()
            .fill(p.surface)
            .on_press(|st: &mut AppState| st.toast = None)
            .child(
                text(msg.to_string())
                    .font(fonts::CAPTION)
                    .color(text_col)
                    .shrink()
                    .wrap(),
            )
            .child(text("×").font(fonts::CAPTION).color(p.text_muted)),
        p,
        accent,
        999.0,
        1.25,
        light_angle,
    );

    col()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .px(16.0)
        .pb(bottom_offset)
        .child(el().w_full().center().child(pill))
}

// ---------- Shared Silver Etch UI Primitives ----------

pub fn etched_card(
    content: El,
    p: SilverPalette,
    accent: BezelAccent,
    light_dir: &Live<[f32; 2]>,
    pulse: f32,
) -> El {
    etched_bezel(
        content.fill(p.surface),
        p,
        accent,
        16.0,
        1.25,
        light_dir,
        pulse,
    )
}

pub fn etched_pill_button(
    key: impl Into<String>,
    label: impl Into<String>,
    p: SilverPalette,
    accent: BezelAccent,
    fg: Color,
    light_angle: f32,
) -> El {
    let inner = el()
        .key(key.into())
        .px(12.0)
        .h(32.0)
        .center()
        .fill(p.surface)
        .press(p.surface_pressed)
        .press_scale(0.96)
        .child(text(label.into()).font(fonts::BUTTON).color(fg));
    etched_chip(inner, p, accent, 999.0, 1.15, light_angle)
}

pub fn etched_action_button(
    key: impl Into<String>,
    label: impl Into<String>,
    p: SilverPalette,
    accent: BezelAccent,
    fg: Color,
    light_angle: f32,
) -> El {
    let inner = el()
        .key(key.into())
        .w_full()
        .h(42.0)
        .center()
        .fill(p.surface)
        .press(p.surface_pressed)
        .press_scale(0.98)
        .child(text(label.into()).font(fonts::BUTTON).color(fg));
    etched_chip(inner, p, accent, 12.0, 1.35, light_angle)
}

pub fn etched_text_field(
    key: impl Into<String>,
    edit: &TextEdit,
    placeholder: &str,
    style: TextStyle,
    p: SilverPalette,
    light_angle: f32,
    height: f32,
) -> El {
    let field = text_input(edit, style)
        .key(key.into())
        .label(placeholder)
        .w_full()
        .h(height)
        .px(12.0)
        .py(8.0)
        .color(p.text_primary)
        .placeholder(placeholder, p.text_muted)
        .fill(p.surface);
    etched_chip(field, p, BezelAccent::Silver, 10.0, 1.1, light_angle)
}

pub fn section_label(label: &str, p: SilverPalette) -> El {
    text(label.to_uppercase())
        .font(fonts::SECTION_LABEL)
        .color(p.text_muted)
}

pub fn modal_backdrop(
    key: &str,
    p: SilverPalette,
    bottom_inset: f32,
    on_close: fn(&mut AppState),
    card: El,
) -> El {
    col()
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(p.modal_scrim)
        .justify_end()
        .px(12.0)
        .pt(36.0)
        .pb(bottom_inset + 14.0)
        .child(
            el()
                .w_full()
                .grow(1.0)
                .on_press(move |st: &mut AppState| on_close(st)),
        )
        .child(card)
}

pub fn format_timestamp_short(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|utc| {
            let local: DateTime<Local> = utc.with_timezone(&Local);
            local.format("%d %b · %H:%M").to_string()
        })
        .unwrap_or_else(|| "Recent".to_string())
}
