package io.github.lordofthesticks0.silver

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper
import java.io.File

/**
 * Shared local SQLite helper used by both the isolated `:listener` process and
 * [SilverActivity] metadata sync.
 *
 * The database lives in `context.filesDir/silver.db` — the exact same path that
 * Rust opens via `rune::android::files_dir().join("silver.db")`. Both Kotlin and
 * Rust enable WAL mode and a 5000 ms busy timeout; the `:listener` process keeps
 * writes strictly to single-row `INSERT`s so lock contention stays near zero.
 */
class SilverDbHelper(context: Context) : SQLiteOpenHelper(
    context.applicationContext,
    databaseFile(context.applicationContext).absolutePath,
    null,
    SCHEMA_VERSION,
) {
    override fun onConfigure(db: SQLiteDatabase) {
        super.onConfigure(db)
        db.enableWriteAheadLogging()
        db.setForeignKeyConstraintsEnabled(true)
        db.rawQuery("PRAGMA busy_timeout = 5000;", null).use { it.moveToFirst() }
    }

    override fun onCreate(db: SQLiteDatabase) {
        createSchema(db)
    }

    override fun onOpen(db: SQLiteDatabase) {
        super.onOpen(db)
        db.rawQuery("PRAGMA busy_timeout = 5000;", null).use { it.moveToFirst() }
        // Defensive idempotent schema check in case Rust created the DB first or vice versa.
        createSchema(db)
    }

    override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {
        createSchema(db)
    }

    fun isAppWatched(packageId: String): Boolean {
        val db = readableDatabase
        db.rawQuery(
            "SELECT 1 FROM watched_apps WHERE package_id = ? AND enabled = 1 LIMIT 1",
            arrayOf(packageId),
        ).use { cursor ->
            return cursor.moveToFirst()
        }
    }

    /**
     * Inserts one captured notification row unless an identical `(package_id, title, body)`
     * was already recorded within the last 2 seconds (prevents duplicate rows from Android
     * notification progress/grouping refreshes).
     */
    fun insertRawNotification(
        packageId: String,
        title: String,
        body: String,
        receivedAtMs: Long,
    ): Long {
        val db = writableDatabase
        val dedupCutoff = receivedAtMs - 2_000L
        db.rawQuery(
            """
            SELECT id FROM raw_notifications
            WHERE package_id = ? AND title = ? AND body = ? AND received_at >= ?
            LIMIT 1
            """.trimIndent(),
            arrayOf(packageId, title, body, dedupCutoff.toString()),
        ).use { cursor ->
            if (cursor.moveToFirst()) {
                return -1L
            }
        }

        val values = ContentValues().apply {
            put("package_id", packageId)
            put("title", title)
            put("body", body)
            put("received_at", receivedAtMs)
            put("status", "pending")
        }
        return db.insert("raw_notifications", null, values)
    }

    fun getSetting(key: String): String? {
        val db = readableDatabase
        db.rawQuery(
            "SELECT value FROM app_settings WHERE key = ? LIMIT 1",
            arrayOf(key),
        ).use { cursor ->
            return if (cursor.moveToFirst()) cursor.getString(0) else null
        }
    }

    fun setSetting(key: String, value: String) {
        val db = writableDatabase
        val values = ContentValues().apply {
            put("key", key)
            put("value", value)
        }
        db.insertWithOnConflict("app_settings", null, values, SQLiteDatabase.CONFLICT_REPLACE)
    }

    fun isKeepAliveEnabled(): Boolean = getSetting(KEY_KEEP_ALIVE) == "1"

    companion object {
        const val SCHEMA_VERSION = 1
        const val DB_FILENAME = "silver.db"
        const val KEY_KEEP_ALIVE = "android_keep_alive"
        const val KEY_DISMISSED_KILL_TS = "android_dismissed_kill_ts"

        fun databaseFile(context: Context): File = File(context.filesDir, DB_FILENAME)

        fun createSchema(db: SQLiteDatabase) {
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS app_settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS watched_apps (
                    package_id TEXT PRIMARY KEY,
                    display_name TEXT NOT NULL,
                    enabled INTEGER NOT NULL DEFAULT 1,
                    default_currency TEXT NOT NULL DEFAULT 'IDR'
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS raw_notifications (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    package_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    body TEXT NOT NULL,
                    received_at INTEGER NOT NULL,
                    status TEXT NOT NULL DEFAULT 'pending'
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE INDEX IF NOT EXISTS idx_raw_notifications_pkg_status
                ON raw_notifications(package_id, status, received_at DESC)
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS categories (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL UNIQUE,
                    icon TEXT NOT NULL DEFAULT 'tag',
                    color_token TEXT NOT NULL DEFAULT 'silver'
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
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
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE INDEX IF NOT EXISTS idx_parser_rules_pkg_priority
                ON parser_rules(package_id, enabled, priority ASC, id ASC)
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS transactions (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    raw_notification_id INTEGER UNIQUE REFERENCES raw_notifications(id) ON DELETE SET NULL,
                    occurred_at INTEGER NOT NULL,
                    direction TEXT NOT NULL,
                    total_amount_minor INTEGER NOT NULL,
                    currency TEXT NOT NULL DEFAULT 'IDR',
                    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                    notes TEXT NOT NULL DEFAULT ''
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE INDEX IF NOT EXISTS idx_transactions_occurred
                ON transactions(occurred_at DESC)
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS friends (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    archived INTEGER NOT NULL DEFAULT 0
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE TABLE IF NOT EXISTS bill_splits (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                    friend_id INTEGER NOT NULL REFERENCES friends(id) ON DELETE CASCADE,
                    amount_minor INTEGER NOT NULL,
                    status TEXT NOT NULL DEFAULT 'unpaid',
                    settled_by_transaction_id INTEGER REFERENCES transactions(id) ON DELETE SET NULL,
                    settled_at INTEGER
                )
                """.trimIndent(),
            )
            db.execSQL(
                """
                CREATE INDEX IF NOT EXISTS idx_bill_splits_friend_status
                ON bill_splits(friend_id, status)
                """.trimIndent(),
            )
        }
    }
}
