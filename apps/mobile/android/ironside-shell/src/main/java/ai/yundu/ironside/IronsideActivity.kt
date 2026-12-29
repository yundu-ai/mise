package ai.yundu.ironside

import android.app.Activity
import android.content.Context
import android.content.res.Configuration
import android.graphics.Matrix
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.view.Choreographer
import android.view.HapticFeedbackConstants
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.WindowInsets
import android.view.accessibility.AccessibilityNodeProvider
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.CursorAnchorInfo
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.ExtractedText
import android.view.inputmethod.ExtractedTextRequest
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import org.json.JSONObject

data class IronsideImeContext(
    val textBefore: String,
    val textAfter: String,
    val selectedText: String?,
    val composingText: String?,
    val windowStartUtf16: Int,
    val cursorUtf16Offset: Int,
    val selectionUtf16Start: Int,
    val selectionUtf16End: Int,
    val composingUtf16Start: Int?,
    val composingUtf16End: Int?,
) {
    val fullText: String get() = textBefore + textAfter

    fun clampToWindowOffset(documentUtf16Offset: Int): Int {
        val maxLen = fullText.length
        return (documentUtf16Offset - windowStartUtf16).coerceIn(0, maxLen)
    }
}

/**
 * Custom `SurfaceView` hosting the GPU surface while bridging Android's IME `InputConnection`
 * (`setComposingText` / `commitText` / `finishComposingText`) and TalkBack `AccessibilityNodeProvider`.
 */
class IronsideSurfaceView(
    context: Context,
    private val activity: IronsideActivity,
) : SurfaceView(context) {

    private val a11yProvider = IronsideAccessibilityProvider(
        hostView = this,
        exportSnapshotJson = { activity.exportA11ySnapshotJson() },
        dispatchActionJson = { json -> activity.dispatchA11yActionJson(json) },
        onDidDispatchAction = { activity.renderAndSyncA11y() },
    )

    init {
        isFocusable = true
        isFocusableInTouchMode = true
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
    }

    fun refreshAccessibilityTree() {
        a11yProvider.refreshSnapshot(notifyChange = true)
    }

    override fun getAccessibilityNodeProvider(): AccessibilityNodeProvider = a11yProvider

    override fun onCheckIsTextEditor(): Boolean = true

    override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection {
        outAttrs.inputType = InputType.TYPE_CLASS_TEXT
        outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI or EditorInfo.IME_ACTION_DONE
        return IronsideInputConnection(this, activity)
    }

    private class IronsideInputConnection(
        targetView: IronsideSurfaceView,
        private val activity: IronsideActivity,
    ) : BaseInputConnection(targetView, false) {

        override fun getTextBeforeCursor(n: Int, flags: Int): CharSequence? {
            if (n <= 0) return ""
            return activity.queryImeTextContext(n, 0)?.textBefore ?: ""
        }

        override fun getTextAfterCursor(n: Int, flags: Int): CharSequence? {
            if (n <= 0) return ""
            return activity.queryImeTextContext(0, n)?.textAfter ?: ""
        }

        override fun getSelectedText(flags: Int): CharSequence? {
            return activity.queryImeTextContext(0, 0)
                ?.selectedText
                ?.takeIf { it.isNotEmpty() }
        }

        override fun getExtractedText(request: ExtractedTextRequest?, flags: Int): ExtractedText? {
            val maxChars = request?.hintMaxChars?.takeIf { it > 0 } ?: 1024
            val ctx = activity.queryImeTextContext(maxChars, maxChars) ?: return null
            val fullText = ctx.fullText
            val localSelStart = ctx.clampToWindowOffset(ctx.selectionUtf16Start)
            val localSelEnd = ctx.clampToWindowOffset(ctx.selectionUtf16End)
                .coerceAtLeast(localSelStart)
            return ExtractedText().apply {
                text = fullText
                startOffset = ctx.windowStartUtf16
                partialStartOffset = -1
                partialEndOffset = -1
                selectionStart = localSelStart
                selectionEnd = localSelEnd
                this.flags = if (fullText.contains('\n')) 0 else ExtractedText.FLAG_SINGLE_LINE
            }
        }

        override fun setComposingText(text: CharSequence?, newCursorPosition: Int): Boolean {
            val preedit = text?.toString() ?: ""
            val byteLen = preedit.toByteArray(Charsets.UTF_8).size
            val cursor = if (newCursorPosition > 0) byteLen else 0
            activity.updateImePreedit(preedit, cursor, cursor)
            return true
        }

        override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
            val committed = text?.toString() ?: ""
            activity.updateImePreedit("", -1, -1)
            if (committed == "\n" || committed == "\r") {
                activity.dispatchSubmit()
            } else if (committed.isNotEmpty()) {
                activity.commitImeText(committed)
            }
            return true
        }

        override fun finishComposingText(): Boolean {
            activity.updateImePreedit("", -1, -1)
            return true
        }

        override fun deleteSurroundingText(beforeLength: Int, afterLength: Int): Boolean {
            if (beforeLength <= 0) {
                return afterLength <= 0
            }
            repeat(beforeLength) {
                activity.dispatchBackspace()
            }
            return true
        }

        override fun performEditorAction(editorAction: Int): Boolean {
            activity.dispatchSubmit()
            return true
        }

        override fun sendKeyEvent(event: KeyEvent): Boolean {
            if (event.action == KeyEvent.ACTION_DOWN) {
                when (event.keyCode) {
                    KeyEvent.KEYCODE_DEL -> {
                        activity.dispatchBackspace()
                        return true
                    }
                    KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                        activity.dispatchSubmit()
                        return true
                    }
                    KeyEvent.KEYCODE_TAB -> {
                        activity.dispatchSpecialKey(3)
                        return true
                    }
                    KeyEvent.KEYCODE_ESCAPE -> {
                        activity.dispatchSpecialKey(4)
                        return true
                    }
                    else -> {
                        val unicode = event.unicodeChar
                        if (unicode > 0) {
                            activity.commitImeText(String(Character.toChars(unicode)))
                            return true
                        }
                    }
                }
            }
            return super.sendKeyEvent(event)
        }
    }
}

open class IronsideActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private val mainHandler = Handler(Looper.getMainLooper())
    private var appHandle: Long = 0L
    private lateinit var surfaceView: IronsideSurfaceView
    private var surfaceActive: Boolean = false
    private var choreographerScheduled: Boolean = false
    private var lastSoftKeyboardVisible: Boolean = false
    private var lastImeSelectionKey: String = ""
    private var lastImeCursorAnchorKey: String = ""

    /**
     * Optional named business app factory registered via Rust `register_mobile_app_factory`.
     * Defaults to the `EXTRA_REGISTERED_APP_NAME` intent extra; if unset or unregistered,
     * startup falls back to `register_default_mobile_app_factory` and finally demo `TodoKernel`.
     */
    protected open fun registeredAppName(): String? =
        intent?.getStringExtra(EXTRA_REGISTERED_APP_NAME)

    private fun createAppHandle(): Long {
        val appName = registeredAppName()
        if (!appName.isNullOrEmpty()) {
            val named = nativeCreateRegistered(appName)
            if (named != 0L) return named
        }
        val defaultRegistered = nativeCreateDefaultRegistered()
        if (defaultRegistered != 0L) return defaultRegistered
        return nativeCreateTodoKernel()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        appHandle = createAppHandle()
        if (appHandle != 0L) {
            nativeRegisterRedrawCallback(appHandle, this)
            nativeRegisterHapticCallback(appHandle, this)
            syncColorScheme(resources.configuration)
        }

        surfaceView = IronsideSurfaceView(this, this)
        surfaceView.holder.addCallback(this)
        surfaceView.setOnApplyWindowInsetsListener { view, insets ->
            applyWindowInsets(insets)
            view.onApplyWindowInsets(insets)
        }
        setContentView(surfaceView)
        surfaceView.requestApplyInsets()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        syncColorScheme(newConfig)
    }

    /**
     * Routes hardware-keyboard and `adb shell input text` key events into the focused engine text
     * field while IME input is active. Soft keyboards normally deliver text through
     * [IronsideInputConnection], but injected/hardware keys never touch the InputConnection.
     */
    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (appHandle != 0L && lastSoftKeyboardVisible && event.action == KeyEvent.ACTION_DOWN) {
            when (event.keyCode) {
                KeyEvent.KEYCODE_DEL -> {
                    dispatchBackspace()
                    return true
                }
                KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                    dispatchSubmit()
                    return true
                }
                KeyEvent.KEYCODE_TAB -> {
                    dispatchSpecialKey(3)
                    return true
                }
                KeyEvent.KEYCODE_ESCAPE -> {
                    dispatchSpecialKey(4)
                    return true
                }
                else -> {
                    val unicode = event.unicodeChar
                    if (unicode > 0 && !event.isCtrlPressed && !event.isAltPressed && !event.isMetaPressed) {
                        commitImeText(String(Character.toChars(unicode)))
                        return true
                    }
                }
            }
        }
        return super.dispatchKeyEvent(event)
    }

    private fun syncColorScheme(config: Configuration) {
        if (appHandle == 0L) return
        val isDark = (config.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES
        if (nativeSetSystemColorScheme(appHandle, isDark) == 1 && surfaceActive) {
            renderAndSyncA11y()
        }
    }

    @Suppress("DEPRECATION")
    private fun applyWindowInsets(insets: WindowInsets) {
        if (appHandle == 0L) return
        val density = resources.displayMetrics.density.coerceAtLeast(1.0f)
        val topPx: Int
        val rightPx: Int
        val bottomPx: Int
        val leftPx: Int
        val imeBottomPx: Int

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val safe = insets.getInsets(
                WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()
            )
            topPx = safe.top
            rightPx = safe.right
            bottomPx = safe.bottom
            leftPx = safe.left
            imeBottomPx = insets.getInsets(WindowInsets.Type.ime()).bottom
        } else {
            topPx = insets.systemWindowInsetTop
            rightPx = insets.systemWindowInsetRight
            bottomPx = insets.systemWindowInsetBottom
            leftPx = insets.systemWindowInsetLeft
            imeBottomPx = 0
        }

        nativeSetSafeAreaInsets(
            appHandle,
            topPx / density,
            rightPx / density,
            bottomPx / density,
            leftPx / density
        )
        nativeSetSoftKeyboardHeight(appHandle, imeBottomPx / density)
        if (surfaceActive) {
            renderAndSyncA11y()
        }
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        if (appHandle == 0L) return
        val density = resources.displayMetrics.density
        val frame = holder.surfaceFrame
        if (nativeAttachSurface(appHandle, holder.surface, frame.width(), frame.height(), density) == 0) {
            surfaceActive = true
            renderAndSyncA11y()
            scheduleFrameTickIfNeeded()
        }
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (appHandle == 0L) return
        val density = resources.displayMetrics.density
        nativeResize(appHandle, width, height, density)
        renderAndSyncA11y()
        scheduleFrameTickIfNeeded()
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceActive = false
        stopFrameTicks()
        if (appHandle == 0L) return
        // Clears focus, releases active EditLeases, and drops the GPU surface while keeping KernelHandle alive.
        nativeOnBackground(appHandle)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (appHandle == 0L) return false
        val action = event.actionMasked
        if (action == MotionEvent.ACTION_DOWN && ::surfaceView.isInitialized) {
            surfaceView.requestFocus()
        }
        val timestampMs = event.eventTime
        var dirty = false

        when (action) {
            MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_POINTER_UP -> {
                val idx = event.actionIndex
                val rc = nativeOnMultiTouch(
                    appHandle,
                    event.getPointerId(idx).toLong(),
                    action,
                    event.getX(idx),
                    event.getY(idx),
                    timestampMs
                )
                dirty = rc == 1
            }
            MotionEvent.ACTION_MOVE -> {
                if (event.pointerCount <= 1) {
                    dirty = nativeOnTouchAt(appHandle, action, event.x, event.y, timestampMs) == 1
                } else {
                    for (idx in 0 until event.pointerCount) {
                        val rc = nativeOnMultiTouch(
                            appHandle,
                            event.getPointerId(idx).toLong(),
                            action,
                            event.getX(idx),
                            event.getY(idx),
                            timestampMs
                        )
                        if (rc == 1) dirty = true
                    }
                }
            }
            else -> {
                if (event.pointerCount <= 1) {
                    dirty = nativeOnTouchAt(appHandle, action, event.x, event.y, timestampMs) == 1
                } else {
                    val idx = event.actionIndex
                    dirty = nativeOnMultiTouch(
                        appHandle,
                        event.getPointerId(idx).toLong(),
                        action,
                        event.getX(idx),
                        event.getY(idx),
                        timestampMs
                    ) == 1
                }
            }
        }

        if (dirty && surfaceActive) {
            renderAndSyncA11y()
        }
        scheduleFrameTickIfNeeded()
        return true
    }

    override fun doFrame(frameTimeNanos: Long) {
        choreographerScheduled = false
        if (!surfaceActive || appHandle == 0L) return
        val nowMs = frameTimeNanos / 1_000_000L
        if (nativeAdvanceTime(appHandle, nowMs) == 1) {
            renderAndSyncA11y()
        }
        scheduleFrameTickIfNeeded()
    }

    private fun scheduleFrameTickIfNeeded() {
        if (!surfaceActive || appHandle == 0L || choreographerScheduled) return
        if (nativeNextDeadlineMs(appHandle) >= 0L) {
            choreographerScheduled = true
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    private fun stopFrameTicks() {
        if (choreographerScheduled) {
            Choreographer.getInstance().removeFrameCallback(this)
            choreographerScheduled = false
        }
    }

    fun renderAndSyncA11y() {
        if (appHandle == 0L) return
        if (surfaceActive) {
            nativeSyncAndRender(appHandle)
        }
        syncSoftKeyboardVisibility()
        syncImeSelectionToSystem()
        if (::surfaceView.isInitialized) {
            surfaceView.refreshAccessibilityTree()
        }
    }

    fun queryImeCaretRect(): FloatArray? {
        if (appHandle == 0L) return null
        return nativeImeCaretRect(appHandle)
    }

    fun queryImeTextContext(maxBeforeChars: Int, maxAfterChars: Int): IronsideImeContext? {
        if (appHandle == 0L) return null
        val raw = nativeImeTextContextJson(
            appHandle,
            maxBeforeChars.coerceAtLeast(0),
            maxAfterChars.coerceAtLeast(0),
        ) ?: return null
        return try {
            val obj = JSONObject(raw)
            IronsideImeContext(
                textBefore = obj.optString("text_before", ""),
                textAfter = obj.optString("text_after", ""),
                selectedText = if (obj.isNull("selected_text")) null else obj.optString("selected_text"),
                composingText = if (obj.isNull("composing_text")) null else obj.optString("composing_text"),
                windowStartUtf16 = obj.optInt("window_start_utf16", 0),
                cursorUtf16Offset = obj.optInt("cursor_utf16_offset", 0),
                selectionUtf16Start = obj.optInt("selection_utf16_start", 0),
                selectionUtf16End = obj.optInt("selection_utf16_end", 0),
                composingUtf16Start = if (obj.isNull("composing_utf16_start")) null else obj.optInt("composing_utf16_start"),
                composingUtf16End = if (obj.isNull("composing_utf16_end")) null else obj.optInt("composing_utf16_end"),
            )
        } catch (_: Exception) {
            null
        }
    }

    private fun syncImeSelectionToSystem() {
        if (appHandle == 0L || !lastSoftKeyboardVisible || !::surfaceView.isInitialized) return
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager ?: return
        val ctx = queryImeTextContext(0, 0) ?: return
        val compStart = if (
            ctx.composingUtf16Start != null &&
            ctx.composingUtf16End != null &&
            ctx.composingUtf16End > ctx.composingUtf16Start
        ) {
            ctx.composingUtf16Start
        } else {
            -1
        }
        val compEnd = if (compStart >= 0) ctx.composingUtf16End!! else -1

        val selKey = "${ctx.selectionUtf16Start}:${ctx.selectionUtf16End}:$compStart:$compEnd"
        if (selKey != lastImeSelectionKey) {
            lastImeSelectionKey = selKey
            imm.updateSelection(
                surfaceView,
                ctx.selectionUtf16Start,
                ctx.selectionUtf16End,
                compStart,
                compEnd,
            )
        }

        val caretRect = queryImeCaretRect()
        if (caretRect != null && caretRect.size >= 4) {
            val density = resources.displayMetrics.density.coerceAtLeast(1.0f)
            val xPx = caretRect[0] * density
            val topPx = caretRect[1] * density
            val bottomPx = topPx + caretRect[3].coerceAtLeast(1.0f) * density
            val loc = IntArray(2)
            surfaceView.getLocationOnScreen(loc)
            val anchorKey =
                "$selKey:${loc[0]}:${loc[1]}:${xPx.toInt()}:${topPx.toInt()}:${bottomPx.toInt()}"
            if (anchorKey != lastImeCursorAnchorKey) {
                lastImeCursorAnchorKey = anchorKey
                val matrix = Matrix().apply {
                    setTranslate(loc[0].toFloat(), loc[1].toFloat())
                }
                val builder = CursorAnchorInfo.Builder()
                    .setMatrix(matrix)
                    .setSelectionRange(ctx.selectionUtf16Start, ctx.selectionUtf16End)
                    .setInsertionMarkerLocation(
                        xPx,
                        topPx,
                        bottomPx,
                        bottomPx,
                        CursorAnchorInfo.FLAG_HAS_VISIBLE_REGION,
                    )
                if (compStart >= 0 && !ctx.composingText.isNullOrEmpty()) {
                    builder.setComposingText(compStart, ctx.composingText)
                }
                imm.updateCursorAnchorInfo(surfaceView, builder.build())
            }
        }
    }

    private fun syncSoftKeyboardVisibility() {
        if (appHandle == 0L || !::surfaceView.isInitialized) return
        val visible = nativeSoftKeyboardVisible(appHandle)
        if (visible == lastSoftKeyboardVisible) return
        lastSoftKeyboardVisible = visible
        lastImeSelectionKey = ""
        lastImeCursorAnchorKey = ""
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager ?: return
        if (visible) {
            surfaceView.requestFocus()
            imm.showSoftInput(surfaceView, InputMethodManager.SHOW_IMPLICIT)
        } else {
            imm.hideSoftInputFromWindow(surfaceView.windowToken, 0)
        }
    }

    /** Called by the soft keyboard / InputConnection bridge when UTF-8 text is committed. */
    fun commitImeText(text: String) {
        if (appHandle == 0L) return
        nativeOnTextInput(appHandle, text)
        renderAndSyncA11y()
    }

    /** Called by `InputConnection.setComposingText` for active CJK/Latin IME preedit spans. */
    fun updateImePreedit(text: String, cursorStart: Int = -1, cursorEnd: Int = -1) {
        if (appHandle == 0L) return
        nativeOnImePreedit(appHandle, text, cursorStart, cursorEnd)
        renderAndSyncA11y()
    }

    fun dispatchBackspace() {
        if (appHandle == 0L) return
        nativeOnBackspace(appHandle)
        renderAndSyncA11y()
    }

    fun dispatchSubmit() {
        if (appHandle == 0L) return
        nativeOnSubmit(appHandle)
        renderAndSyncA11y()
    }

    fun dispatchSpecialKey(keyCode: Int) {
        if (appHandle == 0L) return
        nativeOnKeySpecial(appHandle, keyCode)
        renderAndSyncA11y()
    }

    fun exportA11ySnapshotJson(): String? {
        if (appHandle == 0L) return null
        return nativeExportA11ySnapshotJson(appHandle)
    }

    fun dispatchA11yActionJson(actionJson: String): Int {
        if (appHandle == 0L) return -1
        return nativeDispatchA11yActionJson(appHandle, actionJson)
    }

    fun queryPendingApprovalsJson(): String? {
        if (appHandle == 0L) return null
        return nativePendingApprovalsJson(appHandle)
    }

    fun submitApprovalDecision(approvalId: Long, approve: Boolean, reason: String = ""): Int {
        if (appHandle == 0L) return -1
        val rc = nativeDecideApproval(appHandle, approvalId, approve, reason)
        renderAndSyncA11y()
        return rc
    }

    /**
     * Invoked from the JNI bridge when the `ironside-agent-kernel` worker thread requests a redraw.
     * MUST stay non-blocking: posts onto Android's main Looper and never re-enters JNI synchronously.
     */
    @Suppress("unused")
    fun onKernelRedrawRequested() {
        mainHandler.post {
            if (!isDestroyed && surfaceActive && appHandle != 0L) {
                renderAndSyncA11y()
                scheduleFrameTickIfNeeded()
            }
        }
    }

    /** Invoked from JNI when Rust triggers platform haptic feedback (`0..=6`). */
    @Suppress("unused")
    fun onHapticRequested(kindCode: Int) {
        mainHandler.post {
            if (isDestroyed || !::surfaceView.isInitialized) return@post
            val feedback = when (kindCode) {
                2 -> HapticFeedbackConstants.LONG_PRESS
                3 -> HapticFeedbackConstants.CLOCK_TICK
                else -> HapticFeedbackConstants.KEYBOARD_TAP
            }
            surfaceView.performHapticFeedback(feedback)
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        surfaceActive = false
        stopFrameTicks()
        if (appHandle != 0L) {
            nativeClearRedrawCallback(appHandle)
            nativeClearHapticCallback(appHandle)
            nativeDestroy(appHandle)
            appHandle = 0L
        }
    }

    // Layer B control-plane methods delegate to auto-generated `IronsideControlPlaneNative`
    // (`cargo run -p ironside-xtask -- bindgen`, ADR-0030; zero handwritten control-plane JNI).
    private fun nativeCreateDefaultRegistered(): Long =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeCreateDefaultRegistered()

    private fun nativeCreateRegistered(name: String): Long =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeCreateRegistered(name)

    private fun nativeCreateTodoKernel(): Long =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeCreateTodoKernel()

    private fun nativeTriggerHaptic(handle: Long, kindCode: Int): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeTriggerHaptic(handle, kindCode)

    private fun nativeOnImePreedit(handle: Long, text: String, cursorStart: Int, cursorEnd: Int): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeOnImePreedit(
            handle, text, cursorStart, cursorEnd
        )

    private fun nativeOnTextInput(handle: Long, text: String): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeTextInput(handle, text)

    private fun nativeOnBackspace(handle: Long): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeBackspace(handle)

    private fun nativeOnSubmit(handle: Long): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeSubmit(handle)

    private fun nativeOnKeySpecial(handle: Long, keyCode: Int): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeOnKeySpecial(handle, keyCode)

    private fun nativeImeCaretRect(handle: Long): FloatArray? =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeImeCaretRect(handle)

    private fun nativeImeTextContextJson(
        handle: Long,
        maxBeforeChars: Int,
        maxAfterChars: Int,
    ): String? =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeImeTextContext(
            handle, maxBeforeChars, maxAfterChars
        )

    private fun nativeSetSystemColorScheme(handle: Long, isDark: Boolean): Int {
        window?.decorView?.setBackgroundColor(
            if (isDark) 0xFF12161E.toInt() else 0xFFF5F7FA.toInt()
        )
        return ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeSetSystemColorScheme(
            handle, isDark
        )
    }

    private fun nativeRevision(handle: Long): Long =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeRevision(handle)

    private fun nativePendingApprovalsJson(handle: Long): String? =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativePendingApprovals(handle)

    private fun nativeDecideApproval(
        handle: Long,
        approvalId: Long,
        approve: Boolean,
        reason: String
    ): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeDecideApproval(
            handle, approvalId, approve, reason
        )

    private fun nativeExportA11ySnapshotJson(handle: Long): String? =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeExportA11ySnapshot(handle)

    private fun nativeDispatchA11yActionJson(handle: Long, actionJson: String): Int =
        ai.yundu.ironside.generated.IronsideControlPlaneNative.nativeDispatchA11yActionJson(
            handle, actionJson
        )

    // Layer A hot-path zero-allocation C-ABI JNI entries (`platform-shells/android/jni/ironside_jni.c`)
    private external fun nativeRegisterRedrawCallback(handle: Long, activity: IronsideActivity)
    private external fun nativeClearRedrawCallback(handle: Long)
    private external fun nativeRegisterHapticCallback(handle: Long, activity: IronsideActivity)
    private external fun nativeClearHapticCallback(handle: Long)
    private external fun nativeAttachSurface(handle: Long, surface: Surface, w: Int, h: Int, scale: Float): Int
    private external fun nativeResize(handle: Long, w: Int, h: Int, scale: Float)
    private external fun nativeOnTouch(handle: Long, actionMasked: Int, x: Float, y: Float): Int
    private external fun nativeOnTouchAt(handle: Long, actionMasked: Int, x: Float, y: Float, timestampMs: Long): Int
    private external fun nativeOnMultiTouch(
        handle: Long,
        pointerId: Long,
        actionMasked: Int,
        x: Float,
        y: Float,
        timestampMs: Long
    ): Int
    private external fun nativeSetSafeAreaInsets(
        handle: Long,
        top: Float,
        right: Float,
        bottom: Float,
        left: Float
    ): Int
    private external fun nativeSetSoftKeyboardHeight(handle: Long, logicalHeight: Float): Float
    private external fun nativeSoftKeyboardVisible(handle: Long): Boolean
    private external fun nativeAdvanceTime(handle: Long, nowMs: Long): Int
    private external fun nativeNextDeadlineMs(handle: Long): Long
    private external fun nativeOrientation(handle: Long): Int
    private external fun nativeOverscrollY(handle: Long): Float
    private external fun nativeSyncAndRender(handle: Long): Int
    private external fun nativeOnBackground(handle: Long)
    private external fun nativeDestroy(handle: Long)

    companion object {
        const val EXTRA_REGISTERED_APP_NAME = "ai.yundu.ironside.REGISTERED_APP_NAME"

        init {
            // `libmise_jni.so` statically links the Mise Rust mobile FFI (`mise-mobile-ffi`).
            System.loadLibrary("mise_jni")
        }
    }
}
