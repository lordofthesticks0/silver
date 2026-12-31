use std::collections::BTreeSet;
use std::f32::consts::PI;

use rune::{col, el, icon, row, text, El, Haptic, Tx};
use silver_core::model::{RuleSource, RuleType};

use crate::icons;
use crate::motion;
use crate::shader::edge_bezel;
use crate::state::AppState;
use crate::theme::{fonts, hex, radii, space, BezelAccent, SilverPalette, ThemeMode};
use crate::views::{
    bottom_sheet, flat_card, flat_text_field, icon_button, primary_cta_button, section_label,
    silver_switch, tonal_button,
};

pub fn settings_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let mut content = col().w_full().gap(space::SECTION_GAP);

    // 1. Appearance, Tilt Sheen & Currency (Grouped flat card with tactile theme preview tiles)
    let theme_tiles = row()
        .w_full()
        .gap(10.0)
        .child(theme_preview_tile(
            "theme-dark-btn",
            "Silver Etch",
            "Pitch Black OLED",
            s.theme == ThemeMode::Dark,
            true,
            p,
            light_angle,
        ))
        .child(theme_preview_tile(
            "theme-light-btn",
            "Warm Alabaster",
            "Brushed Gunmetal",
            s.theme == ThemeMode::Light,
            false,
            p,
            light_angle,
        ));

    let tilt_caption = if s.host_status.tilt_available {
        "Tilting your phone sweeps light across the hero bezel"
    } else {
        "Uses device tilt on Android · scroll sheen on desktop"
    };

    let tilt_row = row()
        .w_full()
        .pt(12.0)
        .justify_between()
        .center_y()
        .gap(12.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(
                    text("Tilt-reactive metal sheen")
                        .font(fonts::BODY)
                        .color(p.text_primary),
                )
                .child(
                    text(tilt_caption)
                        .font(fonts::CAPTION)
                        .color(p.text_muted)
                        .wrap(),
                ),
        )
        .child(
            silver_switch("tilt-light-toggle", s.tilt_light_enabled, p)
                .on_press(|st: &mut AppState, tx: &mut Tx| st.toggle_tilt_light(tx)),
        );

    let mut cur_row = row().w_full().gap(6.0);
    for cur in ["IDR", "USD", "SGD", "EUR", "MYR"] {
        let active = s.active_currency == cur;
        cur_row = cur_row.child(
            el().key(format!("default-cur-{cur}"))
                .grow(1.0)
                .h(32.0)
                .center()
                .radius(radii::CONTROL)
                .fill(if active { p.cta_bg } else { p.surface_2 })
                .press(p.surface_pressed)
                .press_scale(0.96)
                .press_motion(motion::SNAP, motion::SNAP)
                .on_press(move |st: &mut AppState, tx: &mut Tx| {
                    tx.haptic(Haptic::Selection);
                    st.active_currency = cur.to_string();
                    let _ = st.db.set_setting("default_currency", cur);
                    st.refresh_all();
                })
                .child(
                    text(cur)
                        .font(fonts::BUTTON)
                        .color(if active { p.cta_fg } else { p.text_secondary }),
                ),
        );
    }

    let appearance_card = col()
        .w_full()
        .padding(space::CARD_PAD)
        .gap(14.0)
        .child(theme_tiles)
        .child(tilt_row)
        .child(
            col()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
                .child(text("Default currency").font(fonts::CAPTION).color(p.text_muted))
                .child(cur_row),
        );

    content = content.child(
        col()
            .w_full()
            .gap(8.0)
            .transition(motion::card_enter())
            .child(section_label("APPEARANCE & DISPLAY", p))
            .child(flat_card(appearance_card, p)),
    );

    // 2. Android Notification Listener (:listener) — grouped rows + real Switch + collapsed stepper
    let access_granted = s.host_status.notification_access_granted;
    let keep_alive = s.host_status.keep_alive_enabled;
    let adb_cmd = s.host_status.adb_fallback_cmd.clone();
    let dontkill_url = s.host_status.dontkillmyapp_url.clone();

    let access_row = row()
        .key("open-notif-access")
        .w_full()
        .px(16.0)
        .py(13.0)
        .justify_between()
        .center_y()
        .gap(10.0)
        .press(p.surface_pressed)
        .on_press(|st: &mut AppState| st.request_android_notification_settings())
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text("Notification Access")
                        .font(fonts::BODY)
                        .color(p.text_primary),
                )
                .child(
                    text("Isolated :listener · zero GPU memory")
                        .font(fonts::CAPTION)
                        .color(p.text_muted)
                        .wrap(),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    el().size(7.0, 7.0)
                        .radius(radii::PILL)
                        .fill(if access_granted { p.verdigris } else { p.amber }),
                )
                .child(
                    text(if access_granted { "Active" } else { "Needed" })
                        .font(fonts::CAPTION)
                        .color(if access_granted { p.verdigris } else { p.amber }),
                )
                .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(p.text_muted)),
        );

    let keep_alive_row = row()
        .w_full()
        .px(16.0)
        .py(13.0)
        .justify_between()
        .center_y()
        .gap(12.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(
                    text("Silent keep-alive notification")
                        .font(fonts::BODY)
                        .color(p.text_primary),
                )
                .child(
                    text("Recommended for Xiaomi, Samsung, Huawei, OPPO")
                        .font(fonts::CAPTION)
                        .color(p.text_muted)
                        .wrap(),
                ),
        )
        .child(
            silver_switch("keep-alive-toggle", keep_alive, p).on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                st.toggle_keep_alive();
            }),
        );

    let sideload_header = row()
        .key("toggle-sideload-guide")
        .w_full()
        .px(16.0)
        .py(13.0)
        .justify_between()
        .center_y()
        .gap(10.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .press(p.surface_pressed)
        .on_press(|st: &mut AppState, tx: &mut Tx| {
            tx.haptic(Haptic::Selection);
            st.show_sideload_guide = !st.show_sideload_guide;
        })
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(
                    text("Sideload & ADB setup guide")
                        .font(fonts::BODY)
                        .color(p.text_primary),
                )
                .child(
                    text("Android 13+/15+ restricted settings & OEM checklist")
                        .font(fonts::CAPTION)
                        .color(p.text_muted),
                ),
        )
        .child(
            icon(&icons::CHEVRON_DOWN, 16.0)
                .color(p.text_muted)
                .rotate(if s.show_sideload_guide { PI } else { 0.0 })
                .rotate_motion(motion::UI),
        );

    let adb_for_copy = adb_cmd.clone();
    let sideload_body = col()
        .w_full()
        .px(16.0)
        .pt(10.0)
        .pb(16.0)
        .gap(10.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .child(stepper_line(
            "1",
            "Tap Notification Access once (Android dims the toggle for sideloaded APKs).",
            p,
        ))
        .child(stepper_line(
            "2",
            "Open App Info → ⋮ menu → Allow restricted settings.",
            p,
        ))
        .child(stepper_line(
            "3",
            "Return to Notification Access and enable Silver.",
            p,
        ))
        .child(
            // Single-line horizontal scrolling code block + copy icon (fixes mid-token wrap bug!)
            row()
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(8.0)
                .center_y()
                .radius(radii::CONTROL)
                .fill(p.surface_2)
                .border(1.0, p.border_subtle)
                .child(
                    el().grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .scroll_x()
                        .child(text(adb_cmd).font(fonts::CODE).color(p.text_secondary)),
                )
                .child(
                    icon_button("copy-adb-btn", &icons::COPY, "Copy ADB command", p)
                        .size(30.0, 30.0)
                        .on_press(move |st: &mut AppState, tx: &mut Tx| {
                            tx.copy(adb_for_copy.clone());
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                            st.set_toast("Copied ADB allow_listener command", BezelAccent::SilverBright);
                        }),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    tonal_button("open-app-info-btn", "Open App Info", p, None)
                        .grow(1.0)
                        .on_press(|st: &mut AppState| st.request_android_app_info()),
                )
                .child(
                    tonal_button(
                        "open-dontkillmyapp",
                        format!("{} Checklist", s.host_status.oem_manufacturer),
                        p,
                        Some(BezelAccent::Amber),
                    )
                    .grow(1.0)
                    .on_press(move |_st: &mut AppState, tx: &mut Tx| {
                        let _ = tx.open_url(&dontkill_url);
                    }),
                ),
        );

    let listener_card = col()
        .w_full()
        .child(access_row)
        .child(keep_alive_row)
        .child(sideload_header)
        .child(
            el().key("sideload-guide-body")
                .w_full()
                .animated_height_auto(s.show_sideload_guide, motion::UI)
                .child(sideload_body),
        );

    content = content.child(
        col()
            .w_full()
            .gap(8.0)
            .transition(motion::card_enter())
            .enter_delay(motion::card_stagger_delay(1))
            .child(section_label("ANDROID LISTENER", p))
            .child(flat_card(listener_card, p)),
    );

    // 3. Watched Apps (grouped flat list with real Switches!)
    let mut watched_list = col().w_full();

    if s.show_add_app {
        let pkg_input = flat_text_field(
            "new-app-pkg",
            &s.new_app_pkg,
            "Package ID (e.g. com.bca)",
            fonts::CODE,
            p,
            40.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_app_pkg);
        let name_input = flat_text_field(
            "new-app-name",
            &s.new_app_name,
            "Display name (e.g. BCA mobile)",
            fonts::BODY,
            p,
            40.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_app_name);
        watched_list = watched_list.child(
            col()
                .w_full()
                .padding(14.0)
                .gap(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], p.divider)
                .child(pkg_input)
                .child(name_input)
                .child(
                    primary_cta_button("save-custom-app", "Watch This App", p, light_angle)
                        .h(40.0)
                        .on_press(|st: &mut AppState| st.add_custom_watched_app()),
                ),
        );
    }

    let mut seen_pkgs = BTreeSet::new();
    let mut row_count = 0usize;
    for app in &s.watched_apps {
        seen_pkgs.insert(app.package_id.clone());
        let pkg = app.package_id.clone();
        let name = app.display_name.clone();
        let enabled = app.enabled;
        let mut r = row()
            .key(format!("watched-app-{pkg}"))
            .w_full()
            .px(16.0)
            .py(12.0)
            .justify_between()
            .center_y()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(2.0)
                    .child(text(name.clone()).font(fonts::BODY).color(p.text_primary))
                    .child(text(pkg.clone()).font(fonts::MICRO).color(p.text_muted)),
            )
            .child(
                silver_switch(format!("toggle-app-{pkg}"), enabled, p).on_press(
                    move |st: &mut AppState, tx: &mut Tx| {
                        tx.haptic(Haptic::Selection);
                        st.toggle_watched_app(&pkg, &name);
                    },
                ),
            );
        if row_count > 0 {
            r = r.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
        }
        row_count += 1;
        watched_list = watched_list.child(r);
    }

    for installed in s.host_status.installed_apps.iter().take(18) {
        if seen_pkgs.contains(&installed.package_id) {
            continue;
        }
        let pkg = installed.package_id.clone();
        let name = installed.display_name.clone();
        let mut r = row()
            .key(format!("installed-app-{pkg}"))
            .w_full()
            .px(16.0)
            .py(12.0)
            .justify_between()
            .center_y()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(2.0)
                    .child(text(name.clone()).font(fonts::BODY).color(p.text_secondary))
                    .child(text(pkg.clone()).font(fonts::MICRO).color(p.text_muted)),
            )
            .child(
                silver_switch(format!("watch-installed-{pkg}"), false, p).on_press(
                    move |st: &mut AppState, tx: &mut Tx| {
                        tx.haptic(Haptic::Selection);
                        st.toggle_watched_app(&pkg, &name);
                    },
                ),
            );
        if row_count > 0 {
            r = r.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
        }
        row_count += 1;
        watched_list = watched_list.child(r);
    }

    content = content.child(
        col()
            .w_full()
            .gap(8.0)
            .transition(motion::card_enter())
            .enter_delay(motion::card_stagger_delay(2))
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(section_label("WATCHED APPS", p))
                    .child(
                        el().key("add-app-toggle")
                            .px(8.0)
                            .py(3.0)
                            .radius(radii::PILL)
                            .press(p.surface_pressed)
                            .on_press(|st: &mut AppState| st.show_add_app = !st.show_add_app)
                            .child(
                                text(if s.show_add_app { "Close" } else { "+ Add" })
                                    .font(fonts::MICRO)
                                    .color(p.text_secondary),
                            ),
                    ),
            )
            .child(flat_card(watched_list, p)),
    );

    // 4. Extraction Rules Manager (grouped flat list, strict semantic type badges)
    let mut rules_list = col().w_full();
    if s.rules.is_empty() {
        rules_list = rules_list.padding(16.0).child(
            text("No rules yet. Open any notification in Inbox to visually highlight Amount and Anchors.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        for (idx, rule) in s.rules.iter().enumerate() {
            let rid = rule.id;
            let pkg_for_export = rule.package_id.clone();
            let provenance = match (rule.source, rule.is_locally_modified) {
                (RuleSource::Community, true) => "Community · Modified",
                (RuleSource::Community, false) => "Community",
                (RuleSource::Local, _) => "Local",
            };
            let type_color = match rule.rule_type {
                RuleType::Income => p.verdigris,
                RuleType::Ignore => p.text_muted,
                RuleType::Expense | RuleType::Transfer => p.text_secondary,
            };

            let mut item = col()
                .key(format!("rule-row-{rid}"))
                .w_full()
                .px(16.0)
                .py(13.0)
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(8.0)
                        .child(
                            text(rule.name.clone())
                                .font(fonts::CARD_TITLE)
                                .color(p.text_primary),
                        )
                        .child(
                            text(rule.rule_type.label().to_uppercase())
                                .font(fonts::MICRO)
                                .color(type_color),
                        ),
                )
                .child(
                    text(format!("{} · {provenance}", s.app_display_name(&rule.package_id)))
                        .font(fonts::CAPTION)
                        .color(p.text_muted),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            tonal_button(format!("edit-rule-{rid}"), "Edit", p, None)
                                .h(30.0)
                                .px(12.0)
                                .on_press(move |st: &mut AppState| {
                                    st.open_builder_for_existing_rule(rid);
                                }),
                        )
                        .child(
                            tonal_button(format!("export-rule-pack-{rid}"), "Export Pack", p, None)
                                .h(30.0)
                                .px(12.0)
                                .on_press(move |st: &mut AppState| {
                                    st.open_export_pack_modal(pkg_for_export.clone());
                                }),
                        )
                        .child(
                            tonal_button(
                                format!("del-rule-{rid}"),
                                "Delete",
                                p,
                                Some(BezelAccent::Danger),
                            )
                            .h(30.0)
                            .px(12.0)
                            .on_press(move |st: &mut AppState| {
                                let _ = st.db.delete_rule(rid);
                                st.refresh_all();
                                st.set_toast("Rule deleted", BezelAccent::Silver);
                            }),
                        ),
                );
            if idx > 0 {
                item = item.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
            }
            rules_list = rules_list.child(item);
        }
    }

    content = content.child(
        col()
            .w_full()
            .gap(8.0)
            .transition(motion::card_enter())
            .enter_delay(motion::card_stagger_delay(3))
            .child(section_label(
                &format!("EXTRACTION RULES · {}", s.rules.len()),
                p,
            ))
            .child(flat_card(rules_list, p)),
    );

    // 5. Local Exports & Tools (grouped iOS/Material action list)
    let mut exports_list = col()
        .w_full()
        .child(
            settings_action_row(
                "export-csv-btn",
                "Export Ledger CSV",
                "Save RFC-4180 CSV locally & copy",
                p,
                true,
            )
            .on_press(|st: &mut AppState, tx: &mut Tx| match st.export_csv_to_disk() {
                Ok((path, csv)) => {
                    tx.copy(csv);
                    tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                    st.set_toast(
                        format!("Saved CSV to {} (copied)", path.display()),
                        BezelAccent::Verdigris,
                    );
                }
                Err(e) => st.set_toast(e, BezelAccent::Danger),
            }),
        )
        .child(
            settings_action_row(
                "import-pack-btn",
                "Import Rule Pack",
                "Privacy-safe JSON v1 rules",
                p,
                false,
            )
            .on_press(|st: &mut AppState| st.open_import_pack_modal()),
        )
        .child(
            settings_action_row(
                "replay-tutorial-btn",
                "Replay 20s Tutorial",
                "Practice visual token extraction",
                p,
                false,
            )
            .on_press(|st: &mut AppState| st.open_tutorial()),
        )
        .child(
            settings_action_row(
                "load-demo-btn",
                "Load Sample Data",
                "Seed Indonesian bank & split demo",
                p,
                false,
            )
            .on_press(|st: &mut AppState| st.load_demo_dataset()),
        );

    if let Some(ref preview) = s.last_csv_export_preview {
        exports_list = exports_list.child(
            el().w_full()
                .px(16.0)
                .py(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
                .child(
                    text(preview.clone())
                        .w_full()
                        .wrap()
                        .font(fonts::CODE)
                        .color(p.text_muted),
                ),
        );
    }

    content = content.child(
        col()
            .w_full()
            .gap(8.0)
            .transition(motion::card_enter())
            .enter_delay(motion::card_stagger_delay(4))
            .child(section_label("LOCAL EXPORTS & PRIVACY", p))
            .child(flat_card(exports_list, p))
            .child(
                text("100% local & private. Zero INTERNET permission in AndroidManifest. Exported Rule Packs strip all personal logs and balances.")
                    .w_full()
                    .wrap()
                    .px(4.0)
                    .font(fonts::CAPTION)
                    .color(p.text_muted),
            ),
    );

    content
}

fn theme_preview_tile(
    key: &'static str,
    title: &'static str,
    subtitle: &'static str,
    active: bool,
    preview_dark: bool,
    p: SilverPalette,
    light_angle: f32,
) -> El {
    let target_mode = if preview_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let (mini_bg, mini_card, mini_bar, mini_rim) = if preview_dark {
        (
            hex(0x000000, 1.0),
            hex(0x0D0F12, 1.0),
            hex(0xE8ECF2, 0.85),
            hex(0xDCE2EC, 0.55),
        )
    } else {
        (
            hex(0xF3F2EE, 1.0),
            hex(0xFFFFFF, 1.0),
            hex(0x16181D, 0.82),
            hex(0x2A2F38, 0.25),
        )
    };

    // Miniature dial preview box
    let preview_swatch = el()
        .w_full()
        .h(52.0)
        .padding(7.0)
        .radius(radii::CONTROL)
        .fill(mini_bg)
        .border(1.0, mini_rim)
        .child(
            col()
                .w_full()
                .h_full()
                .padding(6.0)
                .justify_between()
                .radius(6.0)
                .fill(mini_card)
                .border(1.0, mini_rim)
                .child(el().w(44.0).h(5.0).radius(3.0).fill(mini_bar))
                .child(
                    row()
                        .gap(4.0)
                        .child(el().w(24.0).h(3.0).radius(2.0).fill(mini_bar.alpha(0.45)))
                        .child(el().w(14.0).h(3.0).radius(2.0).fill(hex(0xD8B46C, 0.85))),
                ),
        );

    let tile_inner = col()
        .key(key)
        .grow(1.0)
        .padding(10.0)
        .gap(8.0)
        .fill(if active { p.surface_2 } else { p.surface_1 })
        .press(p.surface_pressed)
        .press_scale(0.97)
        .press_motion(motion::SNAP, motion::SNAP)
        .on_press(move |st: &mut AppState, tx: &mut Tx| st.set_theme(target_mode, tx))
        .child(preview_swatch)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(1.0)
                        .child(text(title).font(fonts::BUTTON).color(p.text_primary))
                        .child(text(subtitle).font(fonts::MICRO).color(p.text_muted)),
                )
                .child(if active {
                    el().size(18.0, 18.0)
                        .center()
                        .radius(radii::PILL)
                        .fill(p.cta_bg)
                        .child(icon(&icons::CHECK, 11.0).color(p.cta_fg))
                } else {
                    el().size(18.0, 18.0)
                        .radius(radii::PILL)
                        .border(1.2, p.border_subtle)
                }),
        );

    if active {
        edge_bezel(
            tile_inner,
            p,
            BezelAccent::SilverBright,
            radii::INNER,
            1.2,
            light_angle,
        )
    } else {
        tile_inner
            .radius(radii::INNER)
            .border(1.0, p.border_subtle)
    }
}

fn stepper_line(num: &str, body: &str, p: SilverPalette) -> El {
    row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            el().size(20.0, 20.0)
                .center()
                .radius(radii::PILL)
                .fill(p.surface_3)
                .child(text(num).font(fonts::MICRO).color(p.text_primary)),
        )
        .child(
            text(body)
                .grow(1.0)
                .shrink()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        )
}

fn settings_action_row(
    key: &'static str,
    title: &'static str,
    subtitle: &'static str,
    p: SilverPalette,
    is_first: bool,
) -> El {
    let mut r = row()
        .key(key)
        .w_full()
        .px(16.0)
        .py(13.0)
        .justify_between()
        .center_y()
        .gap(10.0)
        .press(p.surface_pressed)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(text(title).font(fonts::BODY).color(p.text_primary))
                .child(text(subtitle).font(fonts::CAPTION).color(p.text_muted)),
        )
        .child(icon(&icons::CHEVRON_RIGHT, 15.0).color(p.text_muted));

    if !is_first {
        r = r.border_sides([1.0, 0.0, 0.0, 0.0], p.divider);
    }
    r
}

pub fn pack_modal_overlay(
    s: &AppState,
    p: SilverPalette,
    light_angle: f32,
    bottom_inset: f32,
) -> El {
    let Some(modal) = s.pack_modal.as_ref() else {
        return el();
    };

    let title = if modal.is_import {
        "Import Rule Pack".to_string()
    } else {
        format!("Export Pack · {}", modal.package_id)
    };

    let json_field = flat_text_field(
        "pack-json-input",
        &modal.json_input,
        "{\"schema_version\": 1, ...}",
        fonts::CODE,
        p,
        150.0,
    )
    .on_edit_opt(|st: &mut AppState| st.pack_modal.as_mut().map(|m| &mut m.json_input));

    let mut body = col().w_full().gap(12.0);
    if let Some(ref status) = modal.status_msg {
        body = body.child(
            text(status.clone())
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.verdigris),
        );
    }
    body = body.child(json_field);

    let action_btn = if modal.is_import {
        primary_cta_button("pack-import-confirm", "Validate & Import Pack", p, light_angle)
            .on_press(|st: &mut AppState, tx: &mut Tx| {
                tx.haptic(Haptic::Notify(rune::HapticOutcome::Success));
                st.run_import_pack_from_modal();
            })
    } else {
        let json_to_copy = modal.json_input.text.clone();
        primary_cta_button("pack-copy-json", "Copy Rule Pack JSON", p, light_angle).on_press(
            move |st: &mut AppState, tx: &mut Tx| {
                tx.copy(json_to_copy.clone());
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                st.set_toast("Copied privacy-safe Rule Pack JSON", BezelAccent::Verdigris);
            },
        )
    };
    body = body.child(action_btn);

    bottom_sheet(
        "pack-json-modal",
        title,
        Some("Schema v1 · Personal logs & balances stripped".into()),
        "pack-modal-close",
        p,
        bottom_inset,
        s.sheet_drag_y,
        |st| st.pack_modal = None,
        body,
    )
}
