use chrono::Utc;

use crate::compiler::compile_visual_spec;
use crate::db::{DbError, SilverDb};
use crate::model::{
    Direction, NewParserRule, NumberFormat, RuleSource, RuleType, TokenRole, VisualSpec, WatchedApp,
};

/// Seeds a realistic Indonesian banking/e-wallet dataset (BCA, GoPay, OVO, Mandiri, ShopeePay)
/// plus friends and bill splits so desktop/headless previews and local testing feel immediately alive.
pub fn seed_demo_data(db: &SilverDb) -> Result<(), DbError> {
    if db.get_setting("demo_seeded")?.as_deref() == Some("1") {
        return Ok(());
    }

    let now = Utc::now().timestamp_millis();
    let hour = 3_600_000i64;
    let day = 24 * hour;

    let apps = [
        ("com.gojek.app", "GoPay", true, "IDR"),
        ("com.bca", "BCA mobile", true, "IDR"),
        ("ovo.id", "OVO", true, "IDR"),
        ("com.ss.android.ugc.trill", "ShopeePay", true, "IDR"),
        ("id.co.bankmandiri.livin", "Livin' by Mandiri", false, "IDR"),
    ];
    for (pkg, name, enabled, cur) in apps {
        db.upsert_watched_app(&WatchedApp {
            package_id: pkg.into(),
            display_name: name.into(),
            enabled,
            default_currency: cur.into(),
        })?;
    }

    let food_cat = db.find_category_by_name("Food & Drink")?.map(|c| c.id);
    let groceries_cat = db.find_category_by_name("Groceries")?.map(|c| c.id);
    let transport_cat = db.find_category_by_name("Transport")?.map(|c| c.id);
    let ent_cat = db.find_category_by_name("Entertainment")?.map(|c| c.id);
    let income_cat = db.find_category_by_name("Salary & Income")?.map(|c| c.id);

    // 1. Starter GoPay expense + promo ignore rules so some notifications auto-parse cleanly.
    let mut gopay_spec =
        VisualSpec::from_text("Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291");
    gopay_spec.set_role(0, TokenRole::Anchor);
    gopay_spec.set_role(1, TokenRole::Anchor);
    gopay_spec.set_role(2, TokenRole::Amount);
    gopay_spec.set_role(6, TokenRole::Anchor);
    let gopay_re = compile_visual_spec(&gopay_spec, RuleType::Expense).unwrap();

    db.insert_rule(&NewParserRule {
        package_id: "com.gojek.app".into(),
        name: "GoPay QRIS Payment".into(),
        priority: 20,
        rule_type: RuleType::Expense,
        visual_spec_json: gopay_spec.to_json(),
        compiled_regex: gopay_re,
        number_format: NumberFormat::DotThousandsCommaDecimal,
        default_category_id: food_cat,
        enabled: true,
        source: RuleSource::Local,
        community_rule_id: None,
        rule_version: 1,
        upstream_hash: None,
        is_locally_modified: false,
    })?;

    let mut promo_spec = VisualSpec::from_text("Promo Cashback Rp50.000!");
    promo_spec.set_role(0, TokenRole::Anchor);
    promo_spec.set_role(1, TokenRole::Anchor);
    let promo_re = compile_visual_spec(&promo_spec, RuleType::Ignore).unwrap();

    db.insert_rule(&NewParserRule {
        package_id: "com.gojek.app".into(),
        name: "Silence GoPay Promos".into(),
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
    })?;

    // Raw notifications for GoPay (will parse & ignore via reparse_pending)
    db.insert_raw_notification(
        "com.gojek.app",
        "GoPay",
        "Pembayaran Rp35.000 di Kopi Kenangan berhasil. Ref: 88291",
        now - 3 * hour,
    )?;
    db.insert_raw_notification(
        "com.gojek.app",
        "GoPay",
        "Pembayaran Rp84.000 di Bakmi GM Grand Indonesia berhasil. Ref: 91024",
        now - day - 2 * hour,
    )?;
    db.insert_raw_notification(
        "com.gojek.app",
        "GoPay Promo",
        "Promo Cashback Rp50.000 untuk transaksi QRIS hari ini!",
        now - 5 * hour,
    )?;

    // Pending BCA mobile notifications (no rule yet -> lands in Inbox ready for Visual Rule Builder!)
    db.insert_raw_notification(
        "com.bca",
        "BCA mobile",
        "Transaksi QRIS Rp120.000 di Sate Khas Senayan berhasil. Ref: 440192",
        now - 45 * 60_000,
    )?;
    db.insert_raw_notification(
        "com.bca",
        "BCA mobile",
        "Transaksi QRIS Rp62.500 di Ranch Market berhasil. Ref: 440199",
        now - 7 * hour,
    )?;
    db.insert_raw_notification(
        "com.bca",
        "BCA mobile",
        "Promo Diskon Rp25.000 pakai QRIS BCA minggu ini!",
        now - 10 * hour,
    )?;
    db.insert_raw_notification(
        "com.bca",
        "BCA mobile",
        "Transaksi QRIS Rp120.000 di Sate Khas Senayan gagal. Coba lagi.",
        now - 11 * hour,
    )?;

    // Pending OVO notifications
    db.insert_raw_notification(
        "ovo.id",
        "OVO",
        "Pembayaran Virtual Account Rp. 185.000 ke PLN Pascabayar sukses.",
        now - 2 * day,
    )?;
    db.insert_raw_notification(
        "ovo.id",
        "OVO",
        "Transfer masuk Rp. 85.000 dari BUDI SANTOSO berhasil.",
        now - 4 * hour,
    )?;

    // Parse GoPay rows using the starter rule
    db.reparse_pending(Some("com.gojek.app"))?;

    // Friends & rich group bill splits
    let budi = db.create_friend("Budi", "Design team · BCA")?;
    let sinta = db.create_friend("Sinta", "Badminton & dinners · GoPay")?;
    let raka = db.create_friend("Raka", "Weekend coffee · OVO")?;
    let dina = db.create_friend("Dina", "Concert tickets")?;

    // Group dinner Rp 240.000 split 3 ways (Your share Rp 80.000, Budi Rp 80.000, Sinta Rp 80.000)
    let dinner_id = db.create_manual_transaction(
        now - 6 * hour,
        Direction::Expense,
        24_000_000,
        "IDR",
        food_cat,
        "Izakaya group dinner (Senopati)",
    )?;
    db.set_transaction_splits(dinner_id, &[(budi, 8_000_000), (sinta, 8_000_000)])?;

    // Badminton court + shuttlecocks Rp 180.000 (Your share Rp 60.000, Sinta Rp 60.000, Raka Rp 60.000)
    let court_id = db.create_manual_transaction(
        now - 2 * day,
        Direction::Expense,
        18_000_000,
        "IDR",
        ent_cat,
        "Badminton court + shuttlecocks",
    )?;
    db.set_transaction_splits(court_id, &[(sinta, 6_000_000), (raka, 6_000_000)])?;

    // Groceries (unsplit personal expense)
    db.create_manual_transaction(
        now - 3 * day,
        Direction::Expense,
        14_500_000,
        "IDR",
        groceries_cat,
        "Weekly groceries — Kem Chicks",
    )?;

    // GrabCar airport ride split with Dina (Rp 150.000 -> Dina owes Rp 75.000, already settled via linked repayment!)
    let ride_id = db.create_manual_transaction(
        now - 4 * day,
        Direction::Expense,
        15_000_000,
        "IDR",
        transport_cat,
        "Airport taxi split with Dina",
    )?;
    db.set_transaction_splits(ride_id, &[(dina, 7_500_000)])?;

    let dina_repay_tx = db.create_manual_transaction(
        now - 3 * day + 2 * hour,
        Direction::Income,
        7_500_000,
        "IDR",
        None,
        "Transfer masuk dari Dina (Airport split)",
    )?;
    let dina_splits = db.list_splits_for_friend(dina, None)?;
    if let Some(first) = dina_splits.first() {
        db.link_income_to_splits(dina_repay_tx, &[first.split.id], now - 3 * day + 2 * hour)?;
    }

    // An unlinked incoming transfer from Budi (Rp 80.000) ready to test "Link income repayment" in the UI!
    db.create_manual_transaction(
        now - 2 * hour,
        Direction::Income,
        8_000_000,
        "IDR",
        None,
        "Transfer masuk dari Budi (QRIS/BCA)",
    )?;

    // True personal income (freelance/salary)
    db.create_manual_transaction(
        now - 5 * day,
        Direction::Income,
        850_000_000,
        "IDR",
        income_cat,
        "Monthly salary credit",
    )?;

    db.set_setting("demo_seeded", "1")?;
    Ok(())
}
