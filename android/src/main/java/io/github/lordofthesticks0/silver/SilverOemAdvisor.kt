package io.github.lordofthesticks0.silver

import android.app.ActivityManager
import android.app.ApplicationExitInfo
import android.content.Context
import android.os.Build
import java.util.Locale

data class ListenerKillReport(
    val wasSystemKilled: Boolean,
    val reasonCode: Int,
    val reasonLabel: String,
    val description: String,
    val timestampMs: Long,
)

data class OemGuidance(
    val manufacturer: String,
    val dontKillMyAppUrl: String,
    val checklist: List<String>,
)

/**
 * Inspects Android 11+ (`API 30+`) [ApplicationExitInfo] history for the `:listener`
 * process and produces OEM-specific survival checklists modeled on dontkillmyapp.com.
 */
object SilverOemAdvisor {

    fun inspectListenerExit(context: Context): ListenerKillReport? {
        if (Build.VERSION.SDK_INT < 30) return null
        val am = context.getSystemService(ActivityManager::class.java) ?: return null
        val listenerProcess = "${context.packageName}:listener"

        val reasons = runCatching {
            am.getHistoricalProcessExitReasons(context.packageName, 0, 20)
        }.getOrNull() ?: return null

        val latest = reasons.firstOrNull { it.processName == listenerProcess } ?: return null
        val reason = latest.reason
        val isSystemKill = reason == ApplicationExitInfo.REASON_LOW_MEMORY ||
            reason == ApplicationExitInfo.REASON_OTHER ||
            reason == ApplicationExitInfo.REASON_EXCESSIVE_RESOURCE_USAGE ||
            reason == ApplicationExitInfo.REASON_FREEZER

        return ListenerKillReport(
            wasSystemKilled = isSystemKill,
            reasonCode = reason,
            reasonLabel = reasonName(reason),
            description = latest.description?.trim().orEmpty(),
            timestampMs = latest.timestamp,
        )
    }

    fun guidanceForDevice(): OemGuidance {
        val raw = (Build.MANUFACTURER ?: "Android").trim()
        val key = raw.lowercase(Locale.US)
        return when {
            key.contains("xiaomi") || key.contains("redmi") || key.contains("poco") -> OemGuidance(
                manufacturer = raw,
                dontKillMyAppUrl = "https://dontkillmyapp.com/xiaomi",
                checklist = listOf(
                    "Enable Autostart for Silver in App Info",
                    "Set Battery saver to No restrictions",
                    "Lock Silver in the Recents switcher",
                    "Enable Silver's silent keep-alive notification",
                ),
            )
            key.contains("samsung") -> OemGuidance(
                manufacturer = raw,
                dontKillMyAppUrl = "https://dontkillmyapp.com/samsung",
                checklist = listOf(
                    "Set Battery usage to Unrestricted",
                    "Add Silver to Never auto sleeping apps",
                    "Enable Silver's silent keep-alive notification",
                ),
            )
            key.contains("huawei") || key.contains("honor") -> OemGuidance(
                manufacturer = raw,
                dontKillMyAppUrl = "https://dontkillmyapp.com/huawei",
                checklist = listOf(
                    "Switch App launch to Manage manually (enable Auto-launch & Run in background)",
                    "Disable battery optimization for Silver",
                    "Enable Silver's silent keep-alive notification",
                ),
            )
            key.contains("oppo") || key.contains("realme") || key.contains("oneplus") -> OemGuidance(
                manufacturer = raw,
                dontKillMyAppUrl = "https://dontkillmyapp.com/oneplus",
                checklist = listOf(
                    "Allow background activity & Auto-launch",
                    "Disable Pause app activity if unused",
                    "Lock Silver in Recents and enable silent keep-alive notification",
                ),
            )
            key.contains("vivo") || key.contains("iqoo") -> OemGuidance(
                manufacturer = raw,
                dontKillMyAppUrl = "https://dontkillmyapp.com/vivo",
                checklist = listOf(
                    "Enable Autostart and High background power consumption",
                    "Enable Silver's silent keep-alive notification",
                ),
            )
            else -> OemGuidance(
                manufacturer = raw.ifEmpty { "Android" },
                dontKillMyAppUrl = "https://dontkillmyapp.com/",
                checklist = listOf(
                    "Set Battery usage to Unrestricted in App Info",
                    "Disable Pause app activity if unused",
                    "Enable Silver's silent keep-alive notification if kills persist",
                ),
            )
        }
    }

    private fun reasonName(code: Int): String = when (code) {
        ApplicationExitInfo.REASON_LOW_MEMORY -> "REASON_LOW_MEMORY"
        ApplicationExitInfo.REASON_OTHER -> "REASON_OTHER"
        ApplicationExitInfo.REASON_EXCESSIVE_RESOURCE_USAGE -> "REASON_EXCESSIVE_RESOURCE_USAGE"
        ApplicationExitInfo.REASON_FREEZER -> "REASON_FREEZER"
        ApplicationExitInfo.REASON_CRASH -> "REASON_CRASH"
        ApplicationExitInfo.REASON_CRASH_NATIVE -> "REASON_CRASH_NATIVE"
        ApplicationExitInfo.REASON_ANR -> "REASON_ANR"
        ApplicationExitInfo.REASON_USER_REQUESTED -> "REASON_USER_REQUESTED"
        ApplicationExitInfo.REASON_EXIT_SELF -> "REASON_EXIT_SELF"
        else -> "REASON_$code"
    }
}
