# Silver

A local-first, open-source mobile expense tracker built in Rust with the [Rune UI framework](https://github.com/anomalyco/rune) (`anomalyco/rune`).

Silver records notifications from user-selected banking and e-wallet apps on-device, lets you build extraction rules visually without writing raw regex, and tracks split bills with friends so money people owe you never skews your personal spending.

## Key Capabilities (MVP M0–M3)

- **100% Local & Private:** Zero `INTERNET` permission in `AndroidManifest.xml`. Everything lives in local SQLite (`WAL` + `busy_timeout=5000`).
- **Two-Process Android Survival (`:listener`):** Modeled on Pano Scrobbler — `SilverNotificationListener` runs in an isolated `android:process=":listener"` process loading only Android's built-in `SQLiteDatabase` (zero Rune/Rust/GPU), paired with an opt-in silent foreground keep-alive notification and `ApplicationExitInfo` system-kill detection.
- **Silver Etch & Engraved Gunmetal UI:** Flagship pitch-black (`#000000`) OLED canvas with a custom WGSL SDF **Liquid Silver Bezel** fragment shader that sweeps specular highlights with scroll/pointer motion, plus an **Engraved Gunmetal on Warm Alabaster** (`#F3F2EE`) light mode and tabular monospace figures.
- **Interactive 20-Second Tutorial & Visual Rule Builder:** Smart tokenizer (`Rp35.000`, `$42.50`, `120.000,50`), lossless adjacent token merging (`Rp` + `.` → `Rp.`, `Virtual` + `Account` → `Virtual Account`), role assignment (`Amount`, `Anchor`, `Currency`, `Ignore`), live historical match preview, locale number normalization (`i64` minor units), and an optional Advanced Rust `regex` mode.
- **Friends & Honest Spending Splits:** Split any expense equally or with custom shares; only **Your share** counts toward spending totals. Settle via **Mark paid** (with verdigris confirmation) or by linking an incoming **Income** transfer so repayments never inflate personal income.
- **Local Exports & Privacy-Safe Rule Packs:** RFC-4180 CSV ledger export and versioned Rule Pack JSON (`schema_version: 1`) export/import with automatic personal-data redaction and `is_locally_modified` override protection.

## Workspace Layout

```text
├── crates/
│   ├── silver-core/   # Pure-Rust domain engine, visual-to-regex compiler, SQLite WAL, Rule Packs, CSV export (zero Rune deps)
│   └── silver-app/    # Rune GPU UI (desktop binary + Android cdylib via rune::android_main!)
├── android/           # Zero-AndroidX Kotlin :listener service, SilverDbHelper, SilverOemAdvisor, SilverActivity, Manifest & resources
├── rune.toml          # Rune CLI compact Android build configuration
└── .github/workflows/ # Tests, headless snapshots & tagged GitHub Release APK builds
```

## Running Locally & Headless Verification

```bash
# Run all unit tests + headless Rune Runtime end-to-end UI tests
cargo test --workspace

# Run desktop preview seeded with realistic Indonesian bank/e-wallet & split sample data
cargo run -p silver-app --bin silver -- --demo

# Render headless PNG snapshots of key screens (no display server required)
cargo run -p silver-app --bin silver -- --scene ledger   --snap snaps/ledger.png   --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene light    --snap snaps/light.png    --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene tutorial --snap snaps/tutorial.png --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene builder  --snap snaps/builder.png  --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene friends  --snap snaps/friends.png  --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene split    --snap snaps/split.png    --settle --size 390x844 --scale 2
cargo run -p silver-app --bin silver -- --scene settings --snap snaps/settings.png --settle --size 390x844 --scale 2
```

## Building a Compact Android APK

Requires `rustup target add aarch64-linux-android`, Android SDK (platform 35 + build-tools 35), Android NDK, `kotlinc`, JDK 21, and `rune-cli`:

```bash
rune android build --release --abi arm64-v8a --compact
```

### Sideloaded APK Notification Access (Android 13+ / 15+)

1. Open **Settings → Notification Access** inside Silver once (Android dims the toggle for sideloaded APKs).
2. Tap **Open App Info** → **⋮ (3-dot menu)** → **Allow restricted settings**.
3. Return to **Notification Access** and enable **Silver Notification Capture**.

Or grant directly over USB via ADB:

```bash
adb shell cmd notification allow_listener io.github.lordofthesticks0.silver/.SilverNotificationListener
```

## License

AGPL-3.0-or-later (see [LICENSE](LICENSE)).
