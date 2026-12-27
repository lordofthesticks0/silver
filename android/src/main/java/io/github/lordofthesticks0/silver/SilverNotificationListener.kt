package io.github.lordofthesticks0.silver

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import android.util.Log

/**
 * Isolated background notification capture service (`android:process=":listener"`).
 *
 * Modeled on Pano Scrobbler's two-process survival pattern: this process loads ZERO
 * Rune, Rust, Vulkan/wgpu, or GPU code — only Android's built-in SQLiteDatabase in
 * WAL mode — keeping idle memory low (~15-30 MB) so Android's LMK leaves it running
 * even after the Rune UI process is swiped away.
 */
class SilverNotificationListener : NotificationListenerService() {

    private var dbHelper: SilverDbHelper? = null

    private fun db(): SilverDbHelper {
        val existing = dbHelper
        if (existing != null) return existing
        val created = SilverDbHelper(applicationContext)
        dbHelper = created
        return created
    }

    override fun onCreate() {
        super.onCreate()
        db()
        syncKeepAliveForegroundState()
    }

    override fun onListenerConnected() {
        super.onListenerConnected()
        syncKeepAliveForegroundState()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_SYNC_KEEP_ALIVE) {
            val explicit = if (intent.hasExtra(EXTRA_KEEP_ALIVE)) {
                intent.getBooleanExtra(EXTRA_KEEP_ALIVE, false)
            } else {
                db().isKeepAliveEnabled()
            }
            applyKeepAliveForeground(explicit)
        } else {
            syncKeepAliveForegroundState()
        }
        return START_STICKY
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        val statusBar = sbn ?: return
        val pkg = statusBar.packageName ?: return
        if (pkg == packageName) return

        val notification = statusBar.notification ?: return
        val flags = notification.flags
        // Skip persistent ongoing banners (media players, downloads, foreground services)
        // and container group summaries (Android delivers each individual alert separately).
        if ((flags and Notification.FLAG_ONGOING_EVENT) != 0) return
        if ((flags and Notification.FLAG_GROUP_SUMMARY) != 0) return

        val helper = db()
        val watched = try {
            helper.isAppWatched(pkg)
        } catch (err: Throwable) {
            Log.w(TAG, "Failed checking watched app $pkg: ${err.message}")
            return
        }
        if (!watched) return

        val extras = notification.extras ?: return
        val title = extractText(extras.getCharSequence(Notification.EXTRA_TITLE))
            .ifEmpty { extractText(extras.getCharSequence(Notification.EXTRA_TITLE_BIG)) }
        val bigText = extractText(extras.getCharSequence(Notification.EXTRA_BIG_TEXT))
        val plainText = extractText(extras.getCharSequence(Notification.EXTRA_TEXT))
        val subText = extractText(extras.getCharSequence(Notification.EXTRA_SUB_TEXT))
        val body = when {
            bigText.isNotEmpty() -> bigText
            plainText.isNotEmpty() -> plainText
            subText.isNotEmpty() -> subText
            else -> extractText(notification.tickerText)
        }

        if (title.isEmpty() && body.isEmpty()) return

        val receivedAt = if (statusBar.postTime > 0L) statusBar.postTime else System.currentTimeMillis()
        try {
            helper.insertRawNotification(pkg, title, body, receivedAt)
        } catch (err: Throwable) {
            Log.w(TAG, "Failed recording notification for $pkg: ${err.message}")
        }
    }

    override fun onDestroy() {
        try { dbHelper?.close() } catch (_: Throwable) {}
        dbHelper = null
        super.onDestroy()
    }

    private fun syncKeepAliveForegroundState() {
        val enabled = runCatching { db().isKeepAliveEnabled() }.getOrDefault(false)
        applyKeepAliveForeground(enabled)
    }

    private fun applyKeepAliveForeground(enabled: Boolean) {
        if (!enabled) {
            try {
                stopForeground(STOP_FOREGROUND_REMOVE)
            } catch (_: Throwable) {}
            return
        }

        val manager = getSystemService(NotificationManager::class.java) ?: return
        val channel = NotificationChannel(
            KEEP_ALIVE_CHANNEL_ID,
            getString(R.string.keep_alive_channel_name),
            NotificationManager.IMPORTANCE_MIN,
        ).apply {
            description = getString(R.string.keep_alive_channel_desc)
            setSound(null, null)
            enableLights(false)
            enableVibration(false)
            setShowBadge(false)
            lockscreenVisibility = Notification.VISIBILITY_SECRET
        }
        manager.createNotificationChannel(channel)

        val openIntent = Intent(this, SilverActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        }
        val pendingOpen = PendingIntent.getActivity(
            this,
            0,
            openIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notification = Notification.Builder(this, KEEP_ALIVE_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_silver_stat)
            .setContentTitle(getString(R.string.keep_alive_title))
            .setContentText(getString(R.string.keep_alive_text))
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_SERVICE)
            .setContentIntent(pendingOpen)
            .build()

        runCatching {
            if (Build.VERSION.SDK_INT >= 34) {
                startForeground(
                    KEEP_ALIVE_NOTIFICATION_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
                )
            } else {
                startForeground(KEEP_ALIVE_NOTIFICATION_ID, notification)
            }
        }.onFailure { err ->
            Log.w(TAG, "Unable to elevate :listener to foreground: ${err.message}")
        }
    }

    private fun extractText(value: CharSequence?): String {
        return value?.toString()?.trim() ?: ""
    }

    companion object {
        private const val TAG = "SilverListener"
        const val ACTION_SYNC_KEEP_ALIVE = "io.github.lordofthesticks0.silver.action.SYNC_KEEP_ALIVE"
        const val EXTRA_KEEP_ALIVE = "keep_alive"
        const val KEEP_ALIVE_CHANNEL_ID = "silver_keep_alive"
        const val KEEP_ALIVE_NOTIFICATION_ID = 4701
    }
}
