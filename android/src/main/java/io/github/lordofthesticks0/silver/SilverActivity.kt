package io.github.lordofthesticks0.silver

import android.Manifest
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.util.Log
import dev.rune.RuneActivity
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors
import kotlin.math.abs
import kotlin.math.hypot

/**
 * Primary UI-process Activity subclassing [dev.rune.RuneActivity].
 *
 * Bridges Android platform capabilities (Notification Access check, Android 13+
 * Restricted Settings App Info launcher, `:listener` [android.app.ApplicationExitInfo]
 * kill detection, installed app listing, opt-in silent foreground keep-alive, and
 * gravity/tilt specular lighting) to the Rust UI via atomic JSON files inside `filesDir`
 * so the Rust codebase stays `#![forbid(unsafe_code)]` with zero fragile JNI boilerplate.
 */
class SilverActivity : RuneActivity() {

    private val ioExecutor = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "silver-android-bridge").apply { isDaemon = true }
    }
    private val mainHandler = Handler(Looper.getMainLooper())
    private var commandPollingActive = false
    private var lastHandledCommandId: Long = -1L

    private var sensorManager: SensorManager? = null
    private var tiltSensor: Sensor? = null
    private var tiltEnabled: Boolean = true
    private var tiltRegistered: Boolean = false
    private var smoothTiltX: Float = -0.55f
    private var smoothTiltY: Float = -0.83f
    private var lastPublishedTiltX: Float = 0f
    private var lastPublishedTiltY: Float = 0f
    private var lastTiltWriteMs: Long = 0L

    private val tiltListener = object : SensorEventListener {
        override fun onSensorChanged(event: SensorEvent) {
            if (!tiltEnabled || event.values.size < 2) return
            // Map phone gravity tilt onto a 2D metallic bezel specular light direction.
            val rawX = (-event.values[0] / 6.5f).coerceIn(-1f, 1f)
            val rawY = ((event.values[1] - 4.5f) / 6.5f).coerceIn(-1f, 1f)
            smoothTiltX += (rawX - smoothTiltX) * 0.22f
            smoothTiltY += (rawY - smoothTiltY) * 0.22f

            val now = SystemClock.uptimeMillis()
            if (now - lastTiltWriteMs < TILT_WRITE_INTERVAL_MS) return
            val dx = abs(smoothTiltX - lastPublishedTiltX)
            val dy = abs(smoothTiltY - lastPublishedTiltY)
            if (dx < 0.025f && dy < 0.025f) return

            lastTiltWriteMs = now
            lastPublishedTiltX = smoothTiltX
            lastPublishedTiltY = smoothTiltY
            val len = hypot(smoothTiltX, smoothTiltY).coerceAtLeast(0.15f)
            val nx = smoothTiltX / len
            val ny = smoothTiltY / len

            ioExecutor.execute {
                writeTiltVector(nx, ny)
            }
        }

        override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
    }

    private val commandPollRunnable = object : Runnable {
        override fun run() {
            if (!commandPollingActive) return
            pollCommandFile()
            mainHandler.postDelayed(this, CMD_POLL_INTERVAL_MS)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        sensorManager = getSystemService(Context.SENSOR_SERVICE) as? SensorManager
        tiltSensor = sensorManager?.getDefaultSensor(Sensor.TYPE_GRAVITY)
            ?: sensorManager?.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
        tiltEnabled = runCatching {
            SilverDbHelper(applicationContext).useDb {
                it.getSetting(KEY_TILT_LIGHT) != "0"
            }
        }.getOrDefault(true)

        // Ensure SQLite schema exists and publish initial Android status snapshot
        // before Rune renders its first frame.
        publishAndroidStatusSync(includeInstalledApps = false)
        super.onCreate(savedInstanceState)
        publishAndroidStatusAsync(includeInstalledApps = true)
    }

    override fun onResume() {
        super.onResume()
        publishAndroidStatusAsync(includeInstalledApps = true)
        commandPollingActive = true
        mainHandler.removeCallbacks(commandPollRunnable)
        mainHandler.post(commandPollRunnable)
        syncTiltRegistration(active = true)
    }

    override fun onPause() {
        syncTiltRegistration(active = false)
        commandPollingActive = false
        mainHandler.removeCallbacks(commandPollRunnable)
        super.onPause()
    }

    override fun onDestroy() {
        syncTiltRegistration(active = false)
        commandPollingActive = false
        mainHandler.removeCallbacks(commandPollRunnable)
        ioExecutor.shutdownNow()
        super.onDestroy()
    }

    private fun syncTiltRegistration(active: Boolean) {
        val mgr = sensorManager ?: return
        val sensor = tiltSensor ?: return
        val shouldRun = active && tiltEnabled
        if (shouldRun && !tiltRegistered) {
            tiltRegistered = mgr.registerListener(tiltListener, sensor, SensorManager.SENSOR_DELAY_UI)
        } else if (!shouldRun && tiltRegistered) {
            mgr.unregisterListener(tiltListener)
            tiltRegistered = false
        }
    }

    private fun writeTiltVector(x: Float, y: Float) {
        runCatching {
            val payload = """{"x":$x,"y":$y}"""
            val tmp = File(filesDir, "$TILT_FILENAME.tmp")
            val dst = File(filesDir, TILT_FILENAME)
            tmp.writeText(payload)
            if (!tmp.renameTo(dst)) {
                dst.writeText(payload)
                tmp.delete()
            }
        }
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_POST_NOTIFICATIONS) {
            val enabled = runCatching {
                SilverDbHelper(applicationContext).useDb { it.isKeepAliveEnabled() }
            }.getOrDefault(false)
            notifyListenerKeepAlive(enabled)
            publishAndroidStatusAsync(includeInstalledApps = false)
        }
    }

    private fun pollCommandFile() {
        val cmdFile = File(filesDir, CMD_FILENAME)
        if (!cmdFile.exists()) return
        val raw = runCatching { cmdFile.readText() }.getOrNull() ?: return
        try { cmdFile.delete() } catch (_: Throwable) {}

        val obj = runCatching { JSONObject(raw) }.getOrNull() ?: return
        val id = obj.optLong("id", 0L)
        if (id != 0L && id == lastHandledCommandId) return
        lastHandledCommandId = id

        when (val action = obj.optString("action", "")) {
            "open_notification_settings" -> openNotificationAccessSettings()
            "open_app_info" -> openAppInfoSettings()
            "set_keep_alive" -> setKeepAlive(obj.optBoolean("enabled", false))
            "set_tilt_enabled" -> {
                tiltEnabled = obj.optBoolean("enabled", true)
                syncTiltRegistration(active = commandPollingActive)
            }
            "dismiss_kill_banner" -> dismissKillBanner(obj.optLong("timestamp_ms", 0L))
            "refresh_status" -> publishAndroidStatusAsync(includeInstalledApps = true)
            else -> Log.w(TAG, "Ignoring unknown Silver bridge command: $action")
        }
    }

    private fun openNotificationAccessSettings() {
        val component = ComponentName(this, SilverNotificationListener::class.java)
        val detailIntent = if (Build.VERSION.SDK_INT >= 30) {
            Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS).apply {
                putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, component.flattenToString())
            }
        } else {
            null
        }
        val fallbackIntent = Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)
        val started = detailIntent?.let { runCatching { startActivity(it) }.isSuccess } ?: false
        if (!started) {
            try { startActivity(fallbackIntent) } catch (_: Throwable) {}
        }
    }

    private fun openAppInfoSettings() {
        val intent = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.fromParts("package", packageName, null)
        }
        try { startActivity(intent) } catch (_: Throwable) {}
    }

    private fun setKeepAlive(enabled: Boolean) {
        ioExecutor.execute {
            try {
                SilverDbHelper(applicationContext).useDb { db ->
                    db.setSetting(SilverDbHelper.KEY_KEEP_ALIVE, if (enabled) "1" else "0")
                }
            } catch (_: Throwable) {}
            mainHandler.post {
                if (enabled && Build.VERSION.SDK_INT >= 33 &&
                    checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
                ) {
                    requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQ_POST_NOTIFICATIONS)
                }
                notifyListenerKeepAlive(enabled)
                publishAndroidStatusAsync(includeInstalledApps = false)
            }
        }
    }

    private fun dismissKillBanner(timestampMs: Long) {
        ioExecutor.execute {
            try {
                SilverDbHelper(applicationContext).useDb { db ->
                    db.setSetting(SilverDbHelper.KEY_DISMISSED_KILL_TS, timestampMs.toString())
                }
            } catch (_: Throwable) {}
            publishAndroidStatusSync(includeInstalledApps = false)
        }
    }

    private fun notifyListenerKeepAlive(enabled: Boolean) {
        val intent = Intent(this, SilverNotificationListener::class.java).apply {
            action = SilverNotificationListener.ACTION_SYNC_KEEP_ALIVE
            putExtra(SilverNotificationListener.EXTRA_KEEP_ALIVE, enabled)
        }
        runCatching {
            if (enabled) {
                startForegroundService(intent)
            } else {
                startService(intent)
            }
        }.onFailure { err ->
            Log.w(TAG, "Unable to sync :listener keep-alive state: ${err.message}")
        }
    }

    private fun isNotificationAccessGranted(): Boolean {
        val flat = Settings.Secure.getString(contentResolver, "enabled_notification_listeners") ?: return false
        val expectedFull = ComponentName(this, SilverNotificationListener::class.java).flattenToString()
        val expectedShort = ComponentName(this, SilverNotificationListener::class.java).flattenToShortString()
        return flat.split(':').any { token ->
            val trimmed = token.trim()
            trimmed.equals(expectedFull, ignoreCase = true) ||
                trimmed.equals(expectedShort, ignoreCase = true) ||
                trimmed.startsWith("$packageName/", ignoreCase = true)
        }
    }

    private fun publishAndroidStatusAsync(includeInstalledApps: Boolean) {
        ioExecutor.execute {
            publishAndroidStatusSync(includeInstalledApps)
        }
    }

    private fun publishAndroidStatusSync(includeInstalledApps: Boolean) {
        runCatching {
            val helper = SilverDbHelper(applicationContext)
            val (keepAlive, dismissedKillTs) = helper.useDb { db ->
                Pair(
                    db.isKeepAliveEnabled(),
                    db.getSetting(SilverDbHelper.KEY_DISMISSED_KILL_TS)?.toLongOrNull() ?: 0L,
                )
            }

            val accessGranted = isNotificationAccessGranted()
            val exitReport = SilverOemAdvisor.inspectListenerExit(applicationContext)
            val oem = SilverOemAdvisor.guidanceForDevice()

            val showKillBanner = exitReport != null &&
                exitReport.wasSystemKilled &&
                exitReport.timestampMs > dismissedKillTs

            val root = JSONObject().apply {
                put("platform", "android")
                put("sdk_int", Build.VERSION.SDK_INT)
                put("package_name", packageName)
                put("notification_access_granted", accessGranted)
                put("keep_alive_enabled", keepAlive)
                put("listener_killed", showKillBanner)
                put("listener_exit_reason", exitReport?.reasonLabel ?: "")
                put("listener_exit_description", exitReport?.description ?: "")
                put("listener_exit_timestamp_ms", exitReport?.timestampMs ?: 0L)
                put("oem_manufacturer", oem.manufacturer)
                put("dontkillmyapp_url", oem.dontKillMyAppUrl)
                put("oem_checklist", JSONArray(oem.checklist))
                put(
                    "adb_fallback_cmd",
                    "adb shell cmd notification allow_listener $packageName/.SilverNotificationListener",
                )
                put("tilt_available", tiltSensor != null)
            }

            val appsArray = if (includeInstalledApps) {
                queryInstalledLaunchableApps()
            } else {
                loadPreviousInstalledApps()
            }
            root.put("installed_apps", appsArray)

            val tmp = File(filesDir, "$STATUS_FILENAME.tmp")
            val dst = File(filesDir, STATUS_FILENAME)
            tmp.writeText(root.toString())
            if (!tmp.renameTo(dst)) {
                dst.writeText(root.toString())
                tmp.delete()
            }
        }.onFailure { err ->
            Log.w(TAG, "Failed publishing Android status snapshot: ${err.message}")
        }
    }

    private fun loadPreviousInstalledApps(): JSONArray {
        val dst = File(filesDir, STATUS_FILENAME)
        if (!dst.exists()) return JSONArray()
        return runCatching {
            JSONObject(dst.readText()).optJSONArray("installed_apps") ?: JSONArray()
        }.getOrDefault(JSONArray())
    }

    private fun queryInstalledLaunchableApps(): JSONArray {
        val launcherIntent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        val pm = packageManager
        val resolved = if (Build.VERSION.SDK_INT >= 33) {
            pm.queryIntentActivities(launcherIntent, PackageManager.ResolveInfoFlags.of(0L))
        } else {
            @Suppress("DEPRECATION")
            pm.queryIntentActivities(launcherIntent, 0)
        }

        val unique = LinkedHashMap<String, String>()
        for (info in resolved) {
            val pkg = info.activityInfo?.packageName ?: continue
            if (pkg == packageName || unique.containsKey(pkg)) continue
            val label = runCatching { info.loadLabel(pm).toString().trim() }.getOrDefault(pkg)
            unique[pkg] = label.ifEmpty { pkg }
        }

        val sorted = unique.entries.sortedBy { it.value.lowercase() }
        val out = JSONArray()
        for ((pkg, label) in sorted) {
            out.put(
                JSONObject().apply {
                    put("package_id", pkg)
                    put("display_name", label)
                },
            )
        }
        return out
    }

    private inline fun <T> SilverDbHelper.useDb(block: (SilverDbHelper) -> T): T {
        return try {
            block(this)
        } finally {
            try { close() } catch (_: Throwable) {}
        }
    }

    companion object {
        private const val TAG = "SilverActivity"
        private const val STATUS_FILENAME = "silver_status.json"
        private const val CMD_FILENAME = "silver_cmd.json"
        private const val TILT_FILENAME = "silver_tilt.json"
        private const val KEY_TILT_LIGHT = "tilt_light_enabled"
        private const val CMD_POLL_INTERVAL_MS = 250L
        private const val TILT_WRITE_INTERVAL_MS = 33L
        private const val REQ_POST_NOTIFICATIONS = 4702
    }
}
