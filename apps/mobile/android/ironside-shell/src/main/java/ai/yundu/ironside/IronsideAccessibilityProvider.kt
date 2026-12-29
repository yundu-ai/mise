package ai.yundu.ironside

import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import org.json.JSONArray
import org.json.JSONObject

/**
 * Android TalkBack / Switch Access virtual accessibility tree provider backed by
 * `ironside_app_export_a11y_snapshot_json` and `ironside_app_dispatch_a11y_action_json`.
 *
 * Uses Android's built-in `org.json` parser with zero third-party dependencies.
 */
class IronsideAccessibilityProvider(
    private val hostView: View,
    private val exportSnapshotJson: () -> String?,
    private val dispatchActionJson: (String) -> Int,
    private val onDidDispatchAction: () -> Unit,
) : AccessibilityNodeProvider() {

    private data class ParsedA11yNode(
        val virtualId: Int,
        val rawIdKey: String,
        val numericId: Long?,
        val semanticKey: String?,
        val role: String,
        val label: String?,
        val value: String?,
        val description: String?,
        val selected: Boolean,
        val pressed: Boolean,
        val checked: Boolean?,
        val disabled: Boolean,
        val expanded: Boolean?,
        val focused: Boolean,
        val modal: Boolean,
        val readonly: Boolean,
        val x: Float,
        val y: Float,
        val width: Float,
        val height: Float,
        val childRawIds: List<String>,
        val supportedActions: Set<String>,
    )

    private var lastRevision: Long = -1L
    private var scaleFactor: Float = 1.0f
    private var rootRawId: String? = null
    private var focusRawId: String? = null
    private var nextVirtualId: Int = 1
    private var accessibilityFocusedId: Int = HOST_VIEW_ID

    private val stableKeyToVirtualId = LinkedHashMap<String, Int>()
    private val rawIdToNode = LinkedHashMap<String, ParsedA11yNode>()
    private val virtualIdToNode = LinkedHashMap<Int, ParsedA11yNode>()
    private val parentVirtualIdByChild = HashMap<Int, Int>()

    /** Refreshes the cached virtual tree from Rust and notifies TalkBack when revision changes. */
    fun refreshSnapshot(notifyChange: Boolean = true) {
        val rawJson = exportSnapshotJson() ?: return
        val previousRevision = lastRevision
        parseSnapshot(rawJson)
        if (notifyChange && previousRevision != -1L && lastRevision != previousRevision) {
            sendHostAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
        }
    }

    /**
     * Applies an incremental `A11yTreeUpdateDto` JSON delta (ADR-0040 §4) and triggers native
     * `LiveRegion` speech announcements via `View.announceForAccessibility`.
     */
    @Suppress("DEPRECATION")
    fun applyIncrementalUpdateJson(updateJson: String) {
        val rootObj = try {
            JSONObject(updateJson)
        } catch (_: Exception) {
            return
        }
        val isFull = rootObj.optBoolean("is_full_tree", false)
        if (isFull) {
            rawIdToNode.clear()
            virtualIdToNode.clear()
            parentVirtualIdByChild.clear()
        }
        lastRevision = rootObj.optLong("revision", lastRevision)
        scaleFactor = rootObj.optDouble("scale_factor", scaleFactor.toDouble()).toFloat()
        rootRawId = rootObj.opt("root_id")?.takeIf { it != JSONObject.NULL }?.toString()
        focusRawId = rootObj.opt("focus_id")?.takeIf { it != JSONObject.NULL }?.toString()

        val removed = rootObj.optJSONArray("removed_nodes")
        if (removed != null) {
            for (i in 0 until removed.length()) {
                val idKey = removed.opt(i)?.toString() ?: continue
                rawIdToNode.remove(idKey)?.let { old -> virtualIdToNode.remove(old.virtualId) }
            }
        }
        val updated = rootObj.optJSONArray("updated_nodes")
        if (updated != null && updated.length() > 0) {
            parseSnapshot(
                JSONObject()
                    .put("revision", lastRevision)
                    .put("scale_factor", scaleFactor)
                    .put("root_id", rootRawId)
                    .put("focus_id", focusRawId)
                    .put("nodes", updated)
                    .toString(),
            )
        }

        val announcements = rootObj.optJSONArray("live_announcements")
        if (announcements != null) {
            for (i in 0 until announcements.length()) {
                val ann = announcements.optJSONObject(i) ?: continue
                val msg = ann.optString("message", "")
                if (msg.isNotEmpty()) {
                    hostView.announceForAccessibility(msg)
                }
            }
        }
        sendHostAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
    }

    override fun createAccessibilityNodeInfo(virtualViewId: Int): AccessibilityNodeInfo? {
        if (rawIdToNode.isEmpty()) {
            refreshSnapshot(notifyChange = false)
        }
        if (virtualViewId == HOST_VIEW_ID) {
            val info = AccessibilityNodeInfo.obtain(hostView)
            hostView.onInitializeAccessibilityNodeInfo(info)
            info.packageName = hostView.context.packageName
            info.className = hostView.javaClass.name
            info.isVisibleToUser = true
            val rootNode = rootRawId?.let { rawIdToNode[it] }
            if (rootNode != null) {
                info.addChild(hostView, rootNode.virtualId)
            } else {
                for (node in virtualIdToNode.values) {
                    if (!parentVirtualIdByChild.containsKey(node.virtualId)) {
                        info.addChild(hostView, node.virtualId)
                    }
                }
            }
            return info
        }

        val node = virtualIdToNode[virtualViewId] ?: return null
        return buildVirtualNodeInfo(node)
    }

    override fun findFocus(focus: Int): AccessibilityNodeInfo? {
        return when (focus) {
            AccessibilityNodeInfo.FOCUS_ACCESSIBILITY -> {
                if (accessibilityFocusedId != HOST_VIEW_ID) {
                    createAccessibilityNodeInfo(accessibilityFocusedId)
                } else {
                    null
                }
            }
            AccessibilityNodeInfo.FOCUS_INPUT -> {
                val focusedNode = focusRawId?.let { rawIdToNode[it] }
                focusedNode?.let { createAccessibilityNodeInfo(it.virtualId) }
            }
            else -> null
        }
    }

    override fun performAction(virtualViewId: Int, action: Int, arguments: Bundle?): Boolean {
        if (virtualViewId == HOST_VIEW_ID) {
            return hostView.performAccessibilityAction(action, arguments)
        }
        val node = virtualIdToNode[virtualViewId] ?: return false
        return when (action) {
            AccessibilityNodeInfo.ACTION_CLICK -> {
                val ok = dispatchAction(node, "click", null)
                if (ok) {
                    sendVirtualEvent(virtualViewId, AccessibilityEvent.TYPE_VIEW_CLICKED)
                }
                ok
            }
            AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS -> {
                accessibilityFocusedId = virtualViewId
                dispatchAction(node, "focus", null)
                sendVirtualEvent(virtualViewId, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED)
                true
            }
            AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS -> {
                if (accessibilityFocusedId == virtualViewId) {
                    accessibilityFocusedId = HOST_VIEW_ID
                }
                dispatchAction(node, "blur", null)
                sendVirtualEvent(
                    virtualViewId,
                    AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED,
                )
                true
            }
            AccessibilityNodeInfo.ACTION_FOCUS -> dispatchAction(node, "focus", null)
            AccessibilityNodeInfo.ACTION_CLEAR_FOCUS -> dispatchAction(node, "blur", null)
            AccessibilityNodeInfo.ACTION_SET_TEXT -> {
                val text = arguments
                    ?.getCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE)
                    ?.toString()
                    ?: ""
                val payload = JSONObject()
                    .put("kind", "text")
                    .put("value", text)
                val ok = dispatchAction(node, "set_value", payload)
                if (ok) {
                    sendVirtualEvent(virtualViewId, AccessibilityEvent.TYPE_VIEW_TEXT_CHANGED)
                }
                ok
            }
            AccessibilityNodeInfo.ACTION_EXPAND -> dispatchAction(node, "expand", null)
            AccessibilityNodeInfo.ACTION_COLLAPSE -> dispatchAction(node, "collapse", null)
            else -> false
        }
    }

    @Suppress("DEPRECATION")
    private fun buildVirtualNodeInfo(node: ParsedA11yNode): AccessibilityNodeInfo {
        val info = AccessibilityNodeInfo.obtain(hostView, node.virtualId)
        info.packageName = hostView.context.packageName
        info.className = mapRoleToClassName(node.role)
        info.setSource(hostView, node.virtualId)
        if (node.semanticKey != null) {
            info.viewIdResourceName = "${hostView.context.packageName}:id/${node.semanticKey}"
        }

        val parentId = parentVirtualIdByChild[node.virtualId] ?: HOST_VIEW_ID
        if (parentId == HOST_VIEW_ID) {
            info.setParent(hostView)
        } else {
            info.setParent(hostView, parentId)
        }

        val role = node.role.lowercase()
        val isEditableField = role == "text_input" || role == "text_field" || role == "combobox"
        if (isEditableField) {
            info.text = node.value ?: ""
            info.contentDescription = node.label ?: node.description
            info.isEditable = !node.readonly && !node.disabled
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && node.label != null) {
                info.hintText = node.label
            }
        } else {
            info.text = node.label ?: node.value
            if (node.description != null && node.description != node.label) {
                info.contentDescription = node.description
            } else if (info.text == null && node.label != null) {
                info.contentDescription = node.label
            }
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            info.isHeading = (role == "heading")
        }

        info.isEnabled = !node.disabled
        info.isSelected = node.selected
        info.isFocused = node.focused
        info.isAccessibilityFocused = (node.virtualId == accessibilityFocusedId)
        info.isVisibleToUser = true

        val checkable = node.checked != null ||
            role == "check_box" ||
            role == "checkbox" ||
            role == "switch" ||
            role == "radio"
        info.isCheckable = checkable
        if (checkable) {
            info.isChecked = (node.checked == true)
        }

        val clickable = "click" in node.supportedActions ||
            role == "button" ||
            role == "check_box" ||
            role == "checkbox" ||
            role == "switch" ||
            role == "radio" ||
            role == "link" ||
            role == "tab" ||
            role == "menu_item"
        info.isClickable = clickable
        info.isFocusable = "focus" in node.supportedActions || clickable || isEditableField

        val scale = if (scaleFactor > 0.01f) {
            scaleFactor
        } else {
            hostView.resources.displayMetrics.density.coerceAtLeast(1.0f)
        }
        val left = (node.x * scale).toInt()
        val top = (node.y * scale).toInt()
        val right = ((node.x + node.width.coerceAtLeast(0f)) * scale).toInt()
        val bottom = ((node.y + node.height.coerceAtLeast(0f)) * scale).toInt()
        info.setBoundsInParent(Rect(left, top, right, bottom))

        val loc = IntArray(2)
        hostView.getLocationOnScreen(loc)
        info.setBoundsInScreen(Rect(left + loc[0], top + loc[1], right + loc[0], bottom + loc[1]))

        if (node.virtualId == accessibilityFocusedId) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS)
        } else {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS)
        }
        if (clickable) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK)
        }
        if (info.isFocusable) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_FOCUS)
        }
        if (isEditableField || "set_value" in node.supportedActions) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SET_TEXT)
        }
        if ("expand" in node.supportedActions) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_EXPAND)
        }
        if ("collapse" in node.supportedActions) {
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_COLLAPSE)
        }

        for (childRawId in node.childRawIds) {
            val childNode = rawIdToNode[childRawId] ?: continue
            info.addChild(hostView, childNode.virtualId)
        }
        return info
    }

    private fun dispatchAction(
        node: ParsedA11yNode,
        actionName: String,
        payload: JSONObject?,
    ): Boolean {
        val req = JSONObject()
        if (!node.semanticKey.isNullOrEmpty()) {
            req.put("target_key", node.semanticKey)
        } else if (node.numericId != null) {
            req.put("target_id", node.numericId)
        } else {
            return false
        }
        req.put("action", actionName)
        if (payload != null) {
            req.put("payload", payload)
        }
        val rc = dispatchActionJson(req.toString())
        if (rc == 0) {
            onDidDispatchAction()
            return true
        }
        return false
    }

    private fun parseSnapshot(rawJson: String) {
        val rootObj = try {
            JSONObject(rawJson)
        } catch (_: Exception) {
            return
        }
        lastRevision = rootObj.optLong("revision", lastRevision)
        scaleFactor = rootObj.optDouble("scale_factor", 1.0).toFloat()
        rootRawId = readIdKey(rootObj, "root_id")
        focusRawId = readIdKey(rootObj, "focus_id")

        rawIdToNode.clear()
        virtualIdToNode.clear()
        parentVirtualIdByChild.clear()

        val nodesArr = rootObj.optJSONArray("nodes") ?: JSONArray()
        for (i in 0 until nodesArr.length()) {
            val obj = nodesArr.optJSONObject(i) ?: continue
            val rawIdKey = readIdKey(obj, "id") ?: continue
            val semanticKey = optNullableString(obj, "semantic_key")
            val stableKey = semanticKey ?: rawIdKey
            val virtualId = stableKeyToVirtualId.getOrPut(stableKey) { nextVirtualId++ }
            val numericId = when (val raw = obj.opt("id")) {
                is Number -> raw.toLong()
                else -> rawIdKey.toLongOrNull()
            }

            val stateObj = obj.optJSONObject("state") ?: JSONObject()
            val boundsObj = obj.optJSONObject("bounds") ?: JSONObject()

            val children = mutableListOf<String>()
            val childrenArr = obj.optJSONArray("children")
            if (childrenArr != null) {
                for (c in 0 until childrenArr.length()) {
                    val childKey = childrenArr.opt(c)?.toString()
                    if (!childKey.isNullOrEmpty() && childKey != "null") {
                        children.add(childKey)
                    }
                }
            }

            val actions = HashSet<String>()
            val actionsArr = obj.optJSONArray("supported_actions")
            if (actionsArr != null) {
                for (a in 0 until actionsArr.length()) {
                    val name = actionsArr.optString(a, "")
                    if (name.isNotEmpty()) {
                        actions.add(name)
                    }
                }
            }

            val parsed = ParsedA11yNode(
                virtualId = virtualId,
                rawIdKey = rawIdKey,
                numericId = numericId,
                semanticKey = semanticKey,
                role = obj.optString("role", "unknown"),
                label = optNullableString(obj, "label"),
                value = optNullableString(obj, "value"),
                description = optNullableString(obj, "description"),
                selected = stateObj.optBoolean("selected", false),
                pressed = stateObj.optBoolean("pressed", false),
                checked = if (stateObj.has("checked") && !stateObj.isNull("checked")) {
                    stateObj.optBoolean("checked")
                } else {
                    null
                },
                disabled = stateObj.optBoolean("disabled", false),
                expanded = if (stateObj.has("expanded") && !stateObj.isNull("expanded")) {
                    stateObj.optBoolean("expanded")
                } else {
                    null
                },
                focused = stateObj.optBoolean("focused", false),
                modal = stateObj.optBoolean("modal", false),
                readonly = stateObj.optBoolean("readonly", false),
                x = boundsObj.optDouble("x", 0.0).toFloat(),
                y = boundsObj.optDouble("y", 0.0).toFloat(),
                width = boundsObj.optDouble("width", 0.0).toFloat(),
                height = boundsObj.optDouble("height", 0.0).toFloat(),
                childRawIds = children,
                supportedActions = actions,
            )
            rawIdToNode[rawIdKey] = parsed
            virtualIdToNode[virtualId] = parsed
        }

        for (node in rawIdToNode.values) {
            for (childRawId in node.childRawIds) {
                val child = rawIdToNode[childRawId] ?: continue
                parentVirtualIdByChild[child.virtualId] = node.virtualId
            }
        }
    }

    private fun readIdKey(obj: JSONObject, field: String): String? {
        if (!obj.has(field) || obj.isNull(field)) return null
        return obj.opt(field)?.toString()
    }

    private fun optNullableString(obj: JSONObject, field: String): String? {
        if (!obj.has(field) || obj.isNull(field)) return null
        return obj.optString(field, "")
    }

    private fun mapRoleToClassName(role: String): String {
        return when (role.lowercase()) {
            "button", "menu_item", "disclosure", "tab" -> "android.widget.Button"
            "check_box", "checkbox" -> "android.widget.CheckBox"
            "switch" -> "android.widget.Switch"
            "radio" -> "android.widget.RadioButton"
            "text_input", "text_field", "combobox" -> "android.widget.EditText"
            "slider", "spin_button" -> "android.widget.SeekBar"
            "progress_bar", "meter", "spinner" -> "android.widget.ProgressBar"
            "image", "graphics_object", "canvas" -> "android.widget.ImageView"
            "list" -> "android.widget.ListView"
            "dialog", "alert_dialog" -> "android.app.Dialog"
            "text", "label", "heading", "paragraph", "code", "blockquote", "link", "status", "alert" ->
                "android.widget.TextView"
            else -> "android.view.View"
        }
    }

    @Suppress("DEPRECATION")
    private fun sendHostAccessibilityEvent(eventType: Int) {
        val parent = hostView.parent ?: return
        val event = AccessibilityEvent.obtain(eventType)
        event.packageName = hostView.context.packageName
        event.className = hostView.javaClass.name
        event.setSource(hostView)
        parent.requestSendAccessibilityEvent(hostView, event)
    }

    @Suppress("DEPRECATION")
    private fun sendVirtualEvent(virtualViewId: Int, eventType: Int) {
        val parent = hostView.parent ?: return
        val event = AccessibilityEvent.obtain(eventType)
        event.packageName = hostView.context.packageName
        event.className = virtualIdToNode[virtualViewId]?.let { mapRoleToClassName(it.role) }
            ?: "android.view.View"
        event.setSource(hostView, virtualViewId)
        parent.requestSendAccessibilityEvent(hostView, event)
    }
}
