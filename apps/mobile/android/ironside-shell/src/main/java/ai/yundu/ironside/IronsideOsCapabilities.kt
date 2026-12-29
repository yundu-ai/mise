package ai.yundu.ironside

import ai.yundu.ironside.generated.IronsideControlPlane
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.BatteryManager
import android.os.Build
import android.os.PowerManager
import org.json.JSONObject

/**
 * Single-source declarative 8-domain OS capabilities adapter for Android (ADR-0035 / Ticket 09).
 *
 * Delegates governance and transport strictly through generated `IronsideControlPlane` bindings —
 * zero new hand-written JNI control-plane functions.
 */
enum class IronsideOsErrorCode(val wireName: String) {
    DENIED("denied"),
    RESTRICTED("restricted"),
    PERMANENTLY_DENIED("permanently_denied"),
    CANCELLED("cancelled"),
    UNAVAILABLE("unavailable"),
    UNSUPPORTED("unsupported"),
    INVALID_INPUT("invalid_input"),
    INTERNAL("internal"),
}

data class IronsideOsDispatchResult(
    val rc: Int,
    val json: JSONObject?,
)

class IronsideOsCapabilitiesBridge(private val context: Context) {

    fun dispatchGovernedAction(
        handle: Long,
        action: String,
        actor: String = "human",
        params: JSONObject = JSONObject(),
    ): IronsideOsDispatchResult {
        val envelope = JSONObject()
            .put("action", action)
            .put("actor", actor)
            .put("params", params)
        val rc = IronsideControlPlane.dispatchOsCapabilityJson(handle, envelope.toString())
        val raw = IronsideControlPlane.takeOsCapabilityResultJson(handle)
        val parsed = raw?.let { runCatching { JSONObject(it) }.getOrNull() }
        return IronsideOsDispatchResult(rc, parsed)
    }

    /**
     * Normalizes Android permission / BiometricPrompt / SAF cancellation states across API 29-36
     * (including Android 13+ granular media permissions) into structured cross-platform codes.
     */
    fun normalizePermissionOutcome(granted: Boolean, shouldShowRationale: Boolean): IronsideOsErrorCode {
        return when {
            granted -> IronsideOsErrorCode.INTERNAL
            shouldShowRationale -> IronsideOsErrorCode.DENIED
            else -> IronsideOsErrorCode.PERMANENTLY_DENIED
        }
    }

    fun normalizeBiometricErrorCode(errorCode: Int): IronsideOsErrorCode {
        return when (errorCode) {
            10, 13 -> IronsideOsErrorCode.CANCELLED
            7, 9 -> IronsideOsErrorCode.RESTRICTED
            1, 11, 12, 14 -> IronsideOsErrorCode.UNAVAILABLE
            else -> IronsideOsErrorCode.DENIED
        }
    }

    fun readPlainClipboardText(): String? {
        val mgr = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return null
        val clip: ClipData = mgr.primaryClip ?: return null
        if (clip.itemCount <= 0) return null
        return clip.getItemAt(0).coerceToText(context)?.toString()
    }

    fun sampleDeviceState(): JSONObject {
        val bm = context.getSystemService(Context.BATTERY_SERVICE) as? BatteryManager
        val pm = context.getSystemService(Context.POWER_SERVICE) as? PowerManager
        val pct = bm?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY) ?: -1
        val thermal = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && pm != null) {
            when (pm.currentThermalStatus) {
                PowerManager.THERMAL_STATUS_NONE -> "nominal"
                PowerManager.THERMAL_STATUS_LIGHT, PowerManager.THERMAL_STATUS_MODERATE -> "fair"
                PowerManager.THERMAL_STATUS_SEVERE -> "serious"
                else -> "critical"
            }
        } else {
            "unknown"
        }
        return JSONObject()
            .put("battery_level", if (pct in 0..100) pct / 100.0 else -1.0)
            .put("low_power_mode", pm?.isPowerSaveMode == true)
            .put("thermal_state", thermal)
    }
}
