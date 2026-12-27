use chrono::{DateTime, Utc};

use crate::db::{DbError, SilverDb};
use crate::number::format_plain_amount_minor;

/// Exports the full normalized ledger (with personal net share & split breakdowns) to RFC-4180 CSV.
pub fn export_ledger_csv(db: &SilverDb) -> Result<String, DbError> {
    let rows = db.list_transactions_enriched()?;
    let mut out = String::from(
        "id,occurred_at_utc,direction,currency,total_amount,friend_splits_total,your_net_share,linked_repayment,category,source_app,notes,splits\n",
    );

    for tx in rows {
        let iso = DateTime::<Utc>::from_timestamp_millis(tx.transaction.occurred_at)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| tx.transaction.occurred_at.to_string());
        let cur = &tx.transaction.currency;
        let total = format_plain_amount_minor(tx.transaction.total_amount_minor, cur);
        let splits_total = format_plain_amount_minor(tx.friend_splits_total_minor, cur);
        let net_share = format_plain_amount_minor(tx.net_amount_minor, cur);
        let linked = format_plain_amount_minor(tx.linked_repayment_minor, cur);
        let category = tx.category_name.as_deref().unwrap_or("Uncategorized");
        let app = tx.app_name.as_deref().unwrap_or("Manual");
        let split_summary = tx
            .splits
            .iter()
            .map(|s| {
                format!(
                    "{}:{} ({})",
                    s.friend_name,
                    format_plain_amount_minor(s.split.amount_minor, cur),
                    s.split.status.as_str()
                )
            })
            .collect::<Vec<_>>()
            .join("; ");

        let fields = [
            tx.transaction.id.to_string(),
            iso,
            tx.transaction.direction.as_str().to_string(),
            cur.clone(),
            total,
            splits_total,
            net_share,
            linked,
            category.to_string(),
            app.to_string(),
            tx.transaction.notes.clone(),
            split_summary,
        ];
        for (idx, field) in fields.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(&csv_escape(field));
        }
        out.push('\n');
    }

    Ok(out)
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Direction;

    #[test]
    fn exports_csv_with_net_share_and_split_breakdown() {
        let db = SilverDb::open_in_memory().unwrap();
        let budi = db.create_friend("Budi", "").unwrap();
        let tx = db
            .create_manual_transaction(
                1_700_000_000_000,
                Direction::Expense,
                12_000_000,
                "IDR",
                None,
                "Dinner, coffee",
            )
            .unwrap();
        db.set_transaction_splits(tx, &[(budi, 6_000_000)]).unwrap();

        let csv = export_ledger_csv(&db).unwrap();
        assert!(csv.contains("your_net_share"));
        assert!(csv.contains("\"Dinner, coffee\""));
        assert!(csv.contains("120.000,60.000,60.000"));
        assert!(csv.contains("Budi:60.000 (unpaid)"));
    }
}
