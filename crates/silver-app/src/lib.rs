//! Silver — Local-first mobile expense tracker built with Rune (`anomalyco/rune`).
#![forbid(unsafe_code)]

pub mod android_bridge;
pub mod icons;
pub mod motion;
pub mod shader;
pub mod state;
pub mod theme;
pub mod views;

use rune::{App, AppSpec, ColorScheme, Key, KeyEvent, Tx};

use crate::state::{AppState, Tab};
use crate::theme::ThemeMode;
use crate::views::root_view;

pub fn handle_global_key(s: &mut AppState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        // Android Back button maps to Escape: close open modals / builder first before exiting.
        if s.pack_modal.is_some() {
            s.pack_modal = None;
            s.sheet_drag_y = 0.0;
            return true;
        }
        if s.simulate_modal.is_some() {
            s.simulate_modal = None;
            s.sheet_drag_y = 0.0;
            return true;
        }
        if s.manual_tx_modal.is_some() {
            s.manual_tx_modal = None;
            s.sheet_drag_y = 0.0;
            return true;
        }
        if s.link_repayment_modal.is_some() {
            s.link_repayment_modal = None;
            s.sheet_drag_y = 0.0;
            return true;
        }
        if s.split_modal.is_some() {
            s.split_modal = None;
            s.sheet_drag_y = 0.0;
            return true;
        }
        if s.builder.is_some() {
            s.builder = None;
            return true;
        }
        if s.tab != Tab::Spend {
            s.tab = Tab::Spend;
            return true;
        }
    }
    false
}

fn seed_scene_demo(s: &mut AppState) {
    s.load_demo_dataset();
    s.toast = None;
    s.toast_remaining_secs = 0.0;
}

fn scene_demo_ledger(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Spend;
    s.theme = ThemeMode::Dark;
}

fn scene_light_ledger(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Spend;
    s.theme = ThemeMode::Light;
}

fn scene_inbox(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Inbox;
    s.theme = ThemeMode::Dark;
}

fn scene_tutorial(s: &mut AppState) {
    seed_scene_demo(s);
    s.open_tutorial();
}

fn scene_rule_builder(s: &mut AppState) {
    seed_scene_demo(s);
    s.tutorial_completed = true;
    if let Some(bca_notif) = s
        .notifications
        .iter()
        .find(|n| n.package_id == "com.bca")
        .map(|n| n.id)
    {
        s.open_real_builder_for_notification(bca_notif);
        // Pre-mark realistic tokens to showcase live historical match vs promo/failed rejection
        if let Some(b) = s.builder.as_mut() {
            let tokens = b.visual_spec.visual_tokens();
            for tok in &tokens {
                match tok.text.as_str() {
                    "Transaksi" | "QRIS" | "Rp" | "berhasil" => {
                        b.visual_spec.set_role(
                            tok.visual_index,
                            silver_core::model::TokenRole::Anchor,
                        );
                    }
                    "120.000" => {
                        b.visual_spec.set_role(
                            tok.visual_index,
                            silver_core::model::TokenRole::Amount,
                        );
                        b.selected_token = Some(tok.visual_index);
                    }
                    _ => {}
                }
            }
        }
        s.recompute_builder_preview();
    }
}

fn scene_friends(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Friends;
    if let Some(first) = s.friend_balances.first().map(|f| f.friend.id) {
        s.expanded_friend_id = Some(first);
        s.refresh_all();
    }
}

fn scene_split_modal(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Spend;
    if let Some(tx_id) = s
        .transactions
        .iter()
        .find(|t| t.friend_splits_total_minor > 0)
        .map(|t| t.transaction.id)
    {
        s.open_split_modal(tx_id);
    }
}

fn scene_manual_sheet(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Spend;
    s.open_manual_tx_modal();
}

fn scene_link_sheet(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Friends;
    if let Some(fb) = s.friend_balances.iter().find(|f| f.owes_you_minor > 0).cloned() {
        s.open_link_repayment_modal(fb.friend.id, fb.friend.name);
    }
}

fn scene_settings(s: &mut AppState) {
    seed_scene_demo(s);
    s.tab = Tab::Settings;
    s.show_sideload_guide = true;
    s.host_status.listener_killed = true;
    s.host_status.listener_exit_reason = "REASON_LOW_MEMORY".into();
    s.host_status.oem_manufacturer = "Xiaomi".into();
}

fn scene_light_settings(s: &mut AppState) {
    scene_settings(s);
    s.theme = ThemeMode::Light;
}

pub fn app_spec() -> AppSpec<AppState> {
    AppSpec {
        scenes: &[
            ("ledger", scene_demo_ledger),
            ("light", scene_light_ledger),
            ("inbox", scene_inbox),
            ("tutorial", scene_tutorial),
            ("builder", scene_rule_builder),
            ("friends", scene_friends),
            ("split", scene_split_modal),
            ("manual", scene_manual_sheet),
            ("link", scene_link_sheet),
            ("settings", scene_settings),
            ("light_settings", scene_light_settings),
        ],
        poll: Some(AppState::poll_frame),
        on_key: Some(handle_global_key),
        ..AppSpec::new("Silver", (390.0, 844.0), AppState::open_default, root_view)
    }
}

pub fn start() {
    App::new(app_spec())
        .color_scheme(ColorScheme::Dark)
        .run();
}

rune::android_main!(start);

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};
    use silver_core::model::TokenRole;

    fn tap_key(rt: &mut Runtime<AppState>, key: &str) {
        rt.settle_all();
        rt.frame(1.0 / 60.0);
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected element key `{key}` in view tree"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.settle_all();
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn headless_end_to_end_tutorial_rule_builder_splits_and_theme() {
        let mut rt = Runtime::new(
            AppState::open_for_test(true),
            root_view,
            (390.0, 844.0),
            Env::new(true, 2.0),
        );
        rt.set_safe_area([36.0, 0.0, 24.0, 0.0]);
        rt.frame(0.0);

        // 1. Verify flagship dark theme default, switch theme & tilt toggle in Settings, and switch back.
        assert_eq!(rt.state.theme, ThemeMode::Dark);
        assert!(rt.state.tilt_light_enabled);
        tap_key(&mut rt, "tab-settings");
        assert_eq!(rt.state.tab, Tab::Settings);
        tap_key(&mut rt, "theme-light-btn");
        assert_eq!(rt.state.theme, ThemeMode::Light);
        tap_key(&mut rt, "theme-dark-btn");
        assert_eq!(rt.state.theme, ThemeMode::Dark);
        tap_key(&mut rt, "tilt-light-toggle");
        assert!(!rt.state.tilt_light_enabled);
        tap_key(&mut rt, "tilt-light-toggle");
        assert!(rt.state.tilt_light_enabled);

        // 2. Navigate to Inbox & open the first BCA notification -> launches 20s Tutorial on first open!
        tap_key(&mut rt, "tab-inbox");
        assert_eq!(rt.state.tab, Tab::Inbox);

        let bca_id = rt
            .state
            .notifications
            .iter()
            .find(|n| n.package_id == "com.bca")
            .unwrap()
            .id;
        tap_key(&mut rt, &format!("notif-{bca_id}"));
        assert!(rt.state.builder.as_ref().unwrap().tutorial_mode);

        // Complete interactive tutorial steps: tap 35.000 (token 3), Pembayaran (0), berhasil (7), then finish.
        tap_key(&mut rt, "token-chip-3");
        tap_key(&mut rt, "token-chip-0");
        tap_key(&mut rt, "token-chip-7");
        assert_eq!(
            rt.state.builder.as_ref().unwrap().tutorial_step,
            silver_core::tutorial::TutorialStep::MergeTokens
        );
        tap_key(&mut rt, "tutorial-finish-top");

        // Tutorial finished and seamlessly opened the real Visual Rule Builder for the BCA notification!
        assert!(rt.state.tutorial_completed);
        let b = rt.state.builder.as_ref().unwrap();
        assert!(!b.tutorial_mode);
        assert_eq!(b.package_id, "com.bca");

        // Mark Transaksi, QRIS, Rp, 120.000, berhasil and save rule -> retroactively parses BCA rows!
        let tokens = b.visual_spec.visual_tokens();
        for tok in tokens {
            match tok.text.as_str() {
                "Transaksi" | "QRIS" | "Rp" | "berhasil" => {
                    rt.state
                        .builder
                        .as_mut()
                        .unwrap()
                        .visual_spec
                        .set_role(tok.visual_index, TokenRole::Anchor);
                }
                "120.000" => {
                    rt.state
                        .builder
                        .as_mut()
                        .unwrap()
                        .visual_spec
                        .set_role(tok.visual_index, TokenRole::Amount);
                }
                _ => {}
            }
        }
        rt.state.recompute_builder_preview();
        rt.frame(1.0 / 60.0);

        // Verify live historical preview matched both successful BCA QRIS notifications (and rejected promo + failed!).
        let matched_count = rt
            .state
            .builder
            .as_ref()
            .unwrap()
            .historical_preview
            .iter()
            .filter(|r| r.preview.matched)
            .count();
        assert_eq!(matched_count, 2);

        tap_key(&mut rt, "builder-save-rule");
        assert!(rt.state.builder.is_none());

        // 3. Navigate to Friends tab, expand Budi, link incoming transfer -> settles without inflating income!
        tap_key(&mut rt, "tab-friends");
        assert_eq!(rt.state.tab, Tab::Friends);
        let budi = rt
            .state
            .friend_balances
            .iter()
            .find(|f| f.friend.name == "Budi")
            .unwrap()
            .friend
            .id;
        let before_true_income = rt.state.summary.true_personal_income_minor;
        let before_owed = rt.state.summary.total_owed_to_you_minor;

        tap_key(&mut rt, &format!("friend-header-{budi}"));
        assert_eq!(rt.state.expanded_friend_id, Some(budi));
        // Settle animated_height_auto expansion before tapping button inside detail area
        rt.settle_all();
        rt.frame(1.0 / 60.0);

        tap_key(&mut rt, &format!("link-income-{budi}"));
        assert!(rt.state.link_repayment_modal.is_some());
        rt.settle_all();
        rt.frame(1.0 / 60.0);
        tap_key(&mut rt, "link-repay-confirm");
        assert!(rt.state.link_repayment_modal.is_none());

        // Budi's Rp 80.000 debt is now settled, and true personal income decreased by the linked repayment portion!
        assert_eq!(
            rt.state.summary.total_owed_to_you_minor,
            before_owed - 8_000_000
        );
        assert_eq!(
            rt.state.summary.true_personal_income_minor,
            before_true_income - 8_000_000
        );

        // 4. Verify Android Back (Escape) closes open modal cleanly.
        tap_key(&mut rt, "tab-spend");
        let tx_id = rt.state.transactions[0].transaction.id;
        rt.state.open_split_modal(tx_id);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.split_modal.is_some());
        let handled = handle_global_key(
            &mut rt.state,
            &KeyEvent {
                key: Key::Escape,
                mods: Mods::default(),
            },
            &mut Tx::default(),
        );
        assert!(handled);
        assert!(rt.state.split_modal.is_none());
    }

    #[test]
    fn android_manifest_has_no_internet_permission_and_isolates_listener_process() {
        let manifest = include_str!("../../../android/AndroidManifest.xml");
        assert!(
            !manifest.contains("android.permission.INTERNET"),
            "Silver must remain 100% local & private with zero INTERNET permission"
        );
        assert!(
            manifest.contains(r#"android:process=":listener""#),
            "NotificationListenerService must run in isolated :listener OS process"
        );
        assert!(
            manifest.contains(r#"package="io.github.lordofthesticks0.silver""#),
            "AndroidManifest package must match io.github.lordofthesticks0.silver"
        );
    }
}
