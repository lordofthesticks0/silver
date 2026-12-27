use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleType {
    Expense,
    Income,
    Transfer,
    Ignore,
}

impl RuleType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Expense => "expense",
            Self::Income => "income",
            Self::Transfer => "transfer",
            Self::Ignore => "ignore",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "expense" => Some(Self::Expense),
            "income" => Some(Self::Income),
            "transfer" => Some(Self::Transfer),
            "ignore" => Some(Self::Ignore),
            _ => None,
        }
    }

    pub fn to_direction(self) -> Option<Direction> {
        match self {
            Self::Expense => Some(Direction::Expense),
            Self::Income => Some(Direction::Income),
            Self::Transfer => Some(Direction::Transfer),
            Self::Ignore => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Expense => "Expense",
            Self::Income => "Income",
            Self::Transfer => "Transfer",
            Self::Ignore => "Ignore",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Expense,
    Income,
    Transfer,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Expense => "expense",
            Self::Income => "income",
            Self::Transfer => "transfer",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "expense" => Some(Self::Expense),
            "income" => Some(Self::Income),
            "transfer" => Some(Self::Transfer),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Expense => "Expense",
            Self::Income => "Income",
            Self::Transfer => "Transfer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStatus {
    Pending,
    Parsed,
    Ignored,
    Unmatched,
}

impl NotificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Parsed => "parsed",
            Self::Ignored => "ignored",
            Self::Unmatched => "unmatched",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "parsed" => Some(Self::Parsed),
            "ignored" => Some(Self::Ignored),
            "unmatched" => Some(Self::Unmatched),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleSource {
    Local,
    Community,
}

impl RuleSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Community => "community",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "local" => Some(Self::Local),
            "community" => Some(Self::Community),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitStatus {
    Unpaid,
    Settled,
}

impl SplitStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unpaid => "unpaid",
            Self::Settled => "settled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "unpaid" => Some(Self::Unpaid),
            "settled" => Some(Self::Settled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NumberFormat {
    #[default]
    Auto,
    DotThousandsCommaDecimal,
    CommaThousandsDotDecimal,
}

impl NumberFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::DotThousandsCommaDecimal => "dot_thousands_comma_decimal",
            Self::CommaThousandsDotDecimal => "comma_thousands_dot_decimal",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(Self::Auto),
            "dot_thousands_comma_decimal" => Some(Self::DotThousandsCommaDecimal),
            "comma_thousands_dot_decimal" => Some(Self::CommaThousandsDotDecimal),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::DotThousandsCommaDecimal => "1.234,56",
            Self::CommaThousandsDotDecimal => "1,234.56",
        }
    }

    pub fn default_for_currency(currency: &str) -> Self {
        match currency.to_ascii_uppercase().as_str() {
            "IDR" | "EUR" | "BRL" | "VND" | "TRY" => Self::DotThousandsCommaDecimal,
            "USD" | "SGD" | "MYR" | "GBP" | "AUD" | "JPY" => Self::CommaThousandsDotDecimal,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    Word,
    Number,
    Symbol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapKind {
    Adjacent,
    Whitespace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TokenRole {
    #[default]
    Ignore,
    Anchor,
    Amount,
    Currency,
}

impl TokenRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ignore => "Ignore",
            Self::Anchor => "Anchor",
            Self::Amount => "Amount",
            Self::Currency => "Currency",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseToken {
    pub index: usize,
    pub text: String,
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
    pub gap_before: Option<GapKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergedSpan {
    pub start_token: usize,
    pub end_token: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualToken {
    pub visual_index: usize,
    pub start_token: usize,
    pub end_token: usize,
    pub text: String,
    pub kind: TokenKind,
    pub is_merged: bool,
    pub gap_before: Option<GapKind>,
    pub role: TokenRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualSpec {
    pub source_text: String,
    pub base_tokens: Vec<BaseToken>,
    pub merges: Vec<MergedSpan>,
    pub roles: Vec<TokenRole>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedApp {
    pub package_id: String,
    pub display_name: String,
    pub enabled: bool,
    pub default_currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawNotification {
    pub id: i64,
    pub package_id: String,
    pub title: String,
    pub body: String,
    pub received_at: i64,
    pub status: NotificationStatus,
}

impl RawNotification {
    /// Combined text matched by rules (`title + "\n" + body`, or whichever is non-empty).
    pub fn combined_text(&self) -> String {
        match (self.title.trim().is_empty(), self.body.trim().is_empty()) {
            (false, false) => format!("{}\n{}", self.title.trim(), self.body.trim()),
            (false, true) => self.title.trim().to_string(),
            (true, false) => self.body.trim().to_string(),
            (true, true) => String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserRule {
    pub id: i64,
    pub package_id: String,
    pub name: String,
    pub priority: i32,
    pub rule_type: RuleType,
    pub visual_spec_json: String,
    pub compiled_regex: String,
    pub number_format: NumberFormat,
    pub default_category_id: Option<i64>,
    pub enabled: bool,
    pub source: RuleSource,
    pub community_rule_id: Option<String>,
    pub rule_version: i32,
    pub upstream_hash: Option<String>,
    pub is_locally_modified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewParserRule {
    pub package_id: String,
    pub name: String,
    pub priority: i32,
    pub rule_type: RuleType,
    pub visual_spec_json: String,
    pub compiled_regex: String,
    pub number_format: NumberFormat,
    pub default_category_id: Option<i64>,
    pub enabled: bool,
    pub source: RuleSource,
    pub community_rule_id: Option<String>,
    pub rule_version: i32,
    pub upstream_hash: Option<String>,
    pub is_locally_modified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: i64,
    pub raw_notification_id: Option<i64>,
    pub occurred_at: i64,
    pub direction: Direction,
    pub total_amount_minor: i64,
    pub currency: String,
    pub category_id: Option<i64>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friend {
    pub id: i64,
    pub name: String,
    pub notes: String,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillSplit {
    pub id: i64,
    pub transaction_id: i64,
    pub friend_id: i64,
    pub amount_minor: i64,
    pub status: SplitStatus,
    pub settled_by_transaction_id: Option<i64>,
    pub settled_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillSplitView {
    pub split: BillSplit,
    pub friend_name: String,
    pub transaction_notes: String,
    pub transaction_occurred_at: i64,
    pub transaction_currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionView {
    pub transaction: Transaction,
    pub category_name: Option<String>,
    pub app_name: Option<String>,
    pub friend_splits_total_minor: i64,
    /// Your personal share (`total_amount_minor - friend_splits_total_minor` for expenses).
    pub net_amount_minor: i64,
    /// Amount of an income transaction linked as friend repayment(s).
    pub linked_repayment_minor: i64,
    pub splits: Vec<BillSplitView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendBalanceSummary {
    pub friend: Friend,
    pub owes_you_minor: i64,
    pub unpaid_count: usize,
    pub settled_total_minor: i64,
    pub settled_count: usize,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategorySpend {
    pub category_id: Option<i64>,
    pub category_name: String,
    pub net_amount_minor: i64,
    pub transaction_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerSummary {
    pub currency: String,
    pub gross_expense_minor: i64,
    pub friend_splits_minor: i64,
    pub net_personal_expense_minor: i64,
    pub total_owed_to_you_minor: i64,
    pub gross_income_minor: i64,
    pub repayment_income_minor: i64,
    pub true_personal_income_minor: i64,
    pub transfer_minor: i64,
    pub by_category: Vec<CategorySpend>,
}
