use std::collections::BTreeSet;
use std::path::PathBuf;

use chrono::Utc;
use rune::{Live, TextEdit};
use silver_core::compiler::{compile_regex_checked, compile_visual_spec, MatchPreview};
use silver_core::db::{HistoricalPreviewRow, SilverDb};
use silver_core::demo::seed_demo_data;
use silver_core::export::export_ledger_csv;
use silver_core::model::{
    BillSplitView, Category, Direction, FriendBalanceSummary, LedgerSummary, NewParserRule,
    NotificationStatus, NumberFormat, ParserRule, RawNotification, RuleSource, RuleType,
    SplitStatus, TokenRole, TransactionView, VisualSpec, WatchedApp,
};
use silver_core::number::{format_amount_minor, format_plain_amount_minor, parse_user_amount_input};
use silver_core::pack::{export_rule_pack, import_rule_pack_json};
use silver_core::tutorial::{
    evaluate_tutorial_mocks, tutorial_initial_spec, tutorial_step_satisfied,
    TutorialMockNotification, TutorialStep,
};

use crate::android_bridge::{
    default_db_path, read_host_status, read_tilt_vector, resolve_data_dir, send_android_command,
    AndroidHostStatus,
};
use crate::theme::{BezelAccent, ThemeMode};

pub const REST_LIGHT_ANGLE: f32 = -2.15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Spend,
    Inbox,
    Friends,
    Settings,
}

impl Tab {
    pub const fn index(self) -> usize {
        match self {
            Self::Spend => 0,
            Self::Inbox => 1,
            Self::Friends => 2,
            Self::Settings => 3,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Spend => "Silver",
            Self::Inbox => "Inbox",
            Self::Friends => "Friends",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpendPeriod {
    Week,
    Month,
    Year,
}

impl SpendPeriod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Week => "Week",
            Self::Month => "Month",
            Self::Year => "Year",
        }
    }

    pub const fn hero_title(self) -> &'static str {
        match self {
            Self::Week => "SPENT THIS WEEK",
            Self::Month => "SPENT THIS MONTH",
            Self::Year => "SPENT THIS YEAR",
        }
    }

    pub fn duration_ms(self) -> i64 {
        match self {
            Self::Week => 7 * 86_400_000,
            Self::Month => 30 * 86_400_000,
            Self::Year => 365 * 86_400_000,
        }
    }

    pub fn since_ms(self, now_ms: i64) -> i64 {
        now_ms - self.duration_ms()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InboxFilter {
    Actionable, // pending + unmatched
    Pending,
    Parsed,
    Ignored,
    All,
}

impl InboxFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Actionable => "Needs Rule",
            Self::Pending => "Pending",
            Self::Parsed => "Parsed",
            Self::Ignored => "Ignored",
            Self::All => "All",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendsSegment {
    OwesYou,
    Settled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitMode {
    Equal,
    Custom,
}

pub struct RuleBuilderState {
    pub tutorial_mode: bool,
    pub tutorial_step: TutorialStep,
    pub editing_rule_id: Option<i64>,
    pub source_notification_id: Option<i64>,
    pub package_id: String,
    pub app_name: String,
    pub rule_name: TextEdit,
    pub rule_type: RuleType,
    pub number_format: NumberFormat,
    pub default_category_id: Option<i64>,
    pub visual_spec: VisualSpec,
    pub selected_token: Option<usize>,
    pub merge_range_start: Option<usize>,
    pub config_expanded: bool,
    pub show_compiled_regex: bool,
    pub advanced_mode: bool,
    pub advanced_regex: TextEdit,
    pub compiled_regex: String,
    pub compile_error: Option<String>,
    pub historical_preview: Vec<HistoricalPreviewRow>,
    pub tutorial_preview: Vec<(TutorialMockNotification, MatchPreview)>,
}

pub struct SplitModalState {
    pub transaction_id: i64,
    pub transaction_notes: String,
    pub total_amount_minor: i64,
    pub currency: String,
    pub mode: SplitMode,
    pub selected_friend_ids: BTreeSet<i64>,
    pub custom_inputs: Vec<(i64, TextEdit)>,
    pub error: Option<String>,
}

pub struct LinkRepaymentModal {
    pub friend_id: i64,
    pub friend_name: String,
    pub unpaid_splits: Vec<BillSplitView>,
    pub selected_split_ids: BTreeSet<i64>,
    pub candidate_incomes: Vec<TransactionView>,
    pub selected_income_tx_id: Option<i64>,
}

pub struct ManualTxModal {
    pub direction: Direction,
    pub amount_input: TextEdit,
    pub currency: String,
    pub category_id: Option<i64>,
    pub notes_input: TextEdit,
    pub error: Option<String>,
}

pub struct SimulateNotifModal {
    pub package_id: String,
    pub title_input: TextEdit,
    pub body_input: TextEdit,
}

pub struct PackJsonModal {
    pub is_import: bool,
    pub package_id: String,
    pub json_input: TextEdit,
    pub status_msg: Option<String>,
}

pub struct AppState {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub db: SilverDb,

    // Theme & live shader state
    pub theme: ThemeMode,
    pub light_dir: Live<[f32; 2]>,
    pub hero_pulse: Live<f32>,
    pub friends_pulse: Live<f32>,
    pub hero_pulse_remaining: f32,
    pub friends_pulse_remaining: f32,
    pub last_scroll_y: f32,
    pub scroll_light_offset: f32,
    pub tilt_light_enabled: bool,
    pub last_tilt_poll: f64,
    pub last_poll_now: f64,
    pub verdigris_pulse_friend_id: Option<i64>,
    pub verdigris_pulse_active: bool,

    // Navigation & filters
    pub tab: Tab,
    pub tab_transition_dir: f32,
    pub header_compact: bool,
    pub spend_period: SpendPeriod,
    pub show_spend_explainer: bool,
    pub sheet_drag_y: f32,
    pub inbox_filter: InboxFilter,
    pub inbox_app_filter: Option<String>,
    pub friends_segment: FriendsSegment,
    pub expanded_friend_id: Option<i64>,
    pub active_currency: String,
    pub tutorial_completed: bool,
    pub show_oem_guide: bool,
    pub show_sideload_guide: bool,

    // Inline quick inputs
    pub new_friend_name: TextEdit,
    pub new_friend_notes: TextEdit,
    pub show_add_friend: bool,
    pub new_app_pkg: TextEdit,
    pub new_app_name: TextEdit,
    pub show_add_app: bool,

    // Active full-screen or overlay flows
    pub builder: Option<RuleBuilderState>,
    pub split_modal: Option<SplitModalState>,
    pub link_repayment_modal: Option<LinkRepaymentModal>,
    pub manual_tx_modal: Option<ManualTxModal>,
    pub simulate_modal: Option<SimulateNotifModal>,
    pub pack_modal: Option<PackJsonModal>,

    // Cached SQLite projections (refreshed on mutations — never queried inside paint/frame!)
    pub host_status: AndroidHostStatus,
    pub watched_apps: Vec<WatchedApp>,
    pub notifications: Vec<RawNotification>,
    pub rules: Vec<ParserRule>,
    pub categories: Vec<Category>,
    pub transactions: Vec<TransactionView>,
    pub summary: LedgerSummary,
    pub prev_period_net_spend_minor: i64,
    pub friend_balances: Vec<FriendBalanceSummary>,
    pub expanded_friend_splits: Vec<BillSplitView>,
    pub last_csv_export_preview: Option<String>,

    // Status toast banner
    pub toast: Option<(String, BezelAccent)>,
    pub toast_remaining_secs: f32,
}

impl AppState {
    pub fn open_default() -> Self {
        let data_dir = resolve_data_dir();
        let db_path = default_db_path(&data_dir);
        let db = SilverDb::open(&db_path)
            .or_else(|_| SilverDb::open_in_memory())
            .expect("failed to open Silver SQLite database");
        let demo_flag = std::env::args().any(|a| a == "--demo")
            || std::env::var("SILVER_DEMO").is_ok_and(|v| v == "1" || v == "true");
        if demo_flag {
            let _ = seed_demo_data(&db);
        }
        Self::from_db(data_dir, db_path, db)
    }

    pub fn open_for_test(demo: bool) -> Self {
        let data_dir = PathBuf::from("/tmp/silver-test-data");
        let db_path = data_dir.join("test.db");
        let db = SilverDb::open_in_memory().expect("in-memory SQLite");
        if demo {
            seed_demo_data(&db).expect("seed demo data");
        }
        Self::from_db(data_dir, db_path, db)
    }

    fn from_db(data_dir: PathBuf, db_path: PathBuf, db: SilverDb) -> Self {
        let theme = db
            .get_setting("theme_mode")
            .ok()
            .flatten()
            .map(|s| ThemeMode::parse(&s))
            .unwrap_or(ThemeMode::Dark);
        let tutorial_completed = db
            .get_setting("tutorial_completed")
            .ok()
            .flatten()
            .as_deref()
            == Some("1");
        let tilt_light_enabled = db
            .get_setting("tilt_light_enabled")
            .ok()
            .flatten()
            .as_deref()
            != Some("0");
        let active_currency = db
            .get_setting("default_currency")
            .ok()
            .flatten()
            .unwrap_or_else(|| silver_core::DEFAULT_CURRENCY.to_string());
        let host_status = read_host_status(&data_dir);

        let mut state = Self {
            data_dir,
            db_path,
            db,
            theme,
            light_dir: Live::new([REST_LIGHT_ANGLE.cos(), REST_LIGHT_ANGLE.sin()]),
            hero_pulse: Live::new(0.0),
            friends_pulse: Live::new(0.0),
            hero_pulse_remaining: 0.0,
            friends_pulse_remaining: 0.0,
            last_scroll_y: 0.0,
            scroll_light_offset: 0.0,
            tilt_light_enabled,
            last_tilt_poll: 0.0,
            last_poll_now: 0.0,
            verdigris_pulse_friend_id: None,
            verdigris_pulse_active: false,
            tab: Tab::Spend,
            tab_transition_dir: 1.0,
            header_compact: false,
            spend_period: SpendPeriod::Month,
            show_spend_explainer: false,
            sheet_drag_y: 0.0,
            inbox_filter: InboxFilter::Actionable,
            inbox_app_filter: None,
            friends_segment: FriendsSegment::OwesYou,
            expanded_friend_id: None,
            active_currency,
            tutorial_completed,
            show_oem_guide: false,
            show_sideload_guide: false,
            new_friend_name: TextEdit::new(""),
            new_friend_notes: TextEdit::new(""),
            show_add_friend: false,
            new_app_pkg: TextEdit::new(""),
            new_app_name: TextEdit::new(""),
            show_add_app: false,
            builder: None,
            split_modal: None,
            link_repayment_modal: None,
            manual_tx_modal: None,
            simulate_modal: None,
            pack_modal: None,
            host_status,
            watched_apps: Vec::new(),
            notifications: Vec::new(),
            rules: Vec::new(),
            categories: Vec::new(),
            transactions: Vec::new(),
            summary: LedgerSummary {
                currency: silver_core::DEFAULT_CURRENCY.to_string(),
                gross_expense_minor: 0,
                friend_splits_minor: 0,
                net_personal_expense_minor: 0,
                total_owed_to_you_minor: 0,
                gross_income_minor: 0,
                repayment_income_minor: 0,
                true_personal_income_minor: 0,
                transfer_minor: 0,
                by_category: Vec::new(),
            },
            prev_period_net_spend_minor: 0,
            friend_balances: Vec::new(),
            expanded_friend_splits: Vec::new(),
            last_csv_export_preview: None,
            toast: None,
            toast_remaining_secs: 0.0,
        };
        state.refresh_all();
        state
    }

    pub fn refresh_all(&mut self) {
        let prev_net = self.summary.net_personal_expense_minor;
        let prev_owed = self.summary.total_owed_to_you_minor;

        self.host_status = read_host_status(&self.data_dir);
        self.watched_apps = self.db.list_watched_apps().unwrap_or_default();
        self.notifications = self.db.list_raw_notifications(None, None).unwrap_or_default();
        self.rules = self.db.list_rules(None).unwrap_or_default();
        self.categories = self.db.list_categories().unwrap_or_default();
        self.transactions = self.db.list_transactions_enriched().unwrap_or_default();

        let now_ms = Utc::now().timestamp_millis();
        let since_ms = self.spend_period.since_ms(now_ms);
        self.summary = self
            .db
            .ledger_summary(&self.active_currency, Some(since_ms))
            .unwrap_or_else(|_| self.summary.clone());

        // Compute previous period's net spend for the hero delta chip
        let prev_start = since_ms - self.spend_period.duration_ms();
        self.prev_period_net_spend_minor = self
            .transactions
            .iter()
            .filter(|tv| {
                tv.transaction.direction == Direction::Expense
                    && tv.transaction.currency.eq_ignore_ascii_case(&self.active_currency)
                    && tv.transaction.occurred_at >= prev_start
                    && tv.transaction.occurred_at < since_ms
            })
            .map(|tv| tv.net_amount_minor)
            .sum();

        self.friend_balances = self
            .db
            .list_friend_balances(&self.active_currency)
            .unwrap_or_default();
        if let Some(fid) = self.expanded_friend_id {
            self.expanded_friend_splits = self
                .db
                .list_splits_for_friend(fid, None)
                .unwrap_or_default();
        } else {
            self.expanded_friend_splits.clear();
        }

        // Trigger a subtle metallic pulse on Hero bezel when totals actually change
        if prev_net != 0 && prev_net != self.summary.net_personal_expense_minor {
            self.trigger_hero_pulse();
        }
        if prev_owed != 0 && prev_owed != self.summary.total_owed_to_you_minor {
            self.trigger_friends_pulse();
        }
    }

    pub fn trigger_hero_pulse(&mut self) {
        self.hero_pulse.set(1.0);
        self.hero_pulse_remaining = 0.60;
    }

    pub fn trigger_friends_pulse(&mut self) {
        self.friends_pulse.set(1.0);
        self.friends_pulse_remaining = 0.60;
    }

    pub fn switch_tab(&mut self, next: Tab, tx: &mut rune::Tx) {
        if self.tab == next {
            return;
        }
        self.tab_transition_dir = if next.index() > self.tab.index() { 1.0 } else { -1.0 };
        self.tab = next;
        self.header_compact = false;
        self.last_scroll_y = 0.0;
        self.toast = None;
        self.toast_remaining_secs = 0.0;
        tx.haptic(rune::Haptic::Selection);
    }

    pub fn set_spend_period(&mut self, period: SpendPeriod, tx: &mut rune::Tx) {
        if self.spend_period == period {
            return;
        }
        self.spend_period = period;
        tx.haptic(rune::Haptic::Selection);
        self.refresh_all();
        self.trigger_hero_pulse();
    }

    pub fn toggle_tilt_light(&mut self, tx: &mut rune::Tx) {
        self.tilt_light_enabled = !self.tilt_light_enabled;
        let _ = self.db.set_setting(
            "tilt_light_enabled",
            if self.tilt_light_enabled { "1" } else { "0" },
        );
        send_android_command(
            &self.data_dir,
            "set_tilt_enabled",
            serde_json::json!({ "enabled": self.tilt_light_enabled }),
        );
        if !self.tilt_light_enabled {
            self.light_dir
                .set([REST_LIGHT_ANGLE.cos(), REST_LIGHT_ANGLE.sin()]);
        }
        tx.haptic(rune::Haptic::Selection);
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, accent: BezelAccent) {
        self.toast = Some((msg.into(), accent));
        self.toast_remaining_secs = 3.0;
    }

    pub fn dismiss_toast(&mut self) {
        self.toast = None;
        self.toast_remaining_secs = 0.0;
    }

    pub fn update_light_from_scroll(&mut self, scroll_y: f32) {
        let dy = (scroll_y - self.last_scroll_y).clamp(-48.0, 48.0);
        self.last_scroll_y = scroll_y;
        // Only drive specular light from scroll velocity when device tilt isn't active
        if !(self.tilt_light_enabled && self.host_status.tilt_available) {
            self.scroll_light_offset = (self.scroll_light_offset + dy * 0.018).clamp(-0.95, 0.95);
            let angle = REST_LIGHT_ANGLE + self.scroll_light_offset;
            self.light_dir.set([angle.cos(), angle.sin()]);
        }
    }

    pub fn update_light_from_pointer(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if self.tilt_light_enabled && self.host_status.tilt_available {
            return;
        }
        let nx = ((x / w.max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0);
        let ny = ((y / h.max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0);
        let len = (nx * nx + ny * ny).sqrt().max(0.25);
        self.light_dir.set([nx / len, ny / len]);
    }

    /// Periodic poll invoked by Rune's `AppSpec::poll`.
    /// Drives tilt sensor sampling, scroll-velocity light decay, bezel pulse decay, and toast auto-dismiss.
    pub fn poll_frame(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let dt = if self.last_poll_now > 0.0 && now > self.last_poll_now {
            ((now - self.last_poll_now) as f32).min(0.1)
        } else {
            1.0 / 60.0
        };
        self.last_poll_now = now;

        let mut needs_rebuild = false;
        let mut live_updated = false;

        // 1. Device tilt sensor sampling (Android gravity/accelerometer when enabled & available)
        if self.tilt_light_enabled
            && self.host_status.tilt_available
            && (now - self.last_tilt_poll) >= 0.033
        {
            self.last_tilt_poll = now;
            if let Some(vec) = read_tilt_vector(&self.data_dir) {
                self.light_dir.set(vec);
                live_updated = true;
            }
            tx.wake_after(std::time::Duration::from_millis(33));
        } else if self.scroll_light_offset.abs() > 0.004 {
            // 2. Smooth exponential decay of scroll-velocity sheen back to rest angle
            self.scroll_light_offset *= (-dt * 4.2).exp();
            if self.scroll_light_offset.abs() <= 0.004 {
                self.scroll_light_offset = 0.0;
            }
            let angle = REST_LIGHT_ANGLE + self.scroll_light_offset;
            self.light_dir.set([angle.cos(), angle.sin()]);
            live_updated = true;
            tx.wake_after(std::time::Duration::from_millis(16));
        }

        // 3. Live hero bezel pulse decay (0 -> 1 -> 0 over 600ms)
        if self.hero_pulse_remaining > 0.0 {
            self.hero_pulse_remaining = (self.hero_pulse_remaining - dt).max(0.0);
            if self.hero_pulse_remaining <= 0.0 {
                self.hero_pulse.set(0.0);
            } else {
                let frac = self.hero_pulse_remaining / 0.60;
                self.hero_pulse.set((frac * std::f32::consts::PI).sin().clamp(0.0, 1.0));
                tx.wake_after(std::time::Duration::from_millis(16));
            }
            live_updated = true;
        }
        if self.friends_pulse_remaining > 0.0 {
            self.friends_pulse_remaining = (self.friends_pulse_remaining - dt).max(0.0);
            if self.friends_pulse_remaining <= 0.0 {
                self.friends_pulse.set(0.0);
            } else {
                let frac = self.friends_pulse_remaining / 0.60;
                self.friends_pulse.set((frac * std::f32::consts::PI).sin().clamp(0.0, 1.0));
                tx.wake_after(std::time::Duration::from_millis(16));
            }
            live_updated = true;
        }

        // 4. Toast 3-second auto-dismiss
        if self.toast.is_some() && self.toast_remaining_secs > 0.0 {
            self.toast_remaining_secs -= dt;
            if self.toast_remaining_secs <= 0.0 {
                self.toast = None;
                self.toast_remaining_secs = 0.0;
                needs_rebuild = true;
            } else {
                tx.wake_after(std::time::Duration::from_millis(100));
            }
        }

        if live_updated && !needs_rebuild {
            tx.live_only();
        }
        needs_rebuild
    }

    pub fn toggle_theme(&mut self) {
        self.theme = match self.theme {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
        let _ = self.db.set_setting("theme_mode", self.theme.as_str());
    }

    pub fn set_theme(&mut self, mode: ThemeMode, tx: &mut rune::Tx) {
        if self.theme == mode {
            return;
        }
        self.theme = mode;
        let _ = self.db.set_setting("theme_mode", self.theme.as_str());
        tx.color_motion(crate::motion::SLIDE);
        tx.haptic(rune::Haptic::Selection);
    }

    pub fn app_display_name(&self, package_id: &str) -> String {
        if let Some(app) = self.watched_apps.iter().find(|a| a.package_id == package_id) {
            return app.display_name.clone();
        }
        if let Some(app) = self
            .host_status
            .installed_apps
            .iter()
            .find(|a| a.package_id == package_id)
        {
            return app.display_name.clone();
        }
        package_id.to_string()
    }

    pub fn actionable_inbox_count(&self) -> usize {
        self.notifications
            .iter()
            .filter(|n| {
                matches!(
                    n.status,
                    NotificationStatus::Pending | NotificationStatus::Unmatched
                )
            })
            .count()
    }

    pub fn filtered_notifications(&self) -> Vec<RawNotification> {
        self.notifications
            .iter()
            .filter(|n| {
                if let Some(ref pkg) = self.inbox_app_filter
                    && &n.package_id != pkg
                {
                    return false;
                }
                match self.inbox_filter {
                    InboxFilter::Actionable => matches!(
                        n.status,
                        NotificationStatus::Pending | NotificationStatus::Unmatched
                    ),
                    InboxFilter::Pending => n.status == NotificationStatus::Pending,
                    InboxFilter::Parsed => n.status == NotificationStatus::Parsed,
                    InboxFilter::Ignored => n.status == NotificationStatus::Ignored,
                    InboxFilter::All => true,
                }
            })
            .cloned()
            .collect()
    }

    // ---------- Interactive Tutorial & Visual Rule Builder ----------

    pub fn open_tutorial(&mut self) {
        let spec = tutorial_initial_spec();
        let preview = evaluate_tutorial_mocks(&spec);
        self.builder = Some(RuleBuilderState {
            tutorial_mode: true,
            tutorial_step: TutorialStep::MarkAmount,
            editing_rule_id: None,
            source_notification_id: None,
            package_id: "com.gojek.app".into(),
            app_name: "Tutorial · GoPay".into(),
            rule_name: TextEdit::new("GoPay Payment"),
            rule_type: RuleType::Expense,
            number_format: NumberFormat::DotThousandsCommaDecimal,
            default_category_id: self.categories.first().map(|c| c.id),
            visual_spec: spec,
            selected_token: None,
            merge_range_start: None,
            config_expanded: false,
            show_compiled_regex: false,
            advanced_mode: false,
            advanced_regex: TextEdit::new(""),
            compiled_regex: String::new(),
            compile_error: None,
            historical_preview: Vec::new(),
            tutorial_preview: preview,
        });
    }

    pub fn open_builder_for_notification(&mut self, notification_id: i64) {
        if !self.tutorial_completed {
            self.open_tutorial();
            if let Some(b) = self.builder.as_mut() {
                b.source_notification_id = Some(notification_id);
            }
            return;
        }
        self.open_real_builder_for_notification(notification_id);
    }

    pub fn open_real_builder_for_notification(&mut self, notification_id: i64) {
        let Some(notif) = self
            .notifications
            .iter()
            .find(|n| n.id == notification_id)
            .cloned()
        else {
            return;
        };

        let app_name = self.app_display_name(&notif.package_id);
        let default_cur = self
            .db
            .default_currency_for_app(&notif.package_id)
            .unwrap_or_else(|_| self.active_currency.clone());
        let default_fmt = NumberFormat::default_for_currency(&default_cur);
        let text = notif.combined_text();
        let spec = VisualSpec::from_text(text);

        self.builder = Some(RuleBuilderState {
            tutorial_mode: false,
            tutorial_step: TutorialStep::Complete,
            editing_rule_id: None,
            source_notification_id: Some(notif.id),
            package_id: notif.package_id.clone(),
            app_name: app_name.clone(),
            rule_name: TextEdit::new(format!("{app_name} Rule")),
            rule_type: RuleType::Expense,
            number_format: default_fmt,
            default_category_id: self.categories.first().map(|c| c.id),
            visual_spec: spec,
            selected_token: None,
            merge_range_start: None,
            config_expanded: false,
            show_compiled_regex: false,
            advanced_mode: false,
            advanced_regex: TextEdit::new(""),
            compiled_regex: String::new(),
            compile_error: None,
            historical_preview: Vec::new(),
            tutorial_preview: Vec::new(),
        });
        self.recompute_builder_preview();
    }

    pub fn open_builder_for_existing_rule(&mut self, rule_id: i64) {
        let Some(rule) = self.rules.iter().find(|r| r.id == rule_id).cloned() else {
            return;
        };
        let app_name = self.app_display_name(&rule.package_id);
        let spec = VisualSpec::from_json(&rule.visual_spec_json)
            .unwrap_or_else(|_| VisualSpec::from_text(&rule.name));

        self.builder = Some(RuleBuilderState {
            tutorial_mode: false,
            tutorial_step: TutorialStep::Complete,
            editing_rule_id: Some(rule.id),
            source_notification_id: None,
            package_id: rule.package_id.clone(),
            app_name,
            rule_name: TextEdit::new(rule.name.clone()),
            rule_type: rule.rule_type,
            number_format: rule.number_format,
            default_category_id: rule.default_category_id,
            visual_spec: spec,
            selected_token: None,
            merge_range_start: None,
            config_expanded: false,
            show_compiled_regex: false,
            advanced_mode: false,
            advanced_regex: TextEdit::new(rule.compiled_regex.clone()),
            compiled_regex: rule.compiled_regex.clone(),
            compile_error: None,
            historical_preview: Vec::new(),
            tutorial_preview: Vec::new(),
        });
        self.recompute_builder_preview();
    }

    pub fn finish_tutorial(&mut self) {
        self.tutorial_completed = true;
        let _ = self.db.set_setting("tutorial_completed", "1");
        let pending_notif = self
            .builder
            .as_ref()
            .and_then(|b| b.source_notification_id);
        self.builder = None;
        if let Some(nid) = pending_notif {
            self.open_real_builder_for_notification(nid);
        } else {
            self.set_toast("Tutorial complete — tap any notification to build a rule", BezelAccent::Verdigris);
        }
    }

    pub fn builder_tap_token(&mut self, visual_index: usize) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if let Some(start) = b.merge_range_start.take() {
            if start != visual_index {
                if b.visual_spec.merge_visual_range(start, visual_index) {
                    b.selected_token = Some(start.min(visual_index));
                }
            } else {
                b.selected_token = Some(visual_index);
            }
        } else {
            b.visual_spec.cycle_role(visual_index);
            b.selected_token = Some(visual_index);
        }
        self.recompute_builder_preview();
    }

    pub fn builder_set_selected_role(&mut self, role: TokenRole) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if let Some(idx) = b.selected_token {
            b.visual_spec.set_role(idx, role);
            self.recompute_builder_preview();
        }
    }

    pub fn builder_merge_selected_with_delta(&mut self, delta: isize) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        let Some(idx) = b.selected_token else {
            return;
        };
        let len = b.visual_spec.visual_tokens().len() as isize;
        let other = idx as isize + delta;
        if other >= 0 && other < len {
            let target = other as usize;
            if b.visual_spec.merge_visual_range(idx, target) {
                b.selected_token = Some(idx.min(target));
                b.merge_range_start = None;
                self.recompute_builder_preview();
            }
        }
    }

    pub fn builder_unmerge_selected(&mut self) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if let Some(idx) = b.selected_token
            && b.visual_spec.unmerge_visual(idx)
        {
            self.recompute_builder_preview();
        }
    }

    pub fn builder_toggle_merge_range(&mut self) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if b.merge_range_start.is_some() {
            b.merge_range_start = None;
        } else if let Some(idx) = b.selected_token {
            b.merge_range_start = Some(idx);
        }
    }

    pub fn builder_set_rule_type(&mut self, rule_type: RuleType) {
        if let Some(b) = self.builder.as_mut() {
            b.rule_type = rule_type;
            self.recompute_builder_preview();
        }
    }

    pub fn builder_set_number_format(&mut self, fmt: NumberFormat) {
        if let Some(b) = self.builder.as_mut() {
            b.number_format = fmt;
            self.recompute_builder_preview();
        }
    }

    pub fn builder_toggle_advanced_mode(&mut self) {
        if let Some(b) = self.builder.as_mut() {
            b.advanced_mode = !b.advanced_mode;
            if b.advanced_mode && !b.compiled_regex.is_empty() {
                b.advanced_regex = TextEdit::new(b.compiled_regex.clone());
            }
            self.recompute_builder_preview();
        }
    }

    pub fn recompute_builder_preview(&mut self) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };

        if b.tutorial_mode {
            b.tutorial_preview = evaluate_tutorial_mocks(&b.visual_spec);
            match compile_visual_spec(&b.visual_spec, RuleType::Expense) {
                Ok(pat) => {
                    b.compiled_regex = pat;
                    b.compile_error = None;
                }
                Err(e) => {
                    b.compiled_regex.clear();
                    b.compile_error = Some(e.to_string());
                }
            }
            // Auto-advance tutorial steps smoothly when satisfied
            if b.tutorial_step == TutorialStep::MarkAmount
                && tutorial_step_satisfied(&b.visual_spec, TutorialStep::MarkAmount)
            {
                b.tutorial_step = TutorialStep::AddAnchors;
            }
            if b.tutorial_step == TutorialStep::AddAnchors
                && tutorial_step_satisfied(&b.visual_spec, TutorialStep::AddAnchors)
            {
                b.tutorial_step = TutorialStep::MergeTokens;
            }
            if b.tutorial_step == TutorialStep::MergeTokens
                && tutorial_step_satisfied(&b.visual_spec, TutorialStep::MergeTokens)
            {
                b.tutorial_step = TutorialStep::Complete;
            }
            return;
        }

        let pattern_res = if b.advanced_mode {
            let custom = b.advanced_regex.text.clone();
            compile_regex_checked(&custom, b.rule_type).map(|_| custom)
        } else {
            compile_visual_spec(&b.visual_spec, b.rule_type)
        };

        match pattern_res {
            Ok(pattern) => {
                b.compiled_regex = pattern.clone();
                if !b.advanced_mode {
                    b.advanced_regex = TextEdit::new(pattern.clone());
                }
                b.compile_error = None;
                b.historical_preview = self
                    .db
                    .preview_rule_against_package(
                        &b.package_id,
                        &pattern,
                        b.rule_type,
                        b.number_format,
                    )
                    .unwrap_or_default();
            }
            Err(err) => {
                b.compiled_regex.clear();
                b.compile_error = Some(err.to_string());
                b.historical_preview.clear();
            }
        }
    }

    pub fn save_builder_rule(&mut self) {
        self.recompute_builder_preview();
        let Some(b) = self.builder.as_ref() else {
            return;
        };
        if b.tutorial_mode {
            self.finish_tutorial();
            return;
        }
        if let Some(ref err) = b.compile_error {
            self.set_toast(err.clone(), BezelAccent::Danger);
            return;
        }

        let rule_name = b.rule_name.text.trim().to_string();
        let final_name = if rule_name.is_empty() {
            format!("{} {}", b.app_name, b.rule_type.label())
        } else {
            rule_name
        };

        let pkg = b.package_id.clone();
        let result = if let Some(rule_id) = b.editing_rule_id {
            if let Some(mut existing) = self.db.get_rule(rule_id).ok().flatten() {
                existing.name = final_name;
                existing.rule_type = b.rule_type;
                existing.visual_spec_json = b.visual_spec.to_json();
                existing.compiled_regex = b.compiled_regex.clone();
                existing.number_format = b.number_format;
                existing.default_category_id = b.default_category_id;
                self.db.update_rule_local(&existing).map(|_| ())
            } else {
                Ok(())
            }
        } else {
            let priority = if b.rule_type == RuleType::Ignore { 10 } else { 50 };
            self.db
                .insert_rule(&NewParserRule {
                    package_id: pkg.clone(),
                    name: final_name,
                    priority,
                    rule_type: b.rule_type,
                    visual_spec_json: b.visual_spec.to_json(),
                    compiled_regex: b.compiled_regex.clone(),
                    number_format: b.number_format,
                    default_category_id: b.default_category_id,
                    enabled: true,
                    source: RuleSource::Local,
                    community_rule_id: None,
                    rule_version: 1,
                    upstream_hash: None,
                    is_locally_modified: false,
                })
                .map(|_| ())
        };

        match result {
            Ok(()) => {
                let stats = self.db.reparse_pending(Some(&pkg)).unwrap_or_default();
                self.builder = None;
                self.refresh_all();
                self.set_toast(
                    format!(
                        "Rule saved · {} parsed, {} ignored",
                        stats.parsed, stats.ignored
                    ),
                    BezelAccent::Verdigris,
                );
            }
            Err(err) => {
                self.set_toast(err.to_string(), BezelAccent::Danger);
            }
        }
    }

    pub fn reparse_all_pending(&mut self) {
        match self.db.reparse_pending(None) {
            Ok(stats) => {
                self.refresh_all();
                self.set_toast(
                    format!(
                        "Scanned {} · {} parsed · {} ignored",
                        stats.scanned, stats.parsed, stats.ignored
                    ),
                    BezelAccent::SilverBright,
                );
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    // ---------- Friends & Bill Splits (M3) ----------

    pub fn open_split_modal(&mut self, tx_id: i64) {
        let Some(tx) = self
            .transactions
            .iter()
            .find(|t| t.transaction.id == tx_id)
            .cloned()
        else {
            return;
        };
        if tx.transaction.direction != Direction::Expense {
            self.set_toast("Only expense transactions can be split", BezelAccent::Amber);
            return;
        }
        let mut selected = BTreeSet::new();
        let mut custom_inputs = Vec::new();
        let all_friends = self.db.list_friends(false).unwrap_or_default();

        for friend in &all_friends {
            let existing = tx
                .splits
                .iter()
                .find(|s| s.split.friend_id == friend.id && s.split.status == SplitStatus::Unpaid);
            let initial = if let Some(s) = existing {
                selected.insert(friend.id);
                format_plain_amount_minor(s.split.amount_minor, &tx.transaction.currency)
            } else {
                String::new()
            };
            custom_inputs.push((friend.id, TextEdit::new(initial)));
        }

        self.split_modal = Some(SplitModalState {
            transaction_id: tx.transaction.id,
            transaction_notes: tx.transaction.notes.clone(),
            total_amount_minor: tx.transaction.total_amount_minor,
            currency: tx.transaction.currency.clone(),
            mode: SplitMode::Equal,
            selected_friend_ids: selected,
            custom_inputs,
            error: None,
        });
    }

    pub fn compute_split_preview(modal: &SplitModalState) -> Result<(i64, Vec<(i64, i64)>), String> {
        if modal.selected_friend_ids.is_empty() {
            return Ok((modal.total_amount_minor, Vec::new()));
        }

        let mut shares = Vec::new();
        match modal.mode {
            SplitMode::Equal => {
                let people = modal.selected_friend_ids.len() as i64 + 1;
                let each = modal.total_amount_minor / people;
                for &fid in &modal.selected_friend_ids {
                    shares.push((fid, each));
                }
            }
            SplitMode::Custom => {
                for &fid in &modal.selected_friend_ids {
                    let raw = modal
                        .custom_inputs
                        .iter()
                        .find(|(id, _)| *id == fid)
                        .map(|(_, edit)| edit.text.as_str())
                        .unwrap_or("");
                    let minor = parse_user_amount_input(raw, &modal.currency)
                        .map_err(|_| "Enter a valid amount for each selected friend".to_string())?;
                    if minor <= 0 {
                        return Err("Each custom share must be greater than zero".into());
                    }
                    shares.push((fid, minor));
                }
            }
        }

        let friend_sum: i64 = shares.iter().map(|(_, amt)| *amt).sum();
        if friend_sum > modal.total_amount_minor {
            return Err("Friend shares exceed total bill".into());
        }
        let your_share = modal.total_amount_minor - friend_sum;
        Ok((your_share, shares))
    }

    pub fn save_split_modal(&mut self) {
        let Some(modal) = self.split_modal.as_mut() else {
            return;
        };
        match Self::compute_split_preview(modal) {
            Ok((your_share, shares)) => {
                let tx_id = modal.transaction_id;
                let currency = modal.currency.clone();
                match self.db.set_transaction_splits(tx_id, &shares) {
                    Ok(()) => {
                        self.split_modal = None;
                        self.refresh_all();
                        self.set_toast(
                            format!(
                                "Split saved · Your share is {}",
                                format_amount_minor(your_share, &currency)
                            ),
                            BezelAccent::Gold,
                        );
                    }
                    Err(err) => {
                        if let Some(m) = self.split_modal.as_mut() {
                            m.error = Some(err.to_string());
                        }
                    }
                }
            }
            Err(err) => {
                modal.error = Some(err);
            }
        }
    }

    pub fn add_friend_from_form(&mut self) {
        let name = self.new_friend_name.text.trim().to_string();
        let notes = self.new_friend_notes.text.trim().to_string();
        if name.is_empty() {
            self.set_toast("Enter a friend's name first", BezelAccent::Danger);
            return;
        }
        match self.db.create_friend(&name, &notes) {
            Ok(id) => {
                self.new_friend_name = TextEdit::new("");
                self.new_friend_notes = TextEdit::new("");
                self.show_add_friend = false;
                self.expanded_friend_id = Some(id);
                self.refresh_all();
                self.set_toast(format!("Added {name}"), BezelAccent::SilverBright);
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    pub fn mark_split_paid(&mut self, split_id: i64, friend_id: i64) {
        let now = Utc::now().timestamp_millis();
        match self.db.mark_split_paid(split_id, now) {
            Ok(()) => {
                self.verdigris_pulse_friend_id = Some(friend_id);
                self.verdigris_pulse_active = true;
                self.refresh_all();
                self.set_toast("Marked paid · Settled", BezelAccent::Verdigris);
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    pub fn mark_all_paid_for_friend(&mut self, friend_id: i64, friend_name: &str) {
        let now = Utc::now().timestamp_millis();
        match self.db.mark_all_friend_splits_paid(friend_id, now) {
            Ok(count) => {
                self.verdigris_pulse_friend_id = Some(friend_id);
                self.verdigris_pulse_active = true;
                self.refresh_all();
                self.set_toast(
                    format!("Settled {count} item(s) for {friend_name}"),
                    BezelAccent::Verdigris,
                );
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    pub fn open_link_repayment_modal(&mut self, friend_id: i64, friend_name: String) {
        let unpaid_splits = self
            .db
            .list_splits_for_friend(friend_id, Some(SplitStatus::Unpaid))
            .unwrap_or_default();
        let selected_split_ids = unpaid_splits.iter().map(|s| s.split.id).collect();
        let candidate_incomes = self.db.list_unlinked_income_transactions().unwrap_or_default();
        let selected_income_tx_id = candidate_incomes.first().map(|t| t.transaction.id);

        self.link_repayment_modal = Some(LinkRepaymentModal {
            friend_id,
            friend_name,
            unpaid_splits,
            selected_split_ids,
            candidate_incomes,
            selected_income_tx_id,
        });
    }

    pub fn confirm_link_repayment(&mut self) {
        let Some(modal) = self.link_repayment_modal.as_ref() else {
            return;
        };
        let Some(income_id) = modal.selected_income_tx_id else {
            self.set_toast("Select an incoming transfer to link", BezelAccent::Danger);
            return;
        };
        let split_ids: Vec<i64> = modal.selected_split_ids.iter().copied().collect();
        if split_ids.is_empty() {
            self.set_toast("Select at least one unpaid item", BezelAccent::Danger);
            return;
        }
        let fid = modal.friend_id;
        let now = Utc::now().timestamp_millis();
        match self.db.link_income_to_splits(income_id, &split_ids, now) {
            Ok(count) => {
                self.link_repayment_modal = None;
                self.verdigris_pulse_friend_id = Some(fid);
                self.verdigris_pulse_active = true;
                self.refresh_all();
                self.set_toast(
                    format!("Linked repayment · {count} split(s) settled (excluded from income)"),
                    BezelAccent::Verdigris,
                );
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    // ---------- Manual Transaction & Simulated Capture ----------

    pub fn open_manual_tx_modal(&mut self) {
        self.manual_tx_modal = Some(ManualTxModal {
            direction: Direction::Expense,
            amount_input: TextEdit::new(""),
            currency: self.active_currency.clone(),
            category_id: self.categories.first().map(|c| c.id),
            notes_input: TextEdit::new(""),
            error: None,
        });
    }

    pub fn save_manual_tx(&mut self) {
        let Some(modal) = self.manual_tx_modal.as_mut() else {
            return;
        };
        let minor = match parse_user_amount_input(&modal.amount_input.text, &modal.currency) {
            Ok(v) if v > 0 => v,
            _ => {
                modal.error = Some("Enter a valid positive amount (e.g. 45.000)".into());
                return;
            }
        };
        let notes = modal.notes_input.text.trim().to_string();
        let direction = modal.direction;
        let currency = modal.currency.clone();
        let category_id = modal.category_id;
        let now = Utc::now().timestamp_millis();

        match self.db.create_manual_transaction(
            now,
            direction,
            minor,
            &currency,
            category_id,
            if notes.is_empty() {
                "Manual entry"
            } else {
                &notes
            },
        ) {
            Ok(_) => {
                self.manual_tx_modal = None;
                self.refresh_all();
                self.set_toast("Transaction logged", BezelAccent::SilverBright);
            }
            Err(err) => {
                if let Some(m) = self.manual_tx_modal.as_mut() {
                    m.error = Some(err.to_string());
                }
            }
        }
    }

    pub fn open_simulate_modal(&mut self) {
        let pkg = self
            .watched_apps
            .first()
            .map(|a| a.package_id.clone())
            .unwrap_or_else(|| "com.bca".to_string());
        self.simulate_modal = Some(SimulateNotifModal {
            package_id: pkg,
            title_input: TextEdit::new("BCA mobile"),
            body_input: TextEdit::new("Transaksi QRIS Rp48.500 di Fore Coffee berhasil. Ref: 77102"),
        });
    }

    pub fn submit_simulated_notification(&mut self) {
        let Some(modal) = self.simulate_modal.take() else {
            return;
        };
        let pkg = modal.package_id;
        let title = modal.title_input.text.trim().to_string();
        let body = modal.body_input.text.trim().to_string();
        if title.is_empty() && body.is_empty() {
            self.set_toast("Enter notification text to capture", BezelAccent::Danger);
            return;
        }
        let now = Utc::now().timestamp_millis();
        if let Err(err) = self.db.insert_raw_notification(&pkg, &title, &body, now) {
            self.set_toast(err.to_string(), BezelAccent::Danger);
            return;
        }
        let stats = self.db.reparse_pending(Some(&pkg)).unwrap_or_default();
        self.refresh_all();
        if stats.parsed > 0 {
            self.set_toast("Captured & auto-parsed into Ledger", BezelAccent::Verdigris);
        } else if stats.ignored > 0 {
            self.set_toast("Captured & matched Ignore rule", BezelAccent::Silver);
        } else {
            self.set_toast("Captured into Inbox — tap to build a rule", BezelAccent::Amber);
        }
    }

    // ---------- Settings, Exports, Rule Packs & Android Bridge ----------

    pub fn toggle_watched_app(&mut self, package_id: &str, display_name: &str) {
        if let Some(existing) = self.watched_apps.iter().find(|a| a.package_id == package_id) {
            let _ = self.db.set_watched_app_enabled(package_id, !existing.enabled);
        } else {
            let _ = self.db.upsert_watched_app(&WatchedApp {
                package_id: package_id.to_string(),
                display_name: display_name.to_string(),
                enabled: true,
                default_currency: self.active_currency.clone(),
            });
        }
        self.refresh_all();
    }

    pub fn add_custom_watched_app(&mut self) {
        let pkg = self.new_app_pkg.text.trim().to_string();
        let name = self.new_app_name.text.trim().to_string();
        if pkg.is_empty() {
            self.set_toast("Enter an Android package ID (e.g. com.bca)", BezelAccent::Danger);
            return;
        }
        let display = if name.is_empty() { pkg.clone() } else { name };
        let _ = self.db.upsert_watched_app(&WatchedApp {
            package_id: pkg,
            display_name: display.clone(),
            enabled: true,
            default_currency: self.active_currency.clone(),
        });
        self.new_app_pkg = TextEdit::new("");
        self.new_app_name = TextEdit::new("");
        self.show_add_app = false;
        self.refresh_all();
        self.set_toast(format!("Watching {display}"), BezelAccent::SilverBright);
    }

    pub fn toggle_keep_alive(&mut self) {
        let next = !self.host_status.keep_alive_enabled;
        self.host_status.keep_alive_enabled = next;
        let _ = self
            .db
            .set_setting("android_keep_alive", if next { "1" } else { "0" });
        send_android_command(
            &self.data_dir,
            "set_keep_alive",
            serde_json::json!({ "enabled": next }),
        );
        self.set_toast(
            if next {
                "Silent keep-alive notification enabled"
            } else {
                "Silent keep-alive notification disabled"
            },
            BezelAccent::SilverBright,
        );
    }

    pub fn request_android_notification_settings(&mut self) {
        send_android_command(
            &self.data_dir,
            "open_notification_settings",
            serde_json::json!({}),
        );
        self.set_toast("Opening Android Notification Access", BezelAccent::SilverBright);
    }

    pub fn request_android_app_info(&mut self) {
        send_android_command(&self.data_dir, "open_app_info", serde_json::json!({}));
        self.set_toast("Opening App Info -> Allow restricted settings", BezelAccent::SilverBright);
    }

    pub fn dismiss_kill_banner(&mut self) {
        let ts = self.host_status.listener_exit_timestamp_ms;
        self.host_status.listener_killed = false;
        send_android_command(
            &self.data_dir,
            "dismiss_kill_banner",
            serde_json::json!({ "timestamp_ms": ts }),
        );
    }

    pub fn export_csv_to_disk(&mut self) -> Result<(PathBuf, String), String> {
        let csv = export_ledger_csv(&self.db).map_err(|e| e.to_string())?;
        let export_dir = self.data_dir.join("exports");
        let _ = std::fs::create_dir_all(&export_dir);
        let path = export_dir.join("silver-ledger.csv");
        std::fs::write(&path, &csv).map_err(|e| e.to_string())?;
        self.last_csv_export_preview = Some(csv.lines().take(6).collect::<Vec<_>>().join("\n"));
        Ok((path, csv))
    }

    pub fn open_export_pack_modal(&mut self, package_id: String) {
        let pack_id = format!(
            "local-{}",
            package_id.replace('.', "-")
        );
        match export_rule_pack(&self.db, &package_id, &pack_id, Some("local-export".into())) {
            Ok(pack) => {
                let json = serde_json::to_string_pretty(&pack).unwrap_or_default();
                let export_dir = self.data_dir.join("exports");
                let _ = std::fs::create_dir_all(&export_dir);
                let out_path = export_dir.join(format!("{pack_id}.silver-pack.json"));
                let _ = std::fs::write(&out_path, &json);
                self.pack_modal = Some(PackJsonModal {
                    is_import: false,
                    package_id,
                    json_input: TextEdit::new(json),
                    status_msg: Some(format!(
                        "Privacy-safe pack saved to {} ({} rules)",
                        out_path.display(),
                        pack.rules.len()
                    )),
                });
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }

    pub fn open_import_pack_modal(&mut self) {
        self.pack_modal = Some(PackJsonModal {
            is_import: true,
            package_id: String::new(),
            json_input: TextEdit::new(""),
            status_msg: Some("Paste a Silver Rule Pack v1 JSON payload below.".into()),
        });
    }

    pub fn run_import_pack_from_modal(&mut self) {
        let Some(modal) = self.pack_modal.as_mut() else {
            return;
        };
        let raw = modal.json_input.text.clone();
        match import_rule_pack_json(&self.db, &raw) {
            Ok(report) => {
                let msg = format!(
                    "Imported: {} new, {} updated, {} kept local override",
                    report.inserted, report.updated, report.skipped_locally_modified
                );
                self.pack_modal = None;
                self.refresh_all();
                self.set_toast(msg, BezelAccent::Verdigris);
            }
            Err(err) => {
                modal.status_msg = Some(format!("Import error: {err}"));
            }
        }
    }

    pub fn load_demo_dataset(&mut self) {
        match seed_demo_data(&self.db) {
            Ok(()) => {
                self.refresh_all();
                self.set_toast("Loaded realistic sample banking & split data", BezelAccent::Verdigris);
            }
            Err(err) => self.set_toast(err.to_string(), BezelAccent::Danger),
        }
    }
}
