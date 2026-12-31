pub mod builder;
pub mod friends;
pub mod inbox;
pub mod ledger;
pub mod settings;
pub mod split_modal;

use chrono::{DateTime, Local};
use rune::{
    col, el, icon, row, text, text_input, Color, Cx, Drag, El, Haptic, Icon, Live, Phase,
    ScrollSpec, TextEdit, TextStyle, Tx,
};
use silver_core::number::format_amount_minor;

use crate::icons;
use crate::motion;
use crate::shader::{edge_bezel, flat_surface, hero_bezel};
use crate::state::{AppState, Tab};
use crate::theme::{fonts, radii, space, BezelAccent, SilverPalette};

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
            .pt(top + 8.0)
            .pr(right + space::SCREEN_X)
            .pb(bottom_inset + 14.0)
            .pl(left + space::SCREEN_X)
            .child(builder::builder_view(s, p, light_angle));
        root = root.child(builder_el);
        if let Some((ref msg, accent)) = s.toast {
            root = root.child(toast_overlay(msg, accent, p, top + 56.0));
        }
        return root;
    }

    // Main 4-tab mobile shell
    let mut main_col = col()
        .key("main-shell")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left);

    // Collapsing large-title header (large 28pt -> compact 17pt frosted bar on scroll)
    main_col = main_col.child(top_header(s, p));

    // Pinned Amber warning banner when Android `:listener` was killed by OEM battery manager
    if s.host_status.listener_killed {
        main_col = main_col.child(kill_detection_banner(s, p));
    }

    // Scrollable main content viewport (instant native tab switching)
    let tab_body = match s.tab {
        Tab::Spend => ledger::ledger_view(s, p, light_angle),
        Tab::Inbox => inbox::inbox_view(s, p, light_angle),
        Tab::Friends => friends::friends_view(s, p, light_angle),
        Tab::Settings => settings::settings_view(s, p, light_angle),
    };

    let tab_pane = col()
        .key(format!("tab-pane-{:?}", s.tab))
        .w_full()
        .gap(space::SECTION_GAP)
        .child(tab_body);

    let scroll_area = col()
        .key(format!("tab-scroll-{:?}", s.tab))
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(space::SCREEN_X)
        .pt(4.0)
        .pb(28.0)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(18.0)
        .on_scroll_offset_state(|st: &mut AppState, pos, tx: &mut Tx| {
            let y = pos.offset[1];
            st.update_light_from_scroll(y);
            let want_compact = y > 32.0;
            if st.header_compact != want_compact {
                st.header_compact = want_compact;
            } else {
                tx.live_only();
            }
        })
        .child(tab_pane);

    main_col = main_col.child(scroll_area);
    main_col = main_col.child(bottom_nav_bar(s, p, light_angle));

    root = root.child(main_col);

    // True full-width bottom sheets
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

    // Top-anchored toast banner (drops below header so it never competes with bottom nav)
    if let Some((ref msg, accent)) = s.toast {
        root = root.child(toast_overlay(msg, accent, p, top + 62.0));
    }

    root
}

pub fn current_light_angle(light_dir: &Live<[f32; 2]>) -> f32 {
    let d = light_dir.get();
    d[1].atan2(d[0]) + std::f32::consts::FRAC_PI_2
}

// ---------- Collapsing Header, Amber Listener Banner, Bottom Nav, Top Toast ----------

fn top_header(s: &AppState, p: SilverPalette) -> El {
    let compact = s.header_compact;
    let title_style = if compact {
        fonts::COMPACT_TITLE
    } else {
        fonts::LARGE_TITLE
    };

    let right_action = match s.tab {
        Tab::Spend => Some(
            icon_button("add-tx-btn", &icons::PLUS, "Log transaction", p)
                .on_press(|st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    st.open_manual_tx_modal();
                }),
        ),
        Tab::Inbox => Some(
            icon_button("simulate-notif-btn", &icons::PLUS, "Simulate alert", p)
                .on_press(|st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    st.open_simulate_modal();
                }),
        ),
        Tab::Friends => Some(
            icon_button("add-friend-toggle", &icons::PLUS, "Add friend", p)
                .on_press(|st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    st.show_add_friend = !st.show_add_friend;
                }),
        ),
        Tab::Settings => None,
    };

    let mut header = row()
        .key("top-header")
        .w_full()
        .px(space::SCREEN_X)
        .pt(if compact { 10.0 } else { 14.0 })
        .pb(if compact { 10.0 } else { 12.0 })
        .justify_between()
        .center_y()
        .child(
            text(s.tab.title())
                .font(title_style)
                .color(p.text_primary)
                .text_color_motion(motion::color_fade()),
        );

    if let Some(btn) = right_action {
        header = header.child(btn);
    }

    if compact {
        header
            .fill(p.header_bg)
            .backdrop_blur(14.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], p.divider)
            .box_shadow(p.header_stuck_shadow())
    } else {
        header.fill(p.canvas)
    }
}

fn kill_detection_banner(s: &AppState, p: SilverPalette) -> El {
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

    let banner = row()
        .key("kill-banner")
        .w_full()
        .fill(p.amber_tint)
        .radius(radii::INNER)
        .clip_rounded(radii::INNER)
        .border(1.0, p.amber.alpha(0.28))
        .child(
            el().w(3.5)
                .h_full()
                .fill(p.amber)
                .corners([radii::INNER, 0.0, 0.0, radii::INNER]),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .px(14.0)
                .py(12.0)
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(8.0)
                        .child(
                            row()
                                .gap(7.0)
                                .center_y()
                                .grow(1.0)
                                .shrink()
                                .child(icon(&icons::ALERT, 16.0).color(p.amber))
                                .child(
                                    text(format!("Listener paused · {reason}"))
                                        .font(fonts::CARD_TITLE)
                                        .color(p.amber)
                                        .shrink()
                                        .wrap(),
                                ),
                        )
                        .child(
                            el().key("dismiss-kill-banner")
                                .size(26.0, 26.0)
                                .center()
                                .radius(radii::PILL)
                                .press(p.surface_pressed)
                                .on_press(|st: &mut AppState| st.dismiss_kill_banner())
                                .child(icon(&icons::CLOSE, 14.0).color(p.text_secondary)),
                        ),
                )
                .child(
                    text(format!(
                        "{oem} stopped Silver's :listener process. Check the battery guide or enable silent keep-alive."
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
                            tonal_button(
                                "kill-banner-fix",
                                "OEM Checklist",
                                p,
                                Some(BezelAccent::Amber),
                            )
                            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                                st.tab = Tab::Settings;
                                st.show_oem_guide = true;
                                let _ = tx.open_url(&url);
                            }),
                        )
                        .child(
                            tonal_button("kill-banner-keepalive", "Enable Keep-Alive", p, None)
                                .on_press(|st: &mut AppState| {
                                    if !st.host_status.keep_alive_enabled {
                                        st.toggle_keep_alive();
                                    }
                                    st.dismiss_kill_banner();
                                }),
                        ),
                ),
        );

    el().px(space::SCREEN_X).pb(10.0).child(banner)
}

fn bottom_nav_bar(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let inbox_count = s.actionable_inbox_count();
    let owed_minor = s.summary.total_owed_to_you_minor;

    let tabs: [(Tab, &str, &str, &Icon, Option<String>, bool); 4] = [
        (Tab::Spend, "tab-spend", "Spend", &icons::NAV_SPEND, None, false),
        (
            Tab::Inbox,
            "tab-inbox",
            "Inbox",
            &icons::NAV_INBOX,
            (inbox_count > 0).then(|| inbox_count.to_string()),
            false,
        ),
        (
            Tab::Friends,
            "tab-friends",
            "Friends",
            &icons::NAV_FRIENDS,
            None,
            owed_minor > 0,
        ),
        (Tab::Settings, "tab-settings", "Settings", &icons::NAV_SETTINGS, None, false),
    ];

    let mut bg_row = row()
        .key("bottom-nav-bg")
        .absolute(0.0, 0.0)
        .w_full()
        .h(64.0)
        .px(12.0)
        .py(6.0)
        .gap(4.0)
        .center_y();
    let mut fg_row = row()
        .key("bottom-nav-fg")
        .w_full()
        .h(64.0)
        .px(12.0)
        .py(6.0)
        .gap(4.0)
        .center_y();

    for (tab, key, label, ic, count_badge, gold_dot) in tabs {
        let active = s.tab == tab;
        let tab_idx = tab.index();
        let fg = if active {
            if tab == Tab::Friends && owed_minor > 0 {
                p.gold
            } else {
                p.text_primary
            }
        } else {
            p.text_muted
        };

        // Background slot holds the sliding matched-geometry pill so it ALWAYS paints behind all 4 tab icons
        let mut bg_slot = el().key(format!("nav-slot-{tab_idx}")).grow(1.0).h(50.0);
        if active {
            let (accent, pill_fill) = if tab == Tab::Friends && owed_minor > 0 {
                (BezelAccent::Gold, p.gold_tint)
            } else {
                (BezelAccent::Silver, p.silver_tint)
            };
            let indicator = edge_bezel(
                el().key(format!("nav-pill-{tab_idx}"))
                    .matched("nav-active-pill")
                    .matched_in_place()
                    .matched_motion(motion::SLIDE)
                    .w_full()
                    .h_full()
                    .fill(pill_fill),
                p,
                accent,
                radii::INNER,
                1.0,
                light_angle,
            );
            bg_slot = bg_slot.child(indicator);
        }
        bg_row = bg_row.child(bg_slot);

        let mut icon_slot = el().size(28.0, 22.0).center().child(icon(ic, 20.0).color(fg));
        if let Some(count) = count_badge {
            icon_slot = icon_slot.child(
                el().absolute(16.0, -3.0)
                    .min_w(15.0)
                    .h(15.0)
                    .px(4.0)
                    .center()
                    .radius(radii::PILL)
                    .fill(p.cta_bg)
                    .child(text(count).font(fonts::MICRO).color(p.cta_fg)),
            );
        } else if gold_dot {
            icon_slot = icon_slot.child(
                el().absolute(19.0, -1.0)
                    .size(6.5, 6.5)
                    .radius(radii::PILL)
                    .fill(p.gold),
            );
        }

        let item = el()
            .key(key)
            .grow(1.0)
            .h(50.0)
            .center()
            .press_scale(0.97)
            .press_motion(motion::press(), motion::press())
            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                st.switch_tab(tab, tx);
            })
            .child(
                col()
                    .center()
                    .gap(3.0)
                    .child(icon_slot)
                    .child(text(label).font(fonts::TAB).color(fg)),
            );

        fg_row = fg_row.child(item);
    }

    el().key("bottom-nav")
        .w_full()
        .fill(p.nav_bg)
        .backdrop_blur(18.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .child(el().w_full().child(bg_row).child(fg_row))
}

fn toast_overlay(msg: &str, accent: BezelAccent, p: SilverPalette, top_offset: f32) -> El {
    let accent_col = p.accent_color(accent);
    let ic = match accent {
        BezelAccent::Verdigris => &icons::CHECK,
        BezelAccent::Amber | BezelAccent::Danger => &icons::ALERT,
        _ => &icons::INFO,
    };

    let pill = row()
        .key("toast-pill")
        .w_full()
        .max_w(350.0)
        .fill(p.surface_2)
        .radius(radii::INNER)
        .clip_rounded(radii::INNER)
        .border(1.0, p.border_subtle)
        .box_shadow(p.header_stuck_shadow())
        .transition(motion::toast_transition())
        .on_press(|st: &mut AppState| st.dismiss_toast())
        .on_drag(|st: &mut AppState, drag: &mut Drag, _tx: &mut Tx| {
            if matches!(drag.phase, Phase::Move | Phase::Up) && drag.dy < -24.0 {
                st.dismiss_toast();
            }
        })
        .child(
            el().w(3.5)
                .h_full()
                .fill(accent_col)
                .corners([radii::INNER, 0.0, 0.0, radii::INNER]),
        )
        .child(
            row()
                .grow(1.0)
                .shrink()
                .px(12.0)
                .py(10.0)
                .gap(9.0)
                .center_y()
                .child(icon(ic, 15.0).color(accent_col))
                .child(
                    text(msg.to_string())
                        .font(fonts::CAPTION)
                        .color(p.text_primary)
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                )
                .child(icon(&icons::CLOSE, 13.0).color(p.text_muted)),
        );

    col()
        .absolute(0.0, top_offset)
        .w_full()
        .px(space::SCREEN_X)
        .center()
        .child(pill)
}

// ---------- Shared Silver Instrument UI Primitives & Real Controls ----------

/// **Tier 1 (Hero):** Flagship liquid-silver SDF card. Use once per screen.
pub fn hero_card(
    content: El,
    p: SilverPalette,
    accent: BezelAccent,
    light_dir: &Live<[f32; 2]>,
    pulse: &Live<f32>,
) -> El {
    hero_bezel(
        content.fill(p.surface_1),
        p,
        accent,
        radii::CARD,
        light_dir,
        pulse,
    )
}

/// **Tier 3 (Flat):** Layered elevation group surface (no heavy metallic outline).
pub fn flat_card(content: El, p: SilverPalette) -> El {
    flat_surface(content, p)
}

/// Primary solid CTA button: solid silver fill (`#E8ECF2` dark / `#15171B` light) + subtle edge rim.
pub fn primary_cta_button(
    key: impl Into<String>,
    label: impl Into<String>,
    p: SilverPalette,
    light_angle: f32,
) -> El {
    let inner = el()
        .key(key.into())
        .w_full()
        .h(46.0)
        .center()
        .fill(p.cta_bg)
        .press(p.cta_bg_pressed)
        .press_scale(0.98)
        .press_motion(motion::press(), motion::press())
        .child(text(label.into()).font(fonts::BUTTON).color(p.cta_fg));
    edge_bezel(inner, p, BezelAccent::SilverBright, radii::INNER, 1.0, light_angle)
}

/// Tonal secondary button: filled `surface_3` (or soft semantic tint), zero stroke!
pub fn tonal_button(
    key: impl Into<String>,
    label: impl Into<String>,
    p: SilverPalette,
    tint: Option<BezelAccent>,
) -> El {
    let (bg, fg) = match tint {
        Some(acc) => (p.accent_tint(acc), p.accent_color(acc)),
        None => (p.surface_3, p.text_primary),
    };
    el().key(key.into())
        .px(14.0)
        .h(36.0)
        .center()
        .radius(radii::CONTROL)
        .fill(bg)
        .press(p.surface_pressed)
        .press_scale(0.98)
        .press_motion(motion::press(), motion::press())
        .child(text(label.into()).font(fonts::BUTTON).color(fg))
}

/// Compact inline pill (used for Split on transaction rows and Paid on friend splits).
pub fn inline_pill(
    key: impl Into<String>,
    label: impl Into<String>,
    p: SilverPalette,
    accent: Option<BezelAccent>,
) -> El {
    let (bg, fg, border_col) = match accent {
        Some(acc) => (p.accent_tint(acc), p.accent_color(acc), p.accent_color(acc).alpha(0.32)),
        None => (p.surface_3, p.text_secondary, p.border_subtle),
    };
    el().key(key.into())
        .px(10.0)
        .h(26.0)
        .center()
        .radius(radii::PILL)
        .fill(bg)
        .border(1.0, border_col)
        .press(p.surface_pressed)
        .press_scale(0.97)
        .press_motion(motion::press(), motion::press())
        .child(text(label.into()).font(fonts::MICRO).color(fg))
}

/// 36x36 circular icon button for header actions and sheet close buttons.
pub fn icon_button(
    key: impl Into<String>,
    ic: &'static Icon,
    a11y_label: &str,
    p: SilverPalette,
) -> El {
    el().key(key.into())
        .label(a11y_label)
        .size(36.0, 36.0)
        .center()
        .radius(radii::PILL)
        .fill(p.surface_3)
        .press(p.surface_pressed)
        .press_scale(0.96)
        .press_motion(motion::press(), motion::press())
        .child(icon(ic, 17.0).color(p.text_primary))
}

/// Real animated toggle switch (44x26 track + sliding 20x20 thumb).
pub fn silver_switch(key: impl Into<String>, checked: bool, p: SilverPalette) -> El {
    let track_bg = if checked { p.verdigris } else { p.surface_3 };
    let thumb_x = if checked { 20.0 } else { 2.0 };
    let thumb_col = if checked {
        Color::srgb(0xFFFFFF)
    } else {
        p.text_secondary
    };

    el().key(key.into())
        .size(44.0, 26.0)
        .radius(radii::PILL)
        .fill(track_bg)
        .border(1.0, if checked { p.verdigris } else { p.border_subtle })
        .child(
            el().absolute(0.0, 2.0)
                .size(20.0, 20.0)
                .radius(radii::PILL)
                .fill(thumb_col)
                .offset(thumb_x, 0.0)
                .offset_motion(motion::SLIDE),
        )
}

/// Real crisp checkbox (22x22 rounded square with SVG check icon — instant, no bounce).
pub fn silver_checkbox(checked: bool, accent: BezelAccent, p: SilverPalette) -> El {
    let accent_col = p.accent_color(accent);
    let mut box_el = el()
        .size(22.0, 22.0)
        .center()
        .radius(7.0)
        .fill(if checked { accent_col } else { Color::TRANSPARENT })
        .border(
            1.5,
            if checked { accent_col } else { p.text_muted.alpha(0.55) },
        );
    if checked {
        box_el = box_el.child(icon(&icons::CHECK, 13.0).color(Color::srgb(0x090A0C)));
    }
    box_el
}

/// Real segmented control with a shared track and critically-damped sliding thumb.
pub fn segmented_control<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: &[(T, &str, String)],
    active: T,
    p: SilverPalette,
    on_select: fn(&mut AppState, T, &mut Tx),
) -> El {
    let thumb_id = format!("seg-thumb-{id}");
    let mut bg_row = row()
        .key(format!("seg-bg-{id}"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(3.0)
        .gap(2.0);
    let mut fg_row = row()
        .key(format!("seg-fg-{id}"))
        .w_full()
        .h_full()
        .padding(3.0)
        .gap(2.0);

    for (idx, (val, key, label)) in options.iter().enumerate() {
        let val = *val;
        let is_active = active == val;

        let mut bg_slot = el().key(format!("seg-slot-{id}-{idx}")).grow(1.0).h_full();
        if is_active {
            bg_slot = bg_slot.child(
                el().key(format!("seg-pill-{id}-{idx}"))
                    .matched(thumb_id.clone())
                    .matched_in_place()
                    .matched_motion(motion::SLIDE)
                    .w_full()
                    .h_full()
                    .radius(radii::CONTROL)
                    .fill(p.surface_3)
                    .border(1.0, p.border_subtle),
            );
        }
        bg_row = bg_row.child(bg_slot);

        let btn = el()
            .key(*key)
            .grow(1.0)
            .h_full()
            .center()
            .radius(radii::CONTROL)
            .on_press(move |st: &mut AppState, tx: &mut Tx| on_select(st, val, tx))
            .child(
                text(label.clone())
                    .font(fonts::BUTTON)
                    .color(if is_active {
                        p.text_primary
                    } else {
                        p.text_secondary
                    }),
            );
        fg_row = fg_row.child(btn);
    }

    el().key(format!("seg-track-{id}"))
        .w_full()
        .h(38.0)
        .radius(radii::CONTROL + 2.0)
        .fill(p.surface_2)
        .border(1.0, p.border_subtle)
        .child(bg_row)
        .child(fg_row)
}

/// Clean filled text field (no metallic rim noise).
pub fn flat_text_field(
    key: impl Into<String>,
    edit: &TextEdit,
    placeholder: &str,
    style: TextStyle,
    p: SilverPalette,
    height: f32,
) -> El {
    text_input(edit, style)
        .key(key.into())
        .label(placeholder)
        .w_full()
        .h(height)
        .px(12.0)
        .py(8.0)
        .radius(radii::CONTROL)
        .color(p.text_primary)
        .placeholder(placeholder, p.text_muted)
        .fill(p.surface_3)
        .border(1.0, p.border_subtle)
}

/// Circular 36px monogram avatar with soft tinted surface.
pub fn avatar_circle(name: &str, bg: Color, fg: Color, size: f32) -> El {
    let initials = initials_from_name(name);
    el().size(size, size)
        .center()
        .radius(radii::PILL)
        .fill(bg)
        .child(text(initials).font(fonts::BUTTON).color(fg))
}

pub fn section_label(label: &str, p: SilverPalette) -> El {
    text(label.to_uppercase())
        .font(fonts::SECTION_LABEL)
        .color(p.text_muted)
}

/// True full-width bottom sheet with grabber, drag-to-dismiss, scrim fade, and Hero top edge.
pub fn bottom_sheet(
    key: &str,
    title: impl Into<String>,
    subtitle: Option<String>,
    close_key: &str,
    p: SilverPalette,
    bottom_inset: f32,
    drag_y: f32,
    on_close: fn(&mut AppState),
    body: El,
) -> El {
    let mut header_left = col().grow(1.0).shrink().gap(2.0).child(
        text(title.into())
            .font(fonts::SHEET_TITLE)
            .color(p.text_primary),
    );
    if let Some(sub) = subtitle {
        header_left = header_left.child(
            text(sub)
                .font(fonts::CAPTION)
                .color(p.text_secondary)
                .wrap(),
        );
    }

    let grabber = el()
        .w_full()
        .h(22.0)
        .center()
        .on_drag(move |st: &mut AppState, drag: &mut Drag, tx: &mut Tx| match drag.phase {
            Phase::Down | Phase::Move => {
                st.sheet_drag_y = drag.dy.max(0.0);
            }
            Phase::Up => {
                let should_dismiss = drag.dy > 96.0 || (drag.h > 0.0 && drag.dy > drag.h * 0.28);
                st.sheet_drag_y = 0.0;
                if should_dismiss {
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    on_close(st);
                }
            }
        })
        .child(
            el().w(38.0)
                .h(4.0)
                .radius(radii::PILL)
                .fill(p.text_muted.alpha(0.42)),
        );

    let sheet_box = col()
        .key(format!("{key}-sheet"))
        .w_full()
        .fill(p.surface_2)
        .corners([radii::SHEET_TOP, radii::SHEET_TOP, 0.0, 0.0])
        .border_sides([1.2, 0.0, 0.0, 0.0], p.silver_rim_hi.alpha(0.45))
        .box_shadow(p.sheet_shadow())
        .px(space::SCREEN_X)
        .pt(6.0)
        .pb(bottom_inset + 20.0)
        .gap(14.0)
        .offset(0.0, drag_y)
        .offset_motion(motion::SHEET)
        .transition(motion::sheet_transition())
        .child(grabber)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(12.0)
                .child(header_left)
                .child(
                    icon_button(close_key, &icons::CLOSE, "Close", p).on_press(
                        move |st: &mut AppState, tx: &mut Tx| {
                            st.sheet_drag_y = 0.0;
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                            on_close(st);
                        },
                    ),
                ),
        )
        .child(body);

    col()
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(p.modal_scrim)
        .justify_end()
        .transition(motion::scrim_transition())
        .child(
            el().w_full()
                .grow(1.0)
                .on_press(move |st: &mut AppState| {
                    st.sheet_drag_y = 0.0;
                    on_close(st);
                }),
        )
        .child(sheet_box)
}

// ---------- Formatting & Parsing Helpers ----------

/// Splits a formatted currency string into `(currency_prefix, digits)` for baseline-aligned
/// hero display (e.g. `("Rp", "479.000")`, `("$", "42.50")`).
pub fn format_currency_parts(amount_minor: i64, currency: &str) -> (String, String) {
    let full = format_amount_minor(amount_minor, currency);
    if let Some((prefix, rest)) = full.split_once(' ') {
        return (prefix.to_string(), rest.to_string());
    }
    let idx = full
        .find(|c: char| c.is_ascii_digit() || c == '-')
        .unwrap_or(0);
    if idx > 0 {
        (full[..idx].trim().to_string(), full[idx..].to_string())
    } else {
        (currency.to_uppercase(), full)
    }
}

/// Extracts a concise merchant/title from noisy raw banking notifications
/// (e.g. `"Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291"` -> `"Kopi Kenangan"`).
pub fn extract_merchant_title(notes: &str) -> String {
    let trimmed = notes.trim();
    if trimmed.is_empty() {
        return "Transaction".to_string();
    }

    // Indonesian / Malaysian bank/e-wallet pattern: "... di <Merchant> berhasil/sukses/Ref..."
    for marker in [" di ", " at ", " ke ", " to ", " dari ", " from "] {
        if let Some(pos) = trimmed.to_ascii_lowercase().find(marker) {
            let after = &trimmed[pos + marker.len()..];
            let mut candidate = after.trim();
            for stop in [" berhasil", " sukses", " gagal", ". Ref", " Ref:", " (", " - "] {
                if let Some(end) = candidate.to_ascii_lowercase().find(&stop.to_ascii_lowercase()) {
                    candidate = candidate[..end].trim();
                }
            }
            candidate = candidate.trim_end_matches(|c: char| c == '.' || c == ',' || c == '!');
            if !candidate.is_empty() && candidate.len() <= 48 {
                // Keep "From Budi" context for incoming transfers
                if marker == " dari " || marker == " from " {
                    return format!("From {candidate}");
                }
                return candidate.to_string();
            }
        }
    }

    trimmed.to_string()
}

pub fn initials_from_name(name: &str) -> String {
    let mut parts = name.split_whitespace().filter(|w| !w.is_empty());
    let first = parts.next().and_then(|w| w.chars().next());
    let second = parts.next().and_then(|w| w.chars().next());
    match (first, second) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_string(),
    }
}

pub fn format_timestamp_short(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|utc| {
            let local: DateTime<Local> = utc.with_timezone(&Local);
            local.format("%d %b · %H:%M").to_string()
        })
        .unwrap_or_else(|| "Recent".to_string())
}

pub fn format_time_only(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|utc| {
            let local: DateTime<Local> = utc.with_timezone(&Local);
            local.format("%H:%M").to_string()
        })
        .unwrap_or_default()
}

pub fn format_date_group(ms: i64) -> String {
    let Some(utc) = DateTime::from_timestamp_millis(ms) else {
        return "Recent".to_string();
    };
    let local: DateTime<Local> = utc.with_timezone(&Local);
    let today = Local::now().date_naive();
    let date = local.date_naive();
    if date == today {
        "Today".to_string()
    } else if date + chrono::Duration::days(1) == today {
        "Yesterday".to_string()
    } else {
        local.format("%d %b").to_string()
    }
}
