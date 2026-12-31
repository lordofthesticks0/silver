//! Crisp geometric 24x24 SVG icon catalog for Silver.
//!
//! Uses `rune::Icon::svg` (`const fn`) so icons rasterize sharply at any DPI
//! and tint cleanly via `.color(...)`.

use rune::Icon;

// ---------- Bottom Navigation ----------

pub static NAV_SPEND: Icon = Icon::svg(
    "nav_spend",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6" width="18" height="13" rx="3"/><path d="M3 10h18"/><circle cx="16.5" cy="14.5" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
);

pub static NAV_INBOX: Icon = Icon::svg(
    "nav_inbox",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13V7a3 3 0 0 1 3-3h10a3 3 0 0 1 3 3v6"/><path d="M4 13h4.5l1.5 2.5h4l1.5-2.5H20v4a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3v-4Z"/></svg>"#,
);

pub static NAV_FRIENDS: Icon = Icon::svg(
    "nav_friends",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="9.5" cy="8.5" r="3.2"/><path d="M3.5 19c.6-3 3-4.8 6-4.8s5.4 1.8 6 4.8"/><circle cx="17" cy="9.5" r="2.3"/><path d="M16.5 14.5c2 .3 3.6 1.7 4 4"/></svg>"#,
);

pub static NAV_SETTINGS: Icon = Icon::svg(
    "nav_settings",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16"/><circle cx="9" cy="7" r="2.2" fill="currentColor"/><path d="M4 12h16"/><circle cx="15.5" cy="12" r="2.2" fill="currentColor"/><path d="M4 17h16"/><circle cx="10.5" cy="17" r="2.2" fill="currentColor"/></svg>"#,
);

// ---------- Actions & Chrome ----------

pub static PLUS: Icon = Icon::svg(
    "plus",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>"#,
);

pub static CLOSE: Icon = Icon::svg(
    "close",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>"#,
);

pub static BACK: Icon = Icon::svg(
    "back",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6l-6 6 6 6"/></svg>"#,
);

pub static CHEVRON_RIGHT: Icon = Icon::svg(
    "chevron_right",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6"/></svg>"#,
);

pub static CHEVRON_DOWN: Icon = Icon::svg(
    "chevron_down",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>"#,
);

pub static CHECK: Icon = Icon::svg(
    "check",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"#,
);

pub static INFO: Icon = Icon::svg(
    "info",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><circle cx="12" cy="7.8" r="0.9" fill="currentColor" stroke="none"/></svg>"#,
);

pub static ALERT: Icon = Icon::svg(
    "alert",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5L21 19.5H3L12 3.5Z"/><path d="M12 9.5v4.5"/><circle cx="12" cy="16.8" r="0.9" fill="currentColor" stroke="none"/></svg>"#,
);

pub static COPY: Icon = Icon::svg(
    "copy",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"#,
);

pub static EDIT: Icon = Icon::svg(
    "edit",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15.5 4.5l4 4L8 20H4v-4L15.5 4.5Z"/></svg>"#,
);

pub static CODE: Icon = Icon::svg(
    "code",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14"/></svg>"#,
);

pub static SPLIT: Icon = Icon::svg(
    "split",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="7" cy="7" r="2.5"/><circle cx="17" cy="17" r="2.5"/><path d="M18 6L6 18"/></svg>"#,
);

pub static SPARKLES: Icon = Icon::svg(
    "sparkles",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z"/></svg>"#,
);

pub static REFRESH: Icon = Icon::svg(
    "refresh",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v5h-5"/></svg>"#,
);

pub static MERGE: Icon = Icon::svg(
    "merge",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 6l4 4 4-4M12 10v8M5 12h14"/></svg>"#,
);

// ---------- Category Glyphs ----------

pub static CAT_FOOD: Icon = Icon::svg(
    "cat_food",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 4v7a3 3 0 0 0 6 0V4M10 4v16M17 4v16M17 4c2 0 3 2.5 3 6h-3"/></svg>"#,
);

pub static CAT_GROCERIES: Icon = Icon::svg(
    "cat_groceries",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6h2l2.2 10.5h10.2L20 9H7.2"/><circle cx="10" cy="20" r="1.2" fill="currentColor" stroke="none"/><circle cx="17" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
);

pub static CAT_TRANSPORT: Icon = Icon::svg(
    "cat_transport",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 15l1.5-5.5A2 2 0 0 1 8.4 8h7.2a2 2 0 0 1 1.9 1.5L19 15"/><rect x="4" y="14" width="16" height="5" rx="2"/><circle cx="7.5" cy="16.5" r="0.9" fill="currentColor" stroke="none"/><circle cx="16.5" cy="16.5" r="0.9" fill="currentColor" stroke="none"/></svg>"#,
);

pub static CAT_ENTERTAINMENT: Icon = Icon::svg(
    "cat_entertainment",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6" width="18" height="12" rx="2.5"/><path d="M10 9.5l5 2.5-5 2.5v-5Z" fill="currentColor" stroke="none"/></svg>"#,
);

pub static CAT_INCOME: Icon = Icon::svg(
    "cat_income",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 7L7 17M7 9v8h8"/></svg>"#,
);

pub static CAT_DEFAULT: Icon = Icon::svg(
    "cat_default",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="7.5"/><circle cx="12" cy="12" r="2.2" fill="currentColor" stroke="none"/></svg>"#,
);

pub fn icon_for_category(name: &str) -> &'static Icon {
    let lower = name.to_ascii_lowercase();
    if lower.contains("food") || lower.contains("drink") || lower.contains("coffee") || lower.contains("dining") {
        &CAT_FOOD
    } else if lower.contains("grocer") || lower.contains("mart") || lower.contains("shop") {
        &CAT_GROCERIES
    } else if lower.contains("transport") || lower.contains("ride") || lower.contains("grab") || lower.contains("gojek") {
        &CAT_TRANSPORT
    } else if lower.contains("entertain") || lower.contains("movie") || lower.contains("sport") || lower.contains("game") {
        &CAT_ENTERTAINMENT
    } else {
        &CAT_DEFAULT
    }
}
