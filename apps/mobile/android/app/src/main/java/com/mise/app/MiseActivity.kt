package com.mise.app

import ai.yundu.ironside.IronsideActivity
import android.content.res.Configuration
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.system.Os
import android.view.SurfaceHolder
import java.io.File

/**
 * Mise Android host activity.
 *
 * Extends Ironside's reusable SurfaceView/JNI shell (`ai.yundu.ironside.IronsideActivity`, which owns
 * the render loop, touch/IME/a11y plumbing and Layer B control-plane JNI) and adds the Mise-specific
 * glue mirrored from `apps/mobile/ios/App/MiseAppDelegate.swift`:
 * - sets `MISE_DATA_DIR` to the app-private files directory before the Rust runtime opens SQLite;
 * - registers the `MobileApp` factory with `mise_mobile_register()` before the app handle is created;
 * - pushes OS preferred locales;
 * - keeps the responsive logical viewport width in sync with the surface size;
 * - drives `mise_mobile_tick()` (cooking timers, draft animations) on a 100 ms UI-thread cadence.
 */
class MiseActivity : IronsideActivity() {
    private val tickHandler = Handler(Looper.getMainLooper())
    private var tickScheduled = false
    private var lastTickMs = 0L
    private val tickRunnable = object : Runnable {
        override fun run() {
            tickScheduled = false
            val now = SystemClock.uptimeMillis()
            val dt = (now - lastTickMs).coerceIn(1L, 1000L)
            lastTickMs = now
            if (nativeMiseTick(dt)) {
                renderAndSyncA11y()
            }
            scheduleTick()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        configureDataDirectory()
        syncPreferredLocales()
        nativeMiseRegister()
        super.onCreate(savedInstanceState)
    }

    override fun onResume() {
        super.onResume()
        lastTickMs = SystemClock.uptimeMillis()
        scheduleTick()
    }

    override fun onPause() {
        tickHandler.removeCallbacks(tickRunnable)
        tickScheduled = false
        super.onPause()
    }

    override fun onDestroy() {
        tickHandler.removeCallbacks(tickRunnable)
        tickScheduled = false
        super.onDestroy()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        pushViewportWidth(width, height)
        super.surfaceChanged(holder, format, width, height)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        val metrics = resources.displayMetrics
        if (metrics.widthPixels > 0 && metrics.density > 0f) {
            nativeMiseSetViewportWidth(metrics.widthPixels / metrics.density)
            renderAndSyncA11y()
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (nativeMiseBack()) {
            renderAndSyncA11y()
            return
        }
        super.onBackPressed()
    }

    private fun pushViewportWidth(width: Int, height: Int) {
        val density = resources.displayMetrics.density
        val logicalWidth = if (density > 0f) width / density else 0f
        if (logicalWidth > 0f && height > 0) {
            nativeMiseSetViewportWidth(logicalWidth)
        }
    }

    private fun scheduleTick() {
        if (!tickScheduled) {
            tickScheduled = true
            tickHandler.postDelayed(tickRunnable, TICK_INTERVAL_MS)
        }
    }

    private fun configureDataDirectory() {
        try {
            val dir = File(filesDir, "mise-data")
            if (!dir.exists()) {
                dir.mkdirs()
            }
            Os.setenv("MISE_DATA_DIR", dir.absolutePath, true)
        } catch (_: Throwable) {
            // Fall back to Rust's default data-dir resolution; the UI still opens (demo fallback path).
        }
    }

    private fun syncPreferredLocales() {
        try {
            val tags = resources.configuration.locales.toLanguageTags()
            if (tags.isNotBlank()) {
                nativeMiseSetPreferredLocales(tags)
            }
        } catch (_: Throwable) {
        }
    }

    private external fun nativeMiseRegister()
    private external fun nativeMiseBack(): Boolean
    private external fun nativeMiseSetViewportWidth(logicalWidth: Float)
    private external fun nativeMiseTick(dtMs: Long): Boolean
    private external fun nativeMiseSetPreferredLocales(localesCsv: String)

    companion object {
        private const val TICK_INTERVAL_MS = 100L
    }
}
