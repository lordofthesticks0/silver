use std::collections::BTreeSet;

use rune::{col, el, row, text, El, Tx};
use silver_core::model::RuleSource;

use crate::shader::etched_chip;
use crate::state::AppState;
use crate::theme::{fonts, BezelAccent, SilverPalette, ThemeMode};
use crate::views::{
    etched_action_button, etched_card, etched_pill_button, etched_text_field, modal_backdrop,
    section_label,
};

pub fn settings_view(s: &AppState, p: SilverPalette, light_angle: f32) -> El {
    let mut content = col().w_full().gap(14.0);

    // 1. Appearance & Default Currency
    let appearance_card = col()
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .child(section_label("APPEARANCE & CURRENCY", p))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    etched_pill_button(
                        "theme-dark-btn",
                        "Pitch Black · Silver Etch",
                        p,
                        if s.theme == ThemeMode::Dark {
                            BezelAccent::SilverBright
                        } else {
                            BezelAccent::Subtle
                        },
                        if s.theme == ThemeMode::Dark {
                            p.text_primary
                        } else {
                            p.text_secondary
                        },
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| {
                        st.theme = ThemeMode::Dark;
                        let _ = st.db.set_setting("theme_mode", "dark");
                    }),
                )
                .child(
                    etched_pill_button(
                        "theme-light-btn",
                        "Alabaster · Gunmetal",
                        p,
                        if s.theme == ThemeMode::Light {
                            BezelAccent::SilverBright
                        } else {
                            BezelAccent::Subtle
                        },
                        if s.theme == ThemeMode::Light {
                            p.text_primary
                        } else {
                            p.text_secondary
                        },
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| {
                        st.theme = ThemeMode::Light;
                        let _ = st.db.set_setting("theme_mode", "light");
                    }),
                ),
        )
        .child({
            let mut cur_row = row().w_full().gap(6.0);
            for cur in ["IDR", "USD", "SGD", "EUR", "MYR"] {
                let active = s.active_currency == cur;
                cur_row = cur_row.child(
                    etched_pill_button(
                        format!("default-cur-{cur}"),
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
                        st.active_currency = cur.to_string();
                        let _ = st.db.set_setting("default_currency", cur);
                        st.refresh_all();
                    }),
                );
            }
            cur_row
        });
    content = content.child(etched_card(
        appearance_card,
        p,
        BezelAccent::Silver,
        &s.light_dir,
        0.0,
    ));

    // 2. Android Background Survival & Sideloaded APK Permission Flow (M0)
    let access_granted = s.host_status.notification_access_granted;
    let keep_alive = s.host_status.keep_alive_enabled;
    let adb_cmd = s.host_status.adb_fallback_cmd.clone();
    let dontkill_url = s.host_status.dontkillmyapp_url.clone();

    let mut survival = col()
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(section_label("ANDROID LISTENER (:listener)", p))
                .child(
                    text(if access_granted {
                        "ACTIVE"
                    } else {
                        "PERMISSION NEEDED"
                    })
                    .font(fonts::SECTION_LABEL)
                    .color(if access_granted { p.verdigris } else { p.gold }),
                ),
        )
        .child(
            text("Runs in an isolated :listener process with zero Rune/GPU memory so Android keeps capturing selected alerts even after you swipe Silver away.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    col()
                        .grow(1.0)
                        .gap(2.0)
                        .child(
                            text("Keep alive with silent notification")
                                .font(fonts::BODY)
                                .color(p.text_primary),
                        )
                        .child(
                            text("Recommended for Xiaomi, Samsung, Huawei, OPPO")
                                .font(fonts::CAPTION)
                                .color(p.text_muted),
                        ),
                )
                .child(
                    etched_pill_button(
                        "keep-alive-toggle",
                        if keep_alive { "ON" } else { "OFF" },
                        p,
                        if keep_alive {
                            BezelAccent::Verdigris
                        } else {
                            BezelAccent::Subtle
                        },
                        if keep_alive {
                            p.verdigris
                        } else {
                            p.text_secondary
                        },
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| st.toggle_keep_alive()),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    etched_pill_button(
                        "open-notif-access",
                        "Notification Access",
                        p,
                        BezelAccent::SilverBright,
                        p.text_primary,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| st.request_android_notification_settings()),
                )
                .child(
                    etched_pill_button(
                        "toggle-sideload-guide",
                        if s.show_sideload_guide {
                            "Hide Sideload Guide"
                        } else {
                            "Sideload & ADB Guide"
                        },
                        p,
                        BezelAccent::Gold,
                        p.gold,
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| {
                        st.show_sideload_guide = !st.show_sideload_guide;
                    }),
                ),
        );

    if s.show_sideload_guide {
        let adb_for_copy = adb_cmd.clone();
        survival = survival.child(
            col()
                .w_full()
                .pt(8.0)
                .gap(6.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.subtle_rim)
                .child(section_label("ANDROID 13+/15+ SIDELOADED APK FLOW", p))
                .child(
                    text("1. Tap Notification Access once (Android will dim the toggle).\n2. Open App Info -> tap the 3-dot menu -> Allow restricted settings.\n3. Return to Notification Access and enable Silver.")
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
                                "open-app-info-btn",
                                "Open App Info",
                                p,
                                BezelAccent::Silver,
                                p.text_primary,
                                light_angle,
                            )
                            .on_press(|st: &mut AppState| st.request_android_app_info()),
                        )
                        .child(
                            etched_pill_button(
                                "copy-adb-btn",
                                "Copy ADB Fallback",
                                p,
                                BezelAccent::Gold,
                                p.gold,
                                light_angle,
                            )
                            .on_press(move |st: &mut AppState, tx: &mut Tx| {
                                tx.copy(adb_for_copy.clone());
                                st.set_toast("Copied ADB allow_listener command", BezelAccent::SilverBright);
                            }),
                        ),
                )
                .child(
                    text(adb_cmd)
                        .w_full()
                        .wrap_anywhere()
                        .font(fonts::CODE)
                        .color(p.text_muted),
                )
                .child(
                    etched_pill_button(
                        "open-dontkillmyapp",
                        format!("OEM Battery Checklist ({})", s.host_status.oem_manufacturer),
                        p,
                        BezelAccent::Subtle,
                        p.text_secondary,
                        light_angle,
                    )
                    .on_press(move |_st: &mut AppState, tx: &mut Tx| {
                        let _ = tx.open_url(&dontkill_url);
                    }),
                ),
        );
    }

    content = content.child(etched_card(
        survival,
        p,
        if access_granted {
            BezelAccent::Silver
        } else {
            BezelAccent::Gold
        },
        &s.light_dir,
        0.0,
    ));

    // 3. Watched Apps Picker
    let mut watched_card = col()
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(section_label("WATCHED APPS", p))
                .child(
                    etched_pill_button(
                        "add-app-toggle",
                        "+ Add Package",
                        p,
                        BezelAccent::Silver,
                        p.text_secondary,
                        light_angle,
                    )
                    .on_press(|st: &mut AppState| st.show_add_app = !st.show_add_app),
                ),
        );

    if s.show_add_app {
        let pkg_input = etched_text_field(
            "new-app-pkg",
            &s.new_app_pkg,
            "Package ID (e.g. com.bca)",
            fonts::CODE,
            p,
            light_angle,
            38.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_app_pkg);
        let name_input = etched_text_field(
            "new-app-name",
            &s.new_app_name,
            "Display name (e.g. BCA mobile)",
            fonts::BODY,
            p,
            light_angle,
            38.0,
        )
        .on_edit(|st: &mut AppState| &mut st.new_app_name);
        watched_card = watched_card
            .child(pkg_input)
            .child(name_input)
            .child(
                etched_action_button(
                    "save-custom-app",
                    "Watch This App",
                    p,
                    BezelAccent::SilverBright,
                    p.text_primary,
                    light_angle,
                )
                .on_press(|st: &mut AppState| st.add_custom_watched_app()),
            );
    }

    let mut seen_pkgs = BTreeSet::new();
    for app in &s.watched_apps {
        seen_pkgs.insert(app.package_id.clone());
        let pkg = app.package_id.clone();
        let name = app.display_name.clone();
        let enabled = app.enabled;
        watched_card = watched_card.child(
            row()
                .key(format!("watched-app-{pkg}"))
                .w_full()
                .py(5.0)
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(1.0)
                        .child(text(name.clone()).font(fonts::BODY).color(p.text_primary))
                        .child(text(pkg.clone()).font(fonts::CAPTION).color(p.text_muted)),
                )
                .child(
                    etched_pill_button(
                        format!("toggle-app-{pkg}"),
                        if enabled { "Watching" } else { "Paused" },
                        p,
                        if enabled {
                            BezelAccent::Verdigris
                        } else {
                            BezelAccent::Subtle
                        },
                        if enabled { p.verdigris } else { p.text_muted },
                        light_angle,
                    )
                    .on_press(move |st: &mut AppState| st.toggle_watched_app(&pkg, &name)),
                ),
        );
    }

    // Also show discovered installed Android apps not yet in watched_apps
    for installed in s.host_status.installed_apps.iter().take(18) {
        if seen_pkgs.contains(&installed.package_id) {
            continue;
        }
        let pkg = installed.package_id.clone();
        let name = installed.display_name.clone();
        watched_card = watched_card.child(
            row()
                .key(format!("installed-app-{pkg}"))
                .w_full()
                .py(4.0)
                .justify_between()
                .center_y()
                .child(
                    col()
                        .gap(1.0)
                        .child(text(name.clone()).font(fonts::BODY).color(p.text_secondary))
                        .child(text(pkg.clone()).font(fonts::CAPTION).color(p.text_muted)),
                )
                .child(
                    etched_pill_button(
                        format!("watch-installed-{pkg}"),
                        "Watch",
                        p,
                        BezelAccent::Subtle,
                        p.text_secondary,
                        light_angle,
                    )
                    .on_press(move |st: &mut AppState| st.toggle_watched_app(&pkg, &name)),
                ),
        );
    }

    content = content.child(etched_card(
        watched_card,
        p,
        BezelAccent::Silver,
        &s.light_dir,
        0.0,
    ));

    // 4. Saved Parser Rules Manager
    let mut rules_card = col()
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .child(section_label(
            &format!("EXTRACTION RULES ({})", s.rules.len()),
            p,
        ));

    if s.rules.is_empty() {
        rules_card = rules_card.child(
            text("No rules yet. Open any notification in Inbox to visually highlight Amount and Anchors.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        );
    } else {
        for rule in &s.rules {
            let rid = rule.id;
            let pkg_for_export = rule.package_id.clone();
            let provenance = match (rule.source, rule.is_locally_modified) {
                (RuleSource::Community, true) => "COMMUNITY · MODIFIED",
                (RuleSource::Community, false) => "COMMUNITY",
                (RuleSource::Local, _) => "LOCAL",
            };
            rules_card = rules_card.child(
                etched_chip(
                    col()
                        .key(format!("rule-row-{rid}"))
                        .w_full()
                        .padding(10.0)
                        .gap(6.0)
                        .fill(p.surface)
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .center_y()
                                .child(
                                    text(rule.name.clone())
                                        .font(fonts::CARD_TITLE)
                                        .color(p.text_primary),
                                )
                                .child(
                                    text(rule.rule_type.label().to_uppercase())
                                        .font(fonts::SECTION_LABEL)
                                        .color(p.gold),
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
                                    etched_pill_button(
                                        format!("edit-rule-{rid}"),
                                        "Edit Visual",
                                        p,
                                        BezelAccent::Silver,
                                        p.text_primary,
                                        light_angle,
                                    )
                                    .on_press(move |st: &mut AppState| {
                                        st.open_builder_for_existing_rule(rid);
                                    }),
                                )
                                .child(
                                    etched_pill_button(
                                        format!("export-rule-pack-{rid}"),
                                        "Export Pack",
                                        p,
                                        BezelAccent::Subtle,
                                        p.text_secondary,
                                        light_angle,
                                    )
                                    .on_press(move |st: &mut AppState| {
                                        st.open_export_pack_modal(pkg_for_export.clone());
                                    }),
                                )
                                .child(
                                    etched_pill_button(
                                        format!("del-rule-{rid}"),
                                        "Delete",
                                        p,
                                        BezelAccent::Danger,
                                        p.danger,
                                        light_angle,
                                    )
                                    .on_press(move |st: &mut AppState| {
                                        let _ = st.db.delete_rule(rid);
                                        st.refresh_all();
                                        st.set_toast("Rule deleted", BezelAccent::Silver);
                                    }),
                                ),
                        ),
                    p,
                    BezelAccent::Subtle,
                    10.0,
                    1.0,
                    light_angle,
                ),
            );
        }
    }
    content = content.child(etched_card(
        rules_card,
        p,
        BezelAccent::Silver,
        &s.light_dir,
        0.0,
    ));

    // 5. Local Exports, Rule Packs, Onboarding & Sample Data (M3)
    let mut exports_card = col()
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .child(section_label("LOCAL EXPORTS & TOOLS", p))
        .child(
            text("100% local & private. Zero network permissions. Exported Rule Packs strip all personal notification logs and balances.")
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.text_secondary),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    etched_pill_button(
                        "export-csv-btn",
                        "Export Ledger CSV",
                        p,
                        BezelAccent::SilverBright,
                        p.text_primary,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState, tx: &mut Tx| match st.export_csv_to_disk() {
                        Ok((path, csv)) => {
                            tx.copy(csv);
                            st.set_toast(
                                format!("Saved CSV to {} (copied)", path.display()),
                                BezelAccent::Verdigris,
                            );
                        }
                        Err(e) => st.set_toast(e, BezelAccent::Danger),
                    }),
                )
                .child(
                    etched_pill_button(
                        "import-pack-btn",
                        "Import Rule Pack",
                        p,
                        BezelAccent::Gold,
                        p.gold,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| st.open_import_pack_modal()),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    etched_pill_button(
                        "replay-tutorial-btn",
                        "Replay 20s Tutorial",
                        p,
                        BezelAccent::Silver,
                        p.text_primary,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| st.open_tutorial()),
                )
                .child(
                    etched_pill_button(
                        "load-demo-btn",
                        "Load Sample Data",
                        p,
                        BezelAccent::Subtle,
                        p.text_secondary,
                        light_angle,
                    )
                    .grow(1.0)
                    .on_press(|st: &mut AppState| st.load_demo_dataset()),
                ),
        );

    if let Some(ref preview) = s.last_csv_export_preview {
        exports_card = exports_card.child(
            text(preview.clone())
                .w_full()
                .wrap()
                .font(fonts::CODE)
                .color(p.text_muted),
        );
    }

    content = content.child(etched_card(
        exports_card,
        p,
        BezelAccent::Silver,
        &s.light_dir,
        0.0,
    ));

    content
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
        "Import Rule Pack (JSON v1)".to_string()
    } else {
        format!("Exported Pack · {}", modal.package_id)
    };

    let json_field = etched_text_field(
        "pack-json-input",
        &modal.json_input,
        "{\"schema_version\": 1, ...}",
        fonts::CODE,
        p,
        light_angle,
        150.0,
    )
    .on_edit_opt(|st: &mut AppState| st.pack_modal.as_mut().map(|m| &mut m.json_input));

    let mut sheet = col()
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(text(title).font(fonts::CARD_TITLE).color(p.text_primary))
                .child(
                    text("Close")
                        .key("pack-modal-close")
                        .font(fonts::BUTTON)
                        .color(p.text_secondary)
                        .on_press(|st: &mut AppState| st.pack_modal = None),
                ),
        );

    if let Some(ref status) = modal.status_msg {
        sheet = sheet.child(
            text(status.clone())
                .w_full()
                .wrap()
                .font(fonts::CAPTION)
                .color(p.verdigris),
        );
    }

    sheet = sheet.child(json_field);

    let action_btn = if modal.is_import {
        etched_action_button(
            "pack-import-confirm",
            "Validate & Import Pack",
            p,
            BezelAccent::Verdigris,
            p.verdigris,
            light_angle,
        )
        .on_press(|st: &mut AppState| st.run_import_pack_from_modal())
    } else {
        let json_to_copy = modal.json_input.text.clone();
        etched_action_button(
            "pack-copy-json",
            "Copy Rule Pack JSON",
            p,
            BezelAccent::SilverBright,
            p.text_primary,
            light_angle,
        )
        .on_press(move |st: &mut AppState, tx: &mut Tx| {
            tx.copy(json_to_copy.clone());
            st.set_toast("Copied privacy-safe Rule Pack JSON", BezelAccent::Verdigris);
        })
    };

    sheet = sheet.child(action_btn);
    let card = etched_card(sheet, p, BezelAccent::SilverBright, &s.light_dir, 0.0);
    modal_backdrop(
        "pack-json-modal",
        p,
        bottom_inset,
        |st| st.pack_modal = None,
        card,
    )
}
