package ai.yundu.ironside

import android.content.Context
import android.graphics.Outline
import android.view.View
import android.view.ViewOutlineProvider
import android.widget.FrameLayout
import kotlin.math.roundToInt

/**
 * Dual-mode Android Native View Island host (ADR-0011 / ADR-0035 §3).
 *
 * Manages OverlayHost native views inside a coordinated FrameLayout alongside TextureBacked
 * AHardwareBuffer hook registration while blocking WebView factory names inside Ironside's
 * zero-WebView core boundary.
 */
enum class IslandCompositionMode(val wireName: String) {
    OVERLAY_HOST("overlay_host"),
    TEXTURE_BACKED("texture_backed"),
}

fun interface NativeIslandFactory {
    fun createView(context: Context, id: Long, kind: String, mode: IslandCompositionMode): View
}

class IronsideNativeIslandHost(
    private val container: FrameLayout,
    private val onFocusChanged: (Long, Boolean) -> Unit = { _, _ -> },
) {
    private val factories = mutableMapOf<String, NativeIslandFactory>()
    private val liveViews = mutableMapOf<Long, View>()
    private val externalTextures = mutableMapOf<Long, Long>()
    private val occludedIds = mutableSetOf<Long>()
    private var focusedId: Long? = null

    fun attachExternalTexture(id: Long, textureHandleId: Long) {
        externalTextures[id] = textureHandleId
    }

    fun registerFactory(kind: String, factory: NativeIslandFactory): Boolean {
        val lower = kind.trim().lowercase()
        if (lower.isEmpty() || lower.contains("webview") || lower.contains("web_view")) {
            return false
        }
        factories[kind] = factory
        return true
    }

    fun mount(
        id: Long,
        kind: String,
        mode: IslandCompositionMode,
        xPx: Float,
        yPx: Float,
        widthPx: Float,
        heightPx: Float,
        cornerRadiusPx: Float,
    ): Boolean {
        val factory = factories[kind] ?: return false
        unmount(id)
        val view = factory.createView(container.context, id, kind, mode)
        applyGeometry(view, xPx, yPx, widthPx, heightPx, cornerRadiusPx)
        view.visibility = if (mode == IslandCompositionMode.TEXTURE_BACKED || occludedIds.contains(id)) {
            View.GONE
        } else {
            View.VISIBLE
        }
        container.addView(view)
        liveViews[id] = view
        return true
    }

    fun updateGeometry(
        id: Long,
        xPx: Float,
        yPx: Float,
        widthPx: Float,
        heightPx: Float,
        cornerRadiusPx: Float,
    ) {
        val view = liveViews[id] ?: return
        applyGeometry(view, xPx, yPx, widthPx, heightPx, cornerRadiusPx)
    }

    fun setOccluded(id: Long, occluded: Boolean) {
        if (occluded) {
            occludedIds.add(id)
            if (focusedId == id) blur(id)
        } else {
            occludedIds.remove(id)
        }
        liveViews[id]?.visibility = if (occluded) View.GONE else View.VISIBLE
    }

    fun focus(id: Long) {
        val prev = focusedId
        if (prev != null && prev != id) blur(prev)
        val view = liveViews[id] ?: return
        if (view.visibility != View.VISIBLE) return
        focusedId = id
        view.requestFocus()
        onFocusChanged(id, true)
    }

    fun blur(id: Long) {
        val view = liveViews[id] ?: return
        view.clearFocus()
        if (focusedId == id) focusedId = null
        onFocusChanged(id, false)
    }

    fun onGpuSurfaceTouch() {
        focusedId?.let { blur(it) }
    }

    fun suspendBackground() {
        onGpuSurfaceTouch()
        for (view in liveViews.values) {
            view.visibility = View.GONE
        }
    }

    fun unmount(id: Long) {
        if (focusedId == id) blur(id)
        occludedIds.remove(id)
        externalTextures.remove(id)
        liveViews.remove(id)?.let { container.removeView(it) }
    }

    fun unmountAll() {
        for (id in liveViews.keys.toList()) {
            unmount(id)
        }
    }

    private fun applyGeometry(
        view: View,
        xPx: Float,
        yPx: Float,
        widthPx: Float,
        heightPx: Float,
        cornerRadiusPx: Float,
    ) {
        val params = FrameLayout.LayoutParams(
            widthPx.roundToInt().coerceAtLeast(1),
            heightPx.roundToInt().coerceAtLeast(1),
        )
        params.leftMargin = xPx.roundToInt()
        params.topMargin = yPx.roundToInt()
        view.layoutParams = params
        if (cornerRadiusPx > 0f) {
            view.clipToOutline = true
            view.outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(v: View, outline: Outline) {
                    outline.setRoundRect(0, 0, v.width, v.height, cornerRadiusPx)
                }
            }
        } else {
            view.clipToOutline = false
        }
    }
}
