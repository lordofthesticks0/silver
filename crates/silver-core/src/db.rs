use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

use crate::compiler::{compile_regex_checked, evaluate_regex, MatchPreview};
use crate::model::{
    BillSplit, BillSplitView, Category, CategorySpend, Direction, Friend, FriendBalanceSummary,
    LedgerSummary, NewParserRule, NotificationStatus, NumberFormat, ParserRule, RawNotification,
    RuleSource, RuleType, SplitStatus, Transaction, TransactionView, WatchedApp,
};
use crate::number::normalize_currency;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReparseStats {
    pub scanned: usize,
    pub parsed: usize,
    pub ignored: usize,
    pub unmatched: usize,
    pub created_transactions: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalPreviewRow {
    pub notification: RawNotification,
    pub preview: MatchPreview,
}

pub struct SilverDb {
    conn: Connection,
}

impl SilverDb {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        if let Some(parent) = path.as_ref().parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.configure_and_migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.configure_and_migrate()?;
        Ok(db)
    }

    fn configure_and_migrate(&self) -> Result<(), DbError> {
        // Cross-process safety: WAL mode + 5000ms busy timeout matches Kotlin SilverDbHelper.
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA busy_timeout = 5000;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS watched_apps (
                package_id TEXT PRIMARY KEY,
                display_name TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                default_currency TEXT NOT NULL DEFAULT 'IDR'
            );

            CREATE TABLE IF NOT EXISTS raw_notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                package_id TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                received_at INTEGER NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending'
            );

            CREATE INDEX IF NOT EXISTS idx_raw_notifications_pkg_status
            ON raw_notifications(package_id, status, received_at DESC);

            CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                icon TEXT NOT NULL DEFAULT 'tag',
                color_token TEXT NOT NULL DEFAULT 'silver'
            );

            CREATE TABLE IF NOT EXISTS parser_rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                package_id TEXT NOT NULL,
                name TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 100,
                rule_type TEXT NOT NULL,
                visual_spec_json TEXT NOT NULL,
                compiled_regex TEXT NOT NULL,
                number_format TEXT NOT NULL DEFAULT 'auto',
                default_category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                source TEXT NOT NULL DEFAULT 'local',
                community_rule_id TEXT,
                rule_version INTEGER NOT NULL DEFAULT 1,
                upstream_hash TEXT,
                is_locally_modified INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_parser_rules_pkg_priority
            ON parser_rules(package_id, enabled, priority ASC, id ASC);

            CREATE TABLE IF NOT EXISTS transactions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                raw_notification_id INTEGER UNIQUE REFERENCES raw_notifications(id) ON DELETE SET NULL,
                occurred_at INTEGER NOT NULL,
                direction TEXT NOT NULL,
                total_amount_minor INTEGER NOT NULL,
                currency TEXT NOT NULL DEFAULT 'IDR',
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                notes TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_transactions_occurred
            ON transactions(occurred_at DESC);

            CREATE TABLE IF NOT EXISTS friends (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                notes TEXT NOT NULL DEFAULT '',
                archived INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS bill_splits (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                friend_id INTEGER NOT NULL REFERENCES friends(id) ON DELETE CASCADE,
                amount_minor INTEGER NOT NULL,
                status TEXT NOT NULL DEFAULT 'unpaid',
                settled_by_transaction_id INTEGER REFERENCES transactions(id) ON DELETE SET NULL,
                settled_at INTEGER
            );

            CREATE INDEX IF NOT EXISTS idx_bill_splits_friend_status
            ON bill_splits(friend_id, status);
            "#,
        )?;

        self.seed_default_categories()?;
        Ok(())
    }

    fn seed_default_categories(&self) -> Result<(), DbError> {
        let defaults = [
            ("Food & Drink", "coffee", "silver"),
            ("Groceries", "basket", "silver"),
            ("Transport", "car", "silver"),
            ("Bills & Utilities", "bolt", "silver"),
            ("Shopping", "bag", "silver"),
            ("Entertainment", "ticket", "silver"),
            ("Health", "heart", "silver"),
            ("Transfer", "arrows", "silver"),
            ("Salary & Income", "wallet", "verdigris"),
            ("Other", "tag", "silver"),
        ];
        for (name, icon, color_token) in defaults {
            self.conn.execute(
                "INSERT OR IGNORE INTO categories (name, icon, color_token) VALUES (?1, ?2, ?3)",
                params![name, icon, color_token],
            )?;
        }
        Ok(())
    }

    // ---------- Settings ----------

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    // ---------- Watched Apps ----------

    pub fn list_watched_apps(&self) -> Result<Vec<WatchedApp>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT package_id, display_name, enabled, default_currency
             FROM watched_apps
             ORDER BY enabled DESC, LOWER(display_name) ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(WatchedApp {
                package_id: row.get(0)?,
                display_name: row.get(1)?,
                enabled: row.get::<_, i64>(2)? != 0,
                default_currency: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_watched_app(&self, app: &WatchedApp) -> Result<(), DbError> {
        let currency = normalize_currency(&app.default_currency);
        self.conn.execute(
            "INSERT INTO watched_apps (package_id, display_name, enabled, default_currency)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(package_id) DO UPDATE SET
               display_name = excluded.display_name,
               enabled = excluded.enabled,
               default_currency = excluded.default_currency",
            params![
                app.package_id,
                app.display_name,
                if app.enabled { 1 } else { 0 },
                currency,
            ],
        )?;
        Ok(())
    }

    pub fn set_watched_app_enabled(&self, package_id: &str, enabled: bool) -> Result<(), DbError> {
        self.conn.execute(
            "UPDATE watched_apps SET enabled = ?2 WHERE package_id = ?1",
            params![package_id, if enabled { 1 } else { 0 }],
        )?;
        Ok(())
    }

    pub fn default_currency_for_app(&self, package_id: &str) -> Result<String, DbError> {
        let found: Option<String> = self
            .conn
            .query_row(
                "SELECT default_currency FROM watched_apps WHERE package_id = ?1",
                params![package_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found.unwrap_or_else(|| crate::DEFAULT_CURRENCY.to_string()))
    }

    // ---------- Raw Notifications ----------

    pub fn insert_raw_notification(
        &self,
        package_id: &str,
        title: &str,
        body: &str,
        received_at: i64,
    ) -> Result<i64, DbError> {
        self.conn.execute(
            "INSERT INTO raw_notifications (package_id, title, body, received_at, status)
             VALUES (?1, ?2, ?3, ?4, 'pending')",
            params![package_id, title, body, received_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_raw_notifications(
        &self,
        package_filter: Option<&str>,
        status_filter: Option<NotificationStatus>,
    ) -> Result<Vec<RawNotification>, DbError> {
        let mut sql = String::from(
            "SELECT id, package_id, title, body, received_at, status FROM raw_notifications WHERE 1=1",
        );
        let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();
        if let Some(pkg) = package_filter {
            sql.push_str(" AND package_id = ?");
            params_vec.push(pkg.to_string().into());
        }
        if let Some(st) = status_filter {
            sql.push_str(" AND status = ?");
            params_vec.push(st.as_str().to_string().into());
        }
        sql.push_str(" ORDER BY received_at DESC, id DESC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params_vec), map_raw_notification)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn get_raw_notification(&self, id: i64) -> Result<Option<RawNotification>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, package_id, title, body, received_at, status
                 FROM raw_notifications WHERE id = ?1",
                params![id],
                map_raw_notification,
            )
            .optional()?)
    }

    pub fn set_notification_status(
        &self,
        id: i64,
        status: NotificationStatus,
    ) -> Result<(), DbError> {
        self.conn.execute(
            "UPDATE raw_notifications SET status = ?2 WHERE id = ?1",
            params![id, status.as_str()],
        )?;
        Ok(())
    }

    // ---------- Categories ----------

    pub fn list_categories(&self) -> Result<Vec<Category>, DbError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, icon, color_token FROM categories ORDER BY id ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                icon: row.get(2)?,
                color_token: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn find_category_by_name(&self, name: &str) -> Result<Option<Category>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, icon, color_token FROM categories WHERE LOWER(name) = LOWER(?1)",
                params![name],
                |row| {
                    Ok(Category {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        icon: row.get(2)?,
                        color_token: row.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn create_category(
        &self,
        name: &str,
        icon: &str,
        color_token: &str,
    ) -> Result<i64, DbError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(DbError::Validation("category name cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO categories (name, icon, color_token) VALUES (?1, ?2, ?3)",
            params![trimmed, icon, color_token],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    // ---------- Parser Rules ----------

    pub fn list_rules(&self, package_filter: Option<&str>) -> Result<Vec<ParserRule>, DbError> {
        let mut sql = String::from(
            "SELECT id, package_id, name, priority, rule_type, visual_spec_json, compiled_regex,
                    number_format, default_category_id, enabled, source, community_rule_id,
                    rule_version, upstream_hash, is_locally_modified
             FROM parser_rules",
        );
        let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();
        if let Some(pkg) = package_filter {
            sql.push_str(" WHERE package_id = ?");
            params_vec.push(pkg.to_string().into());
        }
        sql.push_str(" ORDER BY priority ASC, id ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params_vec), map_parser_rule)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn get_rule(&self, id: i64) -> Result<Option<ParserRule>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, package_id, name, priority, rule_type, visual_spec_json, compiled_regex,
                        number_format, default_category_id, enabled, source, community_rule_id,
                        rule_version, upstream_hash, is_locally_modified
                 FROM parser_rules WHERE id = ?1",
                params![id],
                map_parser_rule,
            )
            .optional()?)
    }

    pub fn find_rule_by_community_id(
        &self,
        package_id: &str,
        community_rule_id: &str,
    ) -> Result<Option<ParserRule>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, package_id, name, priority, rule_type, visual_spec_json, compiled_regex,
                        number_format, default_category_id, enabled, source, community_rule_id,
                        rule_version, upstream_hash, is_locally_modified
                 FROM parser_rules WHERE package_id = ?1 AND community_rule_id = ?2",
                params![package_id, community_rule_id],
                map_parser_rule,
            )
            .optional()?)
    }

    pub fn insert_rule(&self, rule: &NewParserRule) -> Result<i64, DbError> {
        compile_regex_checked(&rule.compiled_regex, rule.rule_type)
            .map_err(|e| DbError::Validation(e.to_string()))?;

        self.conn.execute(
            "INSERT INTO parser_rules (
                package_id, name, priority, rule_type, visual_spec_json, compiled_regex,
                number_format, default_category_id, enabled, source, community_rule_id,
                rule_version, upstream_hash, is_locally_modified
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                rule.package_id,
                rule.name,
                rule.priority,
                rule.rule_type.as_str(),
                rule.visual_spec_json,
                rule.compiled_regex,
                rule.number_format.as_str(),
                rule.default_category_id,
                if rule.enabled { 1 } else { 0 },
                rule.source.as_str(),
                rule.community_rule_id,
                rule.rule_version,
                rule.upstream_hash,
                if rule.is_locally_modified { 1 } else { 0 },
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Updates an existing rule. When editing a `community` rule locally, automatically flips
    /// `is_locally_modified = true` so future community pack imports never overwrite user tweaks.
    pub fn update_rule_local(&self, rule: &ParserRule) -> Result<(), DbError> {
        compile_regex_checked(&rule.compiled_regex, rule.rule_type)
            .map_err(|e| DbError::Validation(e.to_string()))?;

        let existing = self
            .get_rule(rule.id)?
            .ok_or_else(|| DbError::NotFound(format!("rule {}", rule.id)))?;

        let modified = existing.is_locally_modified
            || (existing.source == RuleSource::Community
                && (existing.visual_spec_json != rule.visual_spec_json
                    || existing.compiled_regex != rule.compiled_regex
                    || existing.rule_type != rule.rule_type
                    || existing.number_format != rule.number_format
                    || existing.name != rule.name));

        self.conn.execute(
            "UPDATE parser_rules SET
                name = ?2,
                priority = ?3,
                rule_type = ?4,
                visual_spec_json = ?5,
                compiled_regex = ?6,
                number_format = ?7,
                default_category_id = ?8,
                enabled = ?9,
                is_locally_modified = ?10
             WHERE id = ?1",
            params![
                rule.id,
                rule.name,
                rule.priority,
                rule.rule_type.as_str(),
                rule.visual_spec_json,
                rule.compiled_regex,
                rule.number_format.as_str(),
                rule.default_category_id,
                if rule.enabled { 1 } else { 0 },
                if modified { 1 } else { 0 },
            ],
        )?;
        Ok(())
    }

    /// Updates a community rule from an upstream pack (only called when `!is_locally_modified`).
    pub fn update_rule_from_upstream(
        &self,
        id: i64,
        rule: &NewParserRule,
    ) -> Result<(), DbError> {
        compile_regex_checked(&rule.compiled_regex, rule.rule_type)
            .map_err(|e| DbError::Validation(e.to_string()))?;
        self.conn.execute(
            "UPDATE parser_rules SET
                name = ?2,
                priority = ?3,
                rule_type = ?4,
                visual_spec_json = ?5,
                compiled_regex = ?6,
                number_format = ?7,
                rule_version = ?8,
                upstream_hash = ?9
             WHERE id = ?1",
            params![
                id,
                rule.name,
                rule.priority,
                rule.rule_type.as_str(),
                rule.visual_spec_json,
                rule.compiled_regex,
                rule.number_format.as_str(),
                rule.rule_version,
                rule.upstream_hash,
            ],
        )?;
        Ok(())
    }

    pub fn delete_rule(&self, id: i64) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM parser_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---------- Live Historical Preview & Retroactive Re-parsing ----------

    pub fn preview_rule_against_package(
        &self,
        package_id: &str,
        pattern: &str,
        rule_type: RuleType,
        number_format: NumberFormat,
    ) -> Result<Vec<HistoricalPreviewRow>, DbError> {
        let re = compile_regex_checked(pattern, rule_type)
            .map_err(|e| DbError::Validation(e.to_string()))?;
        let default_currency = self.default_currency_for_app(package_id)?;
        let rows = self.list_raw_notifications(Some(package_id), None)?;
        Ok(rows
            .into_iter()
            .map(|notification| {
                let text = notification.combined_text();
                let preview =
                    evaluate_regex(&re, rule_type, number_format, &default_currency, &text);
                HistoricalPreviewRow {
                    notification,
                    preview,
                }
            })
            .collect())
    }

    /// Runs enabled parser rules over all `pending` and `unmatched` notifications
    /// (for one package or all packages), creating normalized transactions atomically.
    pub fn reparse_pending(
        &self,
        package_filter: Option<&str>,
    ) -> Result<ReparseStats, DbError> {
        let mut stats = ReparseStats::default();
        let all_rules = self.list_rules(package_filter)?;
        let mut compiled_by_pkg: BTreeMap<String, Vec<(ParserRule, regex::Regex)>> = BTreeMap::new();

        for rule in all_rules {
            if !rule.enabled {
                continue;
            }
            if let Ok(re) = compile_regex_checked(&rule.compiled_regex, rule.rule_type) {
                compiled_by_pkg
                    .entry(rule.package_id.clone())
                    .or_default()
                    .push((rule, re));
            }
        }

        let notifications: Vec<RawNotification> = self
            .list_raw_notifications(package_filter, None)?
            .into_iter()
            .filter(|n| {
                matches!(
                    n.status,
                    NotificationStatus::Pending | NotificationStatus::Unmatched
                )
            })
            .collect();

        for notif in notifications {
            stats.scanned += 1;
            let Some(rules) = compiled_by_pkg.get(&notif.package_id) else {
                // Keep pending when no rules exist for the app yet.
                continue;
            };
            let default_currency = self.default_currency_for_app(&notif.package_id)?;
            let text = notif.combined_text();

            let mut matched_any = false;
            for (rule, re) in rules {
                let outcome = evaluate_regex(
                    re,
                    rule.rule_type,
                    rule.number_format,
                    &default_currency,
                    &text,
                );
                if !outcome.matched {
                    continue;
                }
                matched_any = true;
                match rule.rule_type {
                    RuleType::Ignore => {
                        self.set_notification_status(notif.id, NotificationStatus::Ignored)?;
                        stats.ignored += 1;
                    }
                    other => {
                        if let (Some(direction), Some(amount_minor)) =
                            (other.to_direction(), outcome.amount_minor)
                        {
                            let currency = outcome
                                .currency
                                .unwrap_or_else(|| default_currency.clone());
                            let note = derive_note_from_notification(&notif, &rule.name);
                            let inserted = self.insert_parsed_transaction(
                                notif.id,
                                notif.received_at,
                                direction,
                                amount_minor,
                                &currency,
                                rule.default_category_id,
                                &note,
                            )?;
                            self.set_notification_status(notif.id, NotificationStatus::Parsed)?;
                            stats.parsed += 1;
                            if inserted {
                                stats.created_transactions += 1;
                            }
                        } else {
                            self.set_notification_status(notif.id, NotificationStatus::Unmatched)?;
                            stats.unmatched += 1;
                        }
                    }
                }
                break;
            }

            if !matched_any {
                self.set_notification_status(notif.id, NotificationStatus::Unmatched)?;
                stats.unmatched += 1;
            }
        }

        Ok(stats)
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_parsed_transaction(
        &self,
        raw_notification_id: i64,
        occurred_at: i64,
        direction: Direction,
        total_amount_minor: i64,
        currency: &str,
        category_id: Option<i64>,
        notes: &str,
    ) -> Result<bool, DbError> {
        let changed = self.conn.execute(
            "INSERT OR IGNORE INTO transactions (
                raw_notification_id, occurred_at, direction, total_amount_minor,
                currency, category_id, notes
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                raw_notification_id,
                occurred_at,
                direction.as_str(),
                total_amount_minor,
                normalize_currency(currency),
                category_id,
                notes,
            ],
        )?;
        Ok(changed > 0)
    }

    // ---------- Transactions ----------

    pub fn create_manual_transaction(
        &self,
        occurred_at: i64,
        direction: Direction,
        total_amount_minor: i64,
        currency: &str,
        category_id: Option<i64>,
        notes: &str,
    ) -> Result<i64, DbError> {
        if total_amount_minor <= 0 {
            return Err(DbError::Validation("amount must be greater than zero".into()));
        }
        self.conn.execute(
            "INSERT INTO transactions (
                raw_notification_id, occurred_at, direction, total_amount_minor,
                currency, category_id, notes
             ) VALUES (NULL, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                occurred_at,
                direction.as_str(),
                total_amount_minor,
                normalize_currency(currency),
                category_id,
                notes.trim(),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_transaction(&self, id: i64) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_transactions_enriched(&self) -> Result<Vec<TransactionView>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT
                t.id, t.raw_notification_id, t.occurred_at, t.direction,
                t.total_amount_minor, t.currency, t.category_id, t.notes,
                c.name AS category_name,
                w.display_name AS app_name,
                COALESCE((SELECT SUM(bs.amount_minor) FROM bill_splits bs WHERE bs.transaction_id = t.id), 0) AS friend_splits_total,
                COALESCE((SELECT SUM(bs2.amount_minor) FROM bill_splits bs2 WHERE bs2.settled_by_transaction_id = t.id), 0) AS linked_repayment
             FROM transactions t
             LEFT JOIN categories c ON c.id = t.category_id
             LEFT JOIN raw_notifications rn ON rn.id = t.raw_notification_id
             LEFT JOIN watched_apps w ON w.package_id = rn.package_id
             ORDER BY t.occurred_at DESC, t.id DESC",
        )?;

        let mut rows_out = Vec::new();
        let iter = stmt.query_map([], |row| {
            let dir_str: String = row.get(3)?;
            let direction = Direction::parse(&dir_str).unwrap_or(Direction::Expense);
            let total_amount_minor: i64 = row.get(4)?;
            let friend_splits_total_minor: i64 = row.get(10)?;
            let linked_repayment_minor: i64 = row.get(11)?;
            let net_amount_minor = match direction {
                Direction::Expense => (total_amount_minor - friend_splits_total_minor).max(0),
                Direction::Income => (total_amount_minor - linked_repayment_minor).max(0),
                Direction::Transfer => total_amount_minor,
            };
            Ok(TransactionView {
                transaction: Transaction {
                    id: row.get(0)?,
                    raw_notification_id: row.get(1)?,
                    occurred_at: row.get(2)?,
                    direction,
                    total_amount_minor,
                    currency: row.get(5)?,
                    category_id: row.get(6)?,
                    notes: row.get(7)?,
                },
                category_name: row.get(8)?,
                app_name: row.get(9)?,
                friend_splits_total_minor,
                net_amount_minor,
                linked_repayment_minor,
                splits: Vec::new(),
            })
        })?;

        for item in iter {
            let mut tx = item?;
            tx.splits = self.list_splits_for_transaction(tx.transaction.id)?;
            rows_out.push(tx);
        }
        Ok(rows_out)
    }

    pub fn list_unlinked_income_transactions(&self) -> Result<Vec<TransactionView>, DbError> {
        let all = self.list_transactions_enriched()?;
        Ok(all
            .into_iter()
            .filter(|t| {
                t.transaction.direction == Direction::Income
                    && t.transaction.total_amount_minor > t.linked_repayment_minor
            })
            .collect())
    }

    // ---------- Friends & Bill Splits ----------

    pub fn list_friends(&self, include_archived: bool) -> Result<Vec<Friend>, DbError> {
        let sql = if include_archived {
            "SELECT id, name, notes, archived FROM friends ORDER BY archived ASC, LOWER(name) ASC"
        } else {
            "SELECT id, name, notes, archived FROM friends WHERE archived = 0 ORDER BY LOWER(name) ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], |row| {
            Ok(Friend {
                id: row.get(0)?,
                name: row.get(1)?,
                notes: row.get(2)?,
                archived: row.get::<_, i64>(3)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn create_friend(&self, name: &str, notes: &str) -> Result<i64, DbError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(DbError::Validation("friend name cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO friends (name, notes, archived) VALUES (?1, ?2, 0)",
            params![trimmed, notes.trim()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn set_friend_archived(&self, friend_id: i64, archived: bool) -> Result<(), DbError> {
        self.conn.execute(
            "UPDATE friends SET archived = ?2 WHERE id = ?1",
            params![friend_id, if archived { 1 } else { 0 }],
        )?;
        Ok(())
    }

    /// Replaces the splits attached to `transaction_id` (validating that friend shares do not
    /// exceed `total_amount_minor`). Preserves already-settled splits for unchanged friends or
    /// sets fresh unpaid shares cleanly.
    pub fn set_transaction_splits(
        &self,
        transaction_id: i64,
        splits: &[(i64, i64)],
    ) -> Result<(), DbError> {
        let (dir_str, total_minor): (String, i64) = self
            .conn
            .query_row(
                "SELECT direction, total_amount_minor FROM transactions WHERE id = ?1",
                params![transaction_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| DbError::NotFound(format!("transaction {transaction_id}")))?;

        if Direction::parse(&dir_str) != Some(Direction::Expense) {
            return Err(DbError::Validation(
                "only expense transactions can be split with friends".into(),
            ));
        }

        let mut total_friend_shares: i64 = 0;
        for &(_, amount_minor) in splits {
            if amount_minor <= 0 {
                return Err(DbError::Validation(
                    "each friend split share must be positive".into(),
                ));
            }
            total_friend_shares = total_friend_shares
                .checked_add(amount_minor)
                .ok_or_else(|| DbError::Validation("split sum overflow".into()))?;
        }

        if total_friend_shares > total_minor {
            return Err(DbError::Validation(
                "friend shares cannot exceed the total bill amount".into(),
            ));
        }

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM bill_splits WHERE transaction_id = ?1 AND status = 'unpaid'",
            params![transaction_id],
        )?;
        for &(friend_id, amount_minor) in splits {
            tx.execute(
                "INSERT INTO bill_splits (transaction_id, friend_id, amount_minor, status)
                 VALUES (?1, ?2, ?3, 'unpaid')",
                params![transaction_id, friend_id, amount_minor],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_splits_for_transaction(
        &self,
        transaction_id: i64,
    ) -> Result<Vec<BillSplitView>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT bs.id, bs.transaction_id, bs.friend_id, bs.amount_minor, bs.status,
                    bs.settled_by_transaction_id, bs.settled_at,
                    f.name, t.notes, t.occurred_at, t.currency
             FROM bill_splits bs
             JOIN friends f ON f.id = bs.friend_id
             JOIN transactions t ON t.id = bs.transaction_id
             WHERE bs.transaction_id = ?1
             ORDER BY bs.id ASC",
        )?;
        let rows = stmt.query_map(params![transaction_id], map_bill_split_view)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_splits_for_friend(
        &self,
        friend_id: i64,
        status_filter: Option<SplitStatus>,
    ) -> Result<Vec<BillSplitView>, DbError> {
        let mut sql = String::from(
            "SELECT bs.id, bs.transaction_id, bs.friend_id, bs.amount_minor, bs.status,
                    bs.settled_by_transaction_id, bs.settled_at,
                    f.name, t.notes, t.occurred_at, t.currency
             FROM bill_splits bs
             JOIN friends f ON f.id = bs.friend_id
             JOIN transactions t ON t.id = bs.transaction_id
             WHERE bs.friend_id = ?1",
        );
        let mut params_vec: Vec<rusqlite::types::Value> = vec![friend_id.into()];
        if let Some(st) = status_filter {
            sql.push_str(" AND bs.status = ?2");
            params_vec.push(st.as_str().to_string().into());
        }
        sql.push_str(" ORDER BY t.occurred_at DESC, bs.id DESC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params_vec), map_bill_split_view)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn mark_split_paid(&self, split_id: i64, settled_at: i64) -> Result<(), DbError> {
        let updated = self.conn.execute(
            "UPDATE bill_splits
             SET status = 'settled', settled_at = ?2
             WHERE id = ?1",
            params![split_id, settled_at],
        )?;
        if updated == 0 {
            return Err(DbError::NotFound(format!("split {split_id}")));
        }
        Ok(())
    }

    pub fn mark_all_friend_splits_paid(
        &self,
        friend_id: i64,
        settled_at: i64,
    ) -> Result<usize, DbError> {
        let count = self.conn.execute(
            "UPDATE bill_splits
             SET status = 'settled', settled_at = ?2
             WHERE friend_id = ?1 AND status = 'unpaid'",
            params![friend_id, settled_at],
        )?;
        Ok(count)
    }

    /// Links an incoming `Income` transaction to one or more unpaid splits so they settle
    /// without inflating true personal income totals.
    pub fn link_income_to_splits(
        &self,
        income_tx_id: i64,
        split_ids: &[i64],
        settled_at: i64,
    ) -> Result<usize, DbError> {
        if split_ids.is_empty() {
            return Ok(0);
        }
        let dir_str: String = self
            .conn
            .query_row(
                "SELECT direction FROM transactions WHERE id = ?1",
                params![income_tx_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| DbError::NotFound(format!("transaction {income_tx_id}")))?;
        if Direction::parse(&dir_str) != Some(Direction::Income) {
            return Err(DbError::Validation(
                "only Income transactions can be linked as friend repayments".into(),
            ));
        }

        let tx = self.conn.unchecked_transaction()?;
        let mut count = 0usize;
        for &split_id in split_ids {
            let changed = tx.execute(
                "UPDATE bill_splits
                 SET status = 'settled',
                     settled_by_transaction_id = ?2,
                     settled_at = ?3
                 WHERE id = ?1 AND status = 'unpaid'",
                params![split_id, income_tx_id, settled_at],
            )?;
            count += changed;
        }
        tx.commit()?;
        Ok(count)
    }

    /// Per-friend balance summary (`Owes you` / `Settled`).
    pub fn list_friend_balances(
        &self,
        default_currency: &str,
    ) -> Result<Vec<FriendBalanceSummary>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT
                f.id, f.name, f.notes, f.archived,
                COALESCE(SUM(CASE WHEN bs.status = 'unpaid' THEN bs.amount_minor ELSE 0 END), 0) AS owes_you_minor,
                COALESCE(SUM(CASE WHEN bs.status = 'unpaid' THEN 1 ELSE 0 END), 0) AS unpaid_count,
                COALESCE(SUM(CASE WHEN bs.status = 'settled' THEN bs.amount_minor ELSE 0 END), 0) AS settled_total_minor,
                COALESCE(SUM(CASE WHEN bs.status = 'settled' THEN 1 ELSE 0 END), 0) AS settled_count,
                COALESCE(MAX(t.currency), ?1) AS currency
             FROM friends f
             LEFT JOIN bill_splits bs ON bs.friend_id = f.id
             LEFT JOIN transactions t ON t.id = bs.transaction_id
             WHERE f.archived = 0
             GROUP BY f.id
             ORDER BY owes_you_minor DESC, LOWER(f.name) ASC",
        )?;
        let rows = stmt.query_map(params![normalize_currency(default_currency)], |row| {
            Ok(FriendBalanceSummary {
                friend: Friend {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    notes: row.get(2)?,
                    archived: row.get::<_, i64>(3)? != 0,
                },
                owes_you_minor: row.get(4)?,
                unpaid_count: row.get::<_, i64>(5)? as usize,
                settled_total_minor: row.get(6)?,
                settled_count: row.get::<_, i64>(7)? as usize,
                currency: row.get(8)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    // ---------- Core Balance Queries (Spec Section 7) ----------

    /// Computes honest personal spending, friend receivables, and true personal income
    /// (excluding repaid friend splits from income).
    pub fn ledger_summary(
        &self,
        currency: &str,
        since_ms: Option<i64>,
    ) -> Result<LedgerSummary, DbError> {
        let currency = normalize_currency(currency);
        let since = since_ms.unwrap_or(0);

        let (gross_expense_minor, friend_splits_minor): (i64, i64) = self.conn.query_row(
            "SELECT
                COALESCE(SUM(t.total_amount_minor), 0),
                COALESCE(SUM((SELECT COALESCE(SUM(bs.amount_minor), 0) FROM bill_splits bs WHERE bs.transaction_id = t.id)), 0)
             FROM transactions t
             WHERE t.direction = 'expense'
               AND t.currency = ?1
               AND t.occurred_at >= ?2",
            params![currency, since],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let net_personal_expense_minor = (gross_expense_minor - friend_splits_minor).max(0);

        let total_owed_to_you_minor: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(bs.amount_minor), 0)
             FROM bill_splits bs
             JOIN transactions t ON t.id = bs.transaction_id
             WHERE bs.status = 'unpaid' AND t.currency = ?1",
            params![currency],
            |row| row.get(0),
        )?;

        let (gross_income_minor, repayment_income_minor): (i64, i64) = self.conn.query_row(
            "SELECT
                COALESCE(SUM(t.total_amount_minor), 0),
                COALESCE(SUM((SELECT COALESCE(SUM(bs.amount_minor), 0) FROM bill_splits bs WHERE bs.settled_by_transaction_id = t.id)), 0)
             FROM transactions t
             WHERE t.direction = 'income'
               AND t.currency = ?1
               AND t.occurred_at >= ?2",
            params![currency, since],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let true_personal_income_minor = (gross_income_minor - repayment_income_minor).max(0);

        let transfer_minor: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(total_amount_minor), 0)
             FROM transactions
             WHERE direction = 'transfer'
               AND currency = ?1
               AND occurred_at >= ?2",
            params![currency, since],
            |row| row.get(0),
        )?;

        let mut cat_stmt = self.conn.prepare(
            "SELECT
                t.category_id,
                COALESCE(c.name, 'Uncategorized') AS category_name,
                COALESCE(SUM(MAX(0, t.total_amount_minor - COALESCE((SELECT SUM(bs.amount_minor) FROM bill_splits bs WHERE bs.transaction_id = t.id), 0))), 0) AS net_amount,
                COUNT(*) AS tx_count
             FROM transactions t
             LEFT JOIN categories c ON c.id = t.category_id
             WHERE t.direction = 'expense'
               AND t.currency = ?1
               AND t.occurred_at >= ?2
             GROUP BY t.category_id, category_name
             ORDER BY net_amount DESC",
        )?;
        let by_category = cat_stmt
            .query_map(params![currency, since], |row| {
                Ok(CategorySpend {
                    category_id: row.get(0)?,
                    category_name: row.get(1)?,
                    net_amount_minor: row.get(2)?,
                    transaction_count: row.get::<_, i64>(3)? as usize,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(LedgerSummary {
            currency,
            gross_expense_minor,
            friend_splits_minor,
            net_personal_expense_minor,
            total_owed_to_you_minor,
            gross_income_minor,
            repayment_income_minor,
            true_personal_income_minor,
            transfer_minor,
            by_category,
        })
    }
}

fn derive_note_from_notification(notif: &RawNotification, rule_name: &str) -> String {
    let body = notif.body.trim();
    if !body.is_empty() {
        let clipped: String = body.chars().take(96).collect();
        clipped
    } else if !notif.title.trim().is_empty() {
        notif.title.trim().chars().take(96).collect()
    } else {
        rule_name.to_string()
    }
}

fn map_raw_notification(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawNotification> {
    let status_str: String = row.get(5)?;
    Ok(RawNotification {
        id: row.get(0)?,
        package_id: row.get(1)?,
        title: row.get(2)?,
        body: row.get(3)?,
        received_at: row.get(4)?,
        status: NotificationStatus::parse(&status_str).unwrap_or(NotificationStatus::Pending),
    })
}

fn map_parser_rule(row: &rusqlite::Row<'_>) -> rusqlite::Result<ParserRule> {
    let rule_type_s: String = row.get(4)?;
    let num_fmt_s: String = row.get(7)?;
    let source_s: String = row.get(10)?;
    Ok(ParserRule {
        id: row.get(0)?,
        package_id: row.get(1)?,
        name: row.get(2)?,
        priority: row.get(3)?,
        rule_type: RuleType::parse(&rule_type_s).unwrap_or(RuleType::Expense),
        visual_spec_json: row.get(5)?,
        compiled_regex: row.get(6)?,
        number_format: NumberFormat::parse(&num_fmt_s).unwrap_or(NumberFormat::Auto),
        default_category_id: row.get(8)?,
        enabled: row.get::<_, i64>(9)? != 0,
        source: RuleSource::parse(&source_s).unwrap_or(RuleSource::Local),
        community_rule_id: row.get(11)?,
        rule_version: row.get(12)?,
        upstream_hash: row.get(13)?,
        is_locally_modified: row.get::<_, i64>(14)? != 0,
    })
}

fn map_bill_split_view(row: &rusqlite::Row<'_>) -> rusqlite::Result<BillSplitView> {
    let status_str: String = row.get(4)?;
    Ok(BillSplitView {
        split: BillSplit {
            id: row.get(0)?,
            transaction_id: row.get(1)?,
            friend_id: row.get(2)?,
            amount_minor: row.get(3)?,
            status: SplitStatus::parse(&status_str).unwrap_or(SplitStatus::Unpaid),
            settled_by_transaction_id: row.get(5)?,
            settled_at: row.get(6)?,
        },
        friend_name: row.get(7)?,
        transaction_notes: row.get(8)?,
        transaction_occurred_at: row.get(9)?,
        transaction_currency: row.get(10)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::compile_visual_spec;
    use crate::model::{TokenRole, VisualSpec};

    #[test]
    fn honest_spending_splits_and_repayment_linking_math() {
        let db = SilverDb::open_in_memory().unwrap();
        let food = db.find_category_by_name("Food & Drink").unwrap().unwrap();
        let budi = db.create_friend("Budi", "Coworker").unwrap();
        let sinta = db.create_friend("Sinta", "").unwrap();

        // You pay Rp 120.000 dinner split 3 ways: 40.000 yours, 40.000 Budi, 40.000 Sinta.
        let dinner_id = db
            .create_manual_transaction(
                1_700_000_000_000,
                Direction::Expense,
                12_000_000,
                "IDR",
                Some(food.id),
                "Group dinner at Sate Senayan",
            )
            .unwrap();
        db.set_transaction_splits(dinner_id, &[(budi, 4_000_000), (sinta, 4_000_000)])
            .unwrap();

        let summary = db.ledger_summary("IDR", None).unwrap();
        assert_eq!(summary.gross_expense_minor, 12_000_000);
        assert_eq!(summary.friend_splits_minor, 8_000_000);
        assert_eq!(summary.net_personal_expense_minor, 4_000_000);
        assert_eq!(summary.total_owed_to_you_minor, 8_000_000);

        // Budi transfers Rp 40.000 back as an incoming notification/income transaction.
        let repay_tx = db
            .create_manual_transaction(
                1_700_000_100_000,
                Direction::Income,
                4_000_000,
                "IDR",
                None,
                "Transfer masuk dari Budi",
            )
            .unwrap();
        let budi_splits = db
            .list_splits_for_friend(budi, Some(SplitStatus::Unpaid))
            .unwrap();
        assert_eq!(budi_splits.len(), 1);

        db.link_income_to_splits(repay_tx, &[budi_splits[0].split.id], 1_700_000_200_000)
            .unwrap();

        // Budi now owes 0, Sinta still owes 40.000, and true personal income is 0 (repayment excluded!).
        let summary_after = db.ledger_summary("IDR", None).unwrap();
        assert_eq!(summary_after.total_owed_to_you_minor, 4_000_000);
        assert_eq!(summary_after.gross_income_minor, 4_000_000);
        assert_eq!(summary_after.repayment_income_minor, 4_000_000);
        assert_eq!(summary_after.true_personal_income_minor, 0);
    }

    #[test]
    fn retroactive_reparse_parses_payments_and_ignores_promos() {
        let db = SilverDb::open_in_memory().unwrap();
        db.upsert_watched_app(&WatchedApp {
            package_id: "com.gojek.app".into(),
            display_name: "GoPay".into(),
            enabled: true,
            default_currency: "IDR".into(),
        })
        .unwrap();

        db.insert_raw_notification(
            "com.gojek.app",
            "GoPay",
            "Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291",
            1_700_000_000_000,
        )
        .unwrap();
        db.insert_raw_notification(
            "com.gojek.app",
            "GoPay Promo",
            "Promo Cashback Rp50.000! Klaim hari ini.",
            1_700_000_010_000,
        )
        .unwrap();
        db.insert_raw_notification(
            "com.gojek.app",
            "GoPay",
            "Pembayaran Rp120.000 di Indomaret berhasil. Ref: 99102",
            1_700_000_020_000,
        )
        .unwrap();

        let mut spec = VisualSpec::from_text("Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291");
        spec.set_role(0, TokenRole::Anchor);
        spec.set_role(1, TokenRole::Anchor);
        spec.set_role(2, TokenRole::Amount);
        spec.set_role(6, TokenRole::Anchor);
        let compiled = compile_visual_spec(&spec, RuleType::Expense).unwrap();

        db.insert_rule(&NewParserRule {
            package_id: "com.gojek.app".into(),
            name: "GoPay Payment".into(),
            priority: 10,
            rule_type: RuleType::Expense,
            visual_spec_json: spec.to_json(),
            compiled_regex: compiled,
            number_format: NumberFormat::DotThousandsCommaDecimal,
            default_category_id: None,
            enabled: true,
            source: RuleSource::Local,
            community_rule_id: None,
            rule_version: 1,
            upstream_hash: None,
            is_locally_modified: false,
        })
        .unwrap();

        let mut promo_spec = VisualSpec::from_text("Promo Cashback Rp50.000!");
        promo_spec.set_role(0, TokenRole::Anchor);
        promo_spec.set_role(1, TokenRole::Anchor);
        let promo_re = compile_visual_spec(&promo_spec, RuleType::Ignore).unwrap();

        db.insert_rule(&NewParserRule {
            package_id: "com.gojek.app".into(),
            name: "Ignore Promo Cashback".into(),
            priority: 5,
            rule_type: RuleType::Ignore,
            visual_spec_json: promo_spec.to_json(),
            compiled_regex: promo_re,
            number_format: NumberFormat::Auto,
            default_category_id: None,
            enabled: true,
            source: RuleSource::Local,
            community_rule_id: None,
            rule_version: 1,
            upstream_hash: None,
            is_locally_modified: false,
        })
        .unwrap();

        let stats = db.reparse_pending(Some("com.gojek.app")).unwrap();
        assert_eq!(stats.scanned, 3);
        assert_eq!(stats.parsed, 2);
        assert_eq!(stats.ignored, 1);
        assert_eq!(stats.created_transactions, 2);

        let summary = db.ledger_summary("IDR", None).unwrap();
        assert_eq!(summary.net_personal_expense_minor, 15_500_000);
    }
}
