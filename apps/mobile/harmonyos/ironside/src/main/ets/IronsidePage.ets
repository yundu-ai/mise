import { dispatchMiseAction } from './MiseActions';
import { common } from '@kit.AbilityKit';
import { inputMethod } from '@kit.IMEKit';
import { i18n } from '@kit.LocalizationKit';
import displaySync from '@ohos.graphics.displaySync';
import ironsideNativeRaw from 'libironside_napi.so';
import type { IronsideNativeModule } from './generated/index';
import {
  A11yTreeUpdatePayload,
  IronsideAccessibilityBridge,
} from './IronsideAccessibilityBridge';
import {
  IronsideNativeIslandHost,
  NativeControlModel,
} from './IronsideNativeIslandHost';
import { IronsideOsCapabilitiesBridge } from './IronsideOsCapabilities';

interface MiseNativeBridge extends IronsideNativeModule {
  miseSetSafeArea(top: number, bottom: number): number;
  miseSetViewportWidth(logicalWidth: number): number;
  misePoll(): string;
  miseEvent(raw: string): number;
  miseBack(): number;
  miseTick(dtMs: number): number;
  miseSetPreferredLocales(localesCsv: string): number;
}

const ironsideNative: MiseNativeBridge = ironsideNativeRaw as MiseNativeBridge;

interface IronsideA11yNode {
  id: number;
  semantic_key?: string;
  role: string;
  label?: string;
  value?: string;
  description?: string;
}

interface IronsideA11ySnapshot {
  revision: number;
  scale_factor: number;
  root_id?: number;
  focus_id?: number;
  nodes: IronsideA11yNode[];
}

interface IronsideA11yActionPayload {
  kind: 'text' | 'numeric';
  value: string | number;
}

interface IronsideA11yActionRequest {
  target_id?: number;
  target_key?: string;
  action: string;
  payload?: IronsideA11yActionPayload;
}

interface IronsideImeRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface IronsideImeContext {
  caret_rect: IronsideImeRect;
  control_rect: IronsideImeRect;
  selection_rects: IronsideImeRect[];
  text_before: string;
  text_after: string;
  selected_text?: string;
  composing_text?: string;
  window_start_utf16: number;
  cursor_utf16_offset: number;
  selection_utf16_start: number;
  selection_utf16_end: number;
  composing_utf16_start?: number | null;
  composing_utf16_end?: number | null;
}

interface IronsidePreviewViewport {
  logical_width: number;
  logical_height: number;
  scale_factor: number;
  safe_area: [number, number, number, number];
  platform: string;
  dark_mode: boolean;
  font_scale: number;
  reduce_motion: boolean;
}

@Component
export struct IronsidePage {
  registerBack?: (handler: () => boolean) => void;
  private xComponentController: XComponentController = new XComponentController();
  private imeController: inputMethod.InputMethodController = inputMethod.getController();
  private osCapabilities: IronsideOsCapabilitiesBridge = new IronsideOsCapabilitiesBridge();
  private nativeIslandHost: IronsideNativeIslandHost = new IronsideNativeIslandHost();
  private a11yBridge: IronsideAccessibilityBridge = new IronsideAccessibilityBridge();
  private imeAttached: boolean = false;
  private alive: boolean = false;
  private clockStartMs: number = 0;
  private tickTimerId: number = -1;
  private miseTickTimerId: number = -1;
  private lastMiseTickMs: number = 0;
  private lastViewportWidthVp: number = -1;
  private rootGlobalTopVp: number = Number.POSITIVE_INFINITY;
  private lastA11yRevision: number = -1;
  private lastCursorKey: string = '';
  private lastSafeAreaLogical: [number, number, number, number] = [0, 0, 0, 0];
  private previewUriHandler: ((uri: string) => void) | null = null;
  private previewDisconnectHandler: (() => void) | null = null;
  private previewControlEventHandler: ((eventJson: string) => void) | null = null;
  registeredAppName: string = '';

  @State a11ySummary: string = 'Ironside Surface';
  @State a11yFocusedLabel: string = '';
  @State imeProxyText: string = '';
  @State nativeControls: NativeControlModel[] = [];
  @State previewBannerText: string = '';
  @StorageProp('currentColorMode') @Watch('onColorModeChange') currentColorMode: number = 1;
  @StorageProp('ironside_safe_top_px') @Watch('onSafeAreaChange') safeTopPx: number = 0;
  @StorageProp('ironside_safe_bottom_px') @Watch('onSafeAreaChange') safeBottomPx: number = 0;

  private createAppWithFallback(): void {
    if (
      this.registeredAppName.length > 0 &&
      ironsideNative.createRegistered(this.registeredAppName) === 0
    ) {
      return;
    }
    if (ironsideNative.createDefaultRegistered() === 0) {
      return;
    }
    ironsideNative.createTodoKernel();
  }

  aboutToAppear(): void {
    this.alive = true;
    this.clockStartMs = Date.now();
    try {
      const ctx = getContext(this) as common.UIAbilityContext;
      this.osCapabilities.attachContext(ctx);
    } catch {
      // Context optional during headless preview.
    }
    ironsideNative.setDisplayScale(vp2px(1));
    this.syncPreferredLocales();
    this.createAppWithFallback();
    this.applySafeAreaFromStorage();
    this.syncColorScheme();
    this.registerBack?.((): boolean => {
      if (!this.alive || ironsideNative.miseBack() !== 1) return false;
      this.syncAndRenderWithBridges();
      return true;
    });
    this.startMiseTickLoop();
    this.registerImeListeners();
    // N-API bridge delivers worker wakeups via `napi_call_threadsafe_function(..., napi_tsfn_nonblocking)`.
    // Never synchronously block the ArkUI main thread inside the native callback.
    ironsideNative.registerRedrawCallback(() => {
      if (!this.alive) {
        return;
      }
      this.syncAndRenderWithBridges();
      this.ensureAnimationTickLoop();
    });
  }

  onPageShow(): void {
    ironsideNative.resumeSurface();
    this.syncAndRenderWithBridges();
    this.ensureAnimationTickLoop();
    this.startMiseTickLoop();
  }

  onPageHide(): void {
    this.stopAnimationTickLoop();
    this.stopMiseTickLoop();
    this.detachIme();
    this.nativeIslandHost.suspendBackground();
    this.nativeControls = this.nativeIslandHost.controlModels();
    // Clears focus, releases active EditLeases, and drops GPU surface while keeping KernelHandle alive.
    ironsideNative.onBackground();
  }

  aboutToDisappear(): void {
    this.registerBack?.((): boolean => false);
    this.alive = false;
    this.previewDisconnectHandler?.();
    this.stopAnimationTickLoop();
    this.stopMiseTickLoop();
    this.unregisterImeListeners();
    this.detachIme();
    this.nativeIslandHost.unmountAll();
    this.nativeControls = [];
    ironsideNative.clearRedrawCallback();
    ironsideNative.clearHapticCallback();
    ironsideNative.destroy();
  }

  /** Deep Link / App Linking intake hook invoked from `EntryAbility.onCreate` / `onNewWant`. */
  handleIncomingUri(uri: string): void {
    if (uri.startsWith('ironside-dev://')) {
      this.previewUriHandler?.(uri);
      return;
    }
    this.osCapabilities.enqueueIncomingUri(uri);
    if (this.alive) {
      this.syncAndRenderWithBridges();
    }
  }

  /** Registers optional debug-only live preview callbacks (zero Debug class references in Release). */
  registerPreviewHooks(
    onPreviewUri: (uri: string) => void,
    onDisconnect: () => void,
    onControlEvent: (eventJson: string) => void,
  ): void {
    this.previewUriHandler = onPreviewUri;
    this.previewDisconnectHandler = onDisconnect;
    this.previewControlEventHandler = onControlEvent;
  }

  /** Captures current viewport metrics for Debug Live Preview `hello` / `viewport_changed`. */
  capturePreviewViewport(): IronsidePreviewViewport {
    const scale = Math.max(1, vp2px(1));
    return {
      logical_width: 390,
      logical_height: 844,
      scale_factor: scale,
      safe_area: this.lastSafeAreaLogical,
      platform: 'harmonyos',
      dark_mode: this.currentColorMode === 0,
      font_scale: 1.0,
      reduce_motion: false,
    };
  }

  /** Applies a remote preview `RenderScene` frame notification and triggers a bridge sync. */
  applyPreviewSceneJson(wrappedSceneJson: string): void {
    if (!this.alive || wrappedSceneJson.length === 0) {
      return;
    }
    this.syncAndRenderWithBridges();
  }

  /** Applies filtered remote `.native()` controls JSON from Debug Live Preview. */
  applyPreviewNativeControls(controlsJson: string): void {
    if (!this.alive || controlsJson.length === 0) {
      return;
    }
    this.nativeControls = this.nativeIslandHost.syncFromEngineJson(controlsJson);
  }

  /** Updates optional Debug Live Preview rebuilding banner text (empty hides the capsule). */
  setPreviewRebuildingBanner(reason: string | null): void {
    this.previewBannerText = reason ? reason.trim() : '';
  }

  /** Native 8-domain OS capability callback entry ready for N-API host binding. */
  executeNativeOsCapabilityJson(requestJson: string): string {
    return this.osCapabilities.executeNativeRequestJson(requestJson);
  }

  onColorModeChange(): void {
    this.syncColorScheme();
  }

  onSafeAreaChange(): void {
    if (this.alive) {
      this.applySafeAreaFromStorage();
    }
  }

  private applySafeAreaFromStorage(): void {
    const statusBarVp = px2vp(Math.max(0, this.safeTopPx));
    const top = Number.isFinite(this.rootGlobalTopVp)
      ? Math.max(0, statusBarVp - this.rootGlobalTopVp)
      : 0;
    const bottom = px2vp(Math.max(0, this.safeBottomPx));
    this.updateSafeAreaInsets(top, 0, bottom, 0);
  }

  private syncPreferredLocales(): void {
    try {
      const locale = i18n.System.getSystemLocale();
      if (locale.length > 0) {
        ironsideNative.miseSetPreferredLocales(locale);
      }
    } catch {
      // Keep the runtime fallback locale when the system locale API is unavailable.
    }
  }

  private syncColorScheme(): void {
    // OHOS ConfigurationConstant.ColorMode: COLOR_MODE_DARK = 0, COLOR_MODE_LIGHT = 1
    const isDark = this.currentColorMode === 0;
    if (ironsideNative.setSystemColorScheme(isDark) === 1) {
      this.syncAndRenderWithBridges();
    }
  }

  private syncAndRenderWithBridges(): void {
    // Sync ArkUI overlay geometry before GPU present, then reconcile again in case
    // `syncAndRender()` mounted/unmounted controls (e.g. tab switch) within the same VSync.
    this.syncNativeControlsFromEngine();
    ironsideNative.syncAndRender();
    this.syncNativeControlsFromEngine();
    this.syncSoftKeyboardBridge();
    this.syncImeCursorInfo();
    this.syncAccessibilitySnapshot();
  }

  private syncNativeControlsFromEngine(): void {
    const raw = ironsideNative.exportNativeControlsJson();
    if (raw !== null && raw !== undefined) {
      this.nativeControls = this.nativeIslandHost.syncFromEngineJson(raw);
    }
  }

  private dispatchNativeControlEvent(eventJson: string): void {
    this.previewControlEventHandler?.(eventJson);
    ironsideNative.dispatchNativeControlEventJson(eventJson);
    this.syncAndRenderWithBridges();
  }

  private handleXComponentSurfaceLoaded(): void {
    if (!this.alive) {
      return;
    }
    ironsideNative.setDisplayScale(vp2px(1));
    // Re-attach / resume the GPU surface when ArkUI recreates the XComponent (e.g. fold/unfold
    // or window migration) and force-sync the latest Agent Kernel Revision.
    ironsideNative.resumeSurface();
    this.lastCursorKey = '';
    this.syncColorScheme();
    this.syncAndRenderWithBridges();
    this.ensureAnimationTickLoop();
  }

  private handleXComponentSurfaceDestroyed(): void {
    this.stopAnimationTickLoop();
    this.lastCursorKey = '';
    this.detachIme();
    this.nativeIslandHost.suspendBackground();
    this.nativeControls = this.nativeIslandHost.controlModels();
    ironsideNative.onBackground();
  }

  // MARK: - @kit.IMEKit & ArkUI TextInput Bridge Hooks

  private registerImeListeners(): void {
    try {
      this.imeController.on('insertText', (text: string) => {
        if (!this.alive || text.length === 0) {
          return;
        }
        this.updateImePreedit('', -1, -1);
        this.commitImeText(text);
      });
      this.imeController.on('deleteLeft', (length: number) => {
        if (!this.alive) {
          return;
        }
        const steps = Math.max(1, length);
        for (let i = 0; i < steps; i++) {
          this.dispatchBackspace();
        }
      });
      this.imeController.on('sendFunctionKey', (functionKey: inputMethod.FunctionKey) => {
        if (!this.alive) {
          return;
        }
        if (functionKey.enterKeyType !== inputMethod.EnterKeyType.UNSPECIFIED) {
          this.dispatchSubmit();
        }
      });
      this.imeController.on('setPreviewText', (text: string, range: inputMethod.Range) => {
        if (!this.alive) {
          return;
        }
        const cursorStart = this.utf16IndexToUtf8ByteOffset(text, range.start);
        const cursorEnd = range.end < 0
          ? cursorStart
          : Math.max(cursorStart, this.utf16IndexToUtf8ByteOffset(text, range.end));
        this.updateImePreedit(text, cursorStart, cursorEnd);
      });
      this.imeController.on('finishTextPreview', () => {
        if (!this.alive) {
          return;
        }
        this.updateImePreedit('', -1, -1);
      });
      this.imeController.on('getLeftTextOfCursor', (length: number): string => {
        const ctx = this.queryImeTextContext(Math.max(0, length), 0);
        return ctx ? ctx.text_before : '';
      });
      this.imeController.on('getRightTextOfCursor', (length: number): string => {
        const ctx = this.queryImeTextContext(0, Math.max(0, length));
        return ctx ? ctx.text_after : '';
      });
    } catch {
      // Fallback hidden TextInput hook below handles IME input when preview hooks are unavailable.
    }
  }

  private utf16IndexToUtf8ByteOffset(text: string, utf16Index: number): number {
    if (utf16Index < 0) {
      return -1;
    }
    const clamped = Math.min(Math.floor(utf16Index), text.length);
    let byteOffset = 0;
    let i = 0;
    while (i < clamped) {
      const code = text.charCodeAt(i);
      if (code <= 0x7f) {
        byteOffset += 1;
        i += 1;
      } else if (code <= 0x7ff) {
        byteOffset += 2;
        i += 1;
      } else if (code >= 0xd800 && code <= 0xdbff && i + 1 < text.length) {
        const low = text.charCodeAt(i + 1);
        if (low >= 0xdc00 && low <= 0xdfff) {
          if (i + 1 >= clamped) {
            break;
          }
          byteOffset += 4;
          i += 2;
        } else {
          byteOffset += 3;
          i += 1;
        }
      } else {
        byteOffset += 3;
        i += 1;
      }
    }
    return byteOffset;
  }

  private unregisterImeListeners(): void {
    try {
      this.imeController.off('insertText');
      this.imeController.off('deleteLeft');
      this.imeController.off('sendFunctionKey');
      this.imeController.off('setPreviewText');
      this.imeController.off('finishTextPreview');
      this.imeController.off('getLeftTextOfCursor');
      this.imeController.off('getRightTextOfCursor');
    } catch {
      // Ignore cleanup errors on partial SDK runtimes.
    }
  }

  queryImeCaretRect(): IronsideImeRect | null {
    return ironsideNative.imeCaretRect() as IronsideImeRect | null;
  }

  queryImeTextContext(maxBeforeChars: number = 256, maxAfterChars: number = 256): IronsideImeContext | null {
    const raw = ironsideNative.imeTextContextJson(
      Math.max(0, maxBeforeChars),
      Math.max(0, maxAfterChars)
    );
    if (!raw) {
      return null;
    }
    try {
      return JSON.parse(raw) as IronsideImeContext;
    } catch {
      return null;
    }
  }

  private syncImeCursorInfo(): void {
    if (!this.imeAttached) {
      return;
    }
    const rect = this.queryImeCaretRect();
    if (!rect) {
      return;
    }
    const left = Math.round(vp2px(rect.x));
    const top = Math.round(vp2px(rect.y));
    const width = Math.max(1, Math.round(vp2px(rect.width)));
    const height = Math.max(1, Math.round(vp2px(rect.height)));
    const key = `${left}:${top}:${width}:${height}`;
    if (key === this.lastCursorKey) {
      return;
    }
    this.lastCursorKey = key;
    const cursorInfo: inputMethod.CursorInfo = {
      left,
      top,
      width,
      height,
    };
    this.imeController.updateCursor(cursorInfo).catch(() => {});
  }

  private syncSoftKeyboardBridge(): void {
    const shouldShow = ironsideNative.softKeyboardVisible();
    if (shouldShow && !this.imeAttached) {
      this.attachIme();
    } else if (!shouldShow && this.imeAttached) {
      this.detachIme();
    }
  }

  private attachIme(): void {
    const textConfig: inputMethod.TextConfig = {
      inputAttribute: {
        textInputType: inputMethod.TextInputType.TEXT,
        enterKeyType: inputMethod.EnterKeyType.DONE,
      },
    };
    this.imeController.attach(true, textConfig)
      .then(() => {
        this.imeAttached = true;
        this.lastCursorKey = '';
        this.syncImeCursorInfo();
      })
      .catch(() => {
        this.imeAttached = false;
      });
  }

  private detachIme(): void {
    if (!this.imeAttached) {
      return;
    }
    this.imeAttached = false;
    this.lastCursorKey = '';
    this.imeController.detach().catch(() => {});
  }

  updateSafeAreaInsets(top: number, right: number, bottom: number, left: number): void {
    this.lastSafeAreaLogical = [top, right, bottom, left];
    ironsideNative.setSafeAreaInsets(top, right, bottom, left);
    ironsideNative.miseSetSafeArea(top, bottom);
    this.syncAndRenderWithBridges();
  }

  private updateViewportWidth(width: number): void {
    if (!Number.isFinite(width) || width <= 0) {
      return;
    }
    if (Math.abs(width - this.lastViewportWidthVp) < 0.5) {
      return;
    }
    this.lastViewportWidthVp = width;
    ironsideNative.miseSetViewportWidth(width);
    this.syncAndRenderWithBridges();
  }

  private lengthToVp(value: Length | undefined): number | null {
    if (typeof value === 'number') {
      return Number.isFinite(value) ? value : null;
    }
    if (typeof value === 'string') {
      const parsed = parseFloat(value);
      return Number.isFinite(parsed) ? parsed : null;
    }
    return null;
  }

  updateSoftKeyboardHeight(logicalHeight: number): void {
    ironsideNative.setSoftKeyboardHeight(logicalHeight);
    this.syncAndRenderWithBridges();
  }

  commitImeText(text: string): void {
    ironsideNative.textInput(text);
    this.syncAndRenderWithBridges();
  }

  updateImePreedit(text: string, cursorStart: number = -1, cursorEnd: number = -1): void {
    ironsideNative.onImePreedit(text, cursorStart, cursorEnd);
    this.syncAndRenderWithBridges();
  }

  dispatchBackspace(): void {
    ironsideNative.backspace();
    this.syncAndRenderWithBridges();
  }

  dispatchSubmit(): void {
    ironsideNative.submit();
    this.syncAndRenderWithBridges();
  }

  dispatchSpecialKey(keyCode: number): void {
    ironsideNative.onKeySpecial(keyCode);
    this.syncAndRenderWithBridges();
  }

  // MARK: - Accessibility Snapshot & Action Dispatch Bridge

  exportA11ySnapshotJson(): string | null {
    return ironsideNative.exportA11ySnapshotJson();
  }

  dispatchA11yActionJson(actionJson: string): number {
    const rc = ironsideNative.dispatchA11yActionJson(actionJson);
    if (rc === 0) {
      this.syncAndRenderWithBridges();
    }
    return rc;
  }

  dispatchA11yAction(request: IronsideA11yActionRequest): number {
    return this.dispatchA11yActionJson(JSON.stringify(request));
  }

  private syncAccessibilitySnapshot(): void {
    if (this.a11yBridge.isScreenReaderActive()) {
      const patchRaw = ironsideNative.exportA11yUpdateJson();
      if (patchRaw) {
        try {
          const patch = JSON.parse(patchRaw) as A11yTreeUpdatePayload;
          this.a11yBridge.applyUpdate(patch);
          this.a11ySummary = this.a11yBridge.summaryText();
          this.a11yFocusedLabel = this.a11yBridge.focusedDescription(patch.focus_id);
          return;
        } catch {
          // Fall through to full snapshot.
        }
      }
    }
    const rawJson = this.exportA11ySnapshotJson();
    if (!rawJson) {
      return;
    }
    try {
      const snapshot = JSON.parse(rawJson) as IronsideA11ySnapshot;
      if (snapshot.revision === this.lastA11yRevision) {
        return;
      }
      this.lastA11yRevision = snapshot.revision;
      const focused = snapshot.focus_id !== undefined
        ? snapshot.nodes.find((node: IronsideA11yNode) => node.id === snapshot.focus_id)
        : undefined;
      this.a11yFocusedLabel = focused?.label ?? focused?.description ?? '';
      const labels: string[] = [];
      for (const node of snapshot.nodes) {
        if (node.label && node.label.length > 0) {
          labels.push(node.label);
        }
      }
      this.a11ySummary = labels.length > 0 ? labels.join(', ') : 'Ironside Surface';
    } catch {
      // Ignore malformed snapshots.
    }
  }

  queryPendingApprovalsJson(): string {
    return ironsideNative.pendingApprovalsJson();
  }

  submitApprovalDecision(approvalId: number, approve: boolean, reason: string = ''): number {
    const rc = ironsideNative.decideApproval(approvalId, approve, reason);
    this.syncAndRenderWithBridges();
    return rc;
  }

  private currentTimestampMs(): number {
    return Math.max(0, Date.now() - this.clockStartMs);
  }

  private frameSync: displaySync.DisplaySync | null = null;
  private frameSyncActive: boolean = false;
  private pendingFrameRender: boolean = false;

  private ensureAnimationTickLoop(): void {
    if (!this.alive || this.frameSyncActive) {
      return;
    }
    if (!this.pendingFrameRender && ironsideNative.nextDeadlineMs() < 0) {
      return;
    }
    if (this.frameSync === null) {
      try {
        const ds = displaySync.create();
        ds.setExpectedFrameRateRange({ expected: 120, min: 60, max: 120 });
        ds.on('frame', () => {
          if (!this.alive) {
            this.stopAnimationTickLoop();
            return;
          }
          const hadPending = this.pendingFrameRender;
          this.pendingFrameRender = false;
          const advanced = ironsideNative.advanceTime(this.currentTimestampMs()) === 1;
          if (hadPending || advanced) {
            // Coalesce ArkUI overlay updates + GPU swap_buffers inside the same VSync window.
            this.syncAndRenderWithBridges();
          }
          if (!this.pendingFrameRender && ironsideNative.nextDeadlineMs() < 0) {
            this.stopAnimationTickLoop();
          }
        });
        this.frameSync = ds;
      } catch {
        // Fallback to timer if DisplaySync is unavailable on a preview host.
        this.tickTimerId = setInterval(() => {
          if (!this.alive) {
            this.stopAnimationTickLoop();
            return;
          }
          const hadPending = this.pendingFrameRender;
          this.pendingFrameRender = false;
          const advanced = ironsideNative.advanceTime(this.currentTimestampMs()) === 1;
          if (hadPending || advanced) {
            this.syncAndRenderWithBridges();
          }
          if (!this.pendingFrameRender && ironsideNative.nextDeadlineMs() < 0) {
            this.stopAnimationTickLoop();
          }
        }, 11);
        this.frameSyncActive = true;
        return;
      }
    }
    this.frameSyncActive = true;
    this.frameSync.start();
  }

  private stopAnimationTickLoop(): void {
    this.frameSyncActive = false;
    this.pendingFrameRender = false;
    if (this.frameSync !== null) {
      try {
        this.frameSync.stop();
      } catch {
        // Ignore stop errors during teardown.
      }
    }
    if (this.tickTimerId !== -1) {
      clearInterval(this.tickTimerId);
      this.tickTimerId = -1;
    }
  }

  private startMiseTickLoop(): void {
    if (this.miseTickTimerId !== -1) {
      return;
    }
    this.lastMiseTickMs = Date.now();
    this.miseTickTimerId = setInterval(() => {
      if (!this.alive) {
        this.stopMiseTickLoop();
        return;
      }
      const now = Date.now();
      const dtMs = Math.max(0, now - this.lastMiseTickMs);
      this.lastMiseTickMs = now;
      this.syncNativeControlsFromEngine();
      for (let i = 0; i < 16; i++) {
        const action = ironsideNative.misePoll();
        if (!action) break;
        dispatchMiseAction(getContext(this) as common.UIAbilityContext, action, (result: string) => {
          if (!this.alive) return;
          ironsideNative.miseEvent(result);
          this.syncAndRenderWithBridges();
        });
      }
      if (ironsideNative.miseTick(dtMs) === 1) {
        this.syncAndRenderWithBridges();
      }
    }, 250);
  }

  private stopMiseTickLoop(): void {
    if (this.miseTickTimerId !== -1) {
      clearInterval(this.miseTickTimerId);
      this.miseTickTimerId = -1;
    }
  }

  build() {
    Stack({ alignContent: Alignment.TopStart }) {
      // Zero-size ArkUI TextInput fallback hook for system IME & screen-reader focus interop.
      TextInput({ text: this.imeProxyText })
        .width(0)
        .height(0)
        .opacity(0)
        .onChange((value: string) => {
          if (value.length > 0) {
            this.commitImeText(value);
            this.imeProxyText = '';
          }
        })
        .onSubmit(() => {
          this.dispatchSubmit();
        })

      XComponent({
        id: 'ironside_xcomponent',
        type: XComponentType.SURFACE,
        libraryname: 'ironside_napi',
        controller: this.xComponentController,
      })
        .width('100%')
        .height('100%')
        .onLoad(() => {
          this.handleXComponentSurfaceLoaded();
        })
        .onDestroy(() => {
          this.handleXComponentSurfaceDestroyed();
        })
        .accessibilityText(this.a11ySummary)
        .accessibilityDescription(this.a11yFocusedLabel)

      // SURFACE dispatches to the native callback before ArkUI receives a touch.
      // Route page gestures through a single ArkUI target beneath the editing controls.
      Text('')
        .width('100%')
        .height('100%')
        .hitTestBehavior(HitTestMode.Block)
        .id('ironside_surface')
        .focusable(true)
        .focusOnTouch(true)
        .accessibilityLevel('no')
        .onTouch((event: TouchEvent) => {
          const nowMs = this.currentTimestampMs();
          let dirty = false;
          if (event.touches.length <= 1) {
            const touch = event.changedTouches[0] ?? event.touches[0];
            if (touch) {
              if (touch.type === TouchType.Down) {
                if (this.nativeIslandHost.onGpuSurfaceTouch() !== null) {
                  this.getUIContext().getFocusController().requestFocus('ironside_surface');
                }
              }
              dirty = ironsideNative.onTouchAt(
                touch.type,
                vp2px(touch.x),
                vp2px(touch.y),
                nowMs
              ) === 1;
            }
          } else {
            for (const touch of event.changedTouches) {
              if (
                ironsideNative.onMultiTouch(
                  touch.id,
                  touch.type,
                  vp2px(touch.x),
                  vp2px(touch.y),
                  nowMs
                ) === 1
              ) {
                dirty = true;
              }
            }
          }
          if (dirty) {
            if (this.nativeControls.length > 0) {
              // Coalesce pointer moves and publish the latest input bounds before the next frame.
              this.syncNativeControlsFromEngine();
              this.pendingFrameRender = true;
            } else {
              this.syncAndRenderWithBridges();
            }
          }
          this.ensureAnimationTickLoop();
        })

      // Real ArkUI overlay controls bound 1:1 to Rust `.native()` descriptors (6 control kinds).
      // Each item uses @ObjectLink so scroll/clip geometry updates every frame without losing IME focus.
      ForEach(
        this.nativeControls,
        (ctrl: NativeControlModel) => {
          NativeControlOverlayItem({
            ctrl: ctrl,
            nativeIslandHost: this.nativeIslandHost,
            onDispatchEvent: (eventJson: string): void => {
              this.dispatchNativeControlEvent(eventJson);
            },
          })
        },
        (ctrl: NativeControlModel) => `${ctrl.id}_${ctrl.kind}_${ctrl.returnKey}`
      )

      if (this.previewBannerText.length > 0) {
        Text(this.previewBannerText)
          .fontSize(12)
          .fontColor('#FFFFFF')
          .backgroundColor('#CC000000')
          .borderRadius(14)
          .padding({ left: 12, right: 12, top: 6, bottom: 6 })
          .margin({ top: 8, left: 12 })
      }
    }
    .width('100%')
    .height('100%')
    .onAreaChange((_oldValue: Area, newValue: Area) => {
      const width = this.lengthToVp(newValue.width);
      if (width !== null) {
        this.updateViewportWidth(width);
      }
      const rootTop = this.lengthToVp(newValue.globalPosition.y);
      if (rootTop !== null) {
        this.rootGlobalTopVp = rootTop;
        if (this.alive) {
          this.applySafeAreaFromStorage();
        }
      }
    })
  }
}

@Component
struct NativeControlOverlayItem {
  @ObjectLink ctrl: NativeControlModel;
  private lineController: TextInputController = new TextInputController();
  private areaController: TextAreaController = new TextAreaController();
  nativeIslandHost: IronsideNativeIslandHost = new IronsideNativeIslandHost();
  onDispatchEvent: (eventJson: string) => void = (_eventJson: string): void => {};

  private mapArkInputType(keyboard: string): InputType {
    switch (keyboard) {
      case 'email':
        return InputType.Email;
      case 'number':
        return InputType.Number;
      case 'decimal':
        return InputType.NUMBER_DECIMAL;
      case 'phone':
        return InputType.PhoneNumber;
      case 'password':
        return InputType.Password;
      default:
        return InputType.Normal;
    }
  }

  private mapArkEnterKey(returnKey: string): EnterKeyType {
    switch (returnKey) {
      case 'go':
        return EnterKeyType.Go;
      case 'next':
        return EnterKeyType.Next;
      case 'search':
        return EnterKeyType.Search;
      case 'send':
        return EnterKeyType.Send;
      default:
        return EnterKeyType.Done;
    }
  }

  private inputBgColor(isSearch: boolean): string {
    if (this.ctrl.isDark) {
      return isSearch ? '#242220' : '#262422';
    }
    return isSearch ? '#FFFFFF' : '#F5F1EB';
  }

  private inputBorderColor(): string {
    return this.ctrl.isDark ? '#3A3632' : '#E5DFD6';
  }

  private inputTextColor(): string {
    return this.ctrl.isDark ? '#F5F2ED' : '#1C1917';
  }

  private inputPlaceholderColor(): string {
    return this.ctrl.isDark ? '#9E968C' : '#8C857B';
  }

  build() {
    Stack({ alignContent: Alignment.TopStart }) {
      if (this.ctrl.kind === 'text_input') {
        TextInput({ text: this.ctrl.textValue, placeholder: this.ctrl.placeholder, controller: this.lineController })
          .type(this.mapArkInputType(this.ctrl.keyboard))
          .enterKeyType(this.mapArkEnterKey(this.ctrl.returnKey))
          .enabled(!this.ctrl.disabled)
          .fontSize(15)
          .fontColor(this.inputTextColor())
          .placeholderColor(this.inputPlaceholderColor())
          .caretColor('#C85A32')
          .backgroundColor(this.inputBgColor(this.ctrl.returnKey === 'search'))
          .border({ width: 1, color: this.inputBorderColor() })
          .borderRadius(
            this.ctrl.returnKey === 'search'
              ? Math.round(this.ctrl.height / 2)
              : this.ctrl.cornerRadius
          )
          .padding({ left: 16, right: 16, top: 0, bottom: 0 })
          .translate({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onFocus(() => {
            this.nativeIslandHost.endInput = () => this.lineController.stopEditing();
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, true));
          })
          .onBlur(() => {
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, false));
          })
          .onChange((val: string) => {
            this.onDispatchEvent(this.nativeIslandHost.buildTextChangedEvent(this.ctrl.id, val));
          })
          .onSubmit(() => {
            if (this.ctrl.returnKey === 'search') {
              this.lineController.stopEditing();
            }
            this.onDispatchEvent(
              this.nativeIslandHost.buildSubmitEvent(this.ctrl.id, this.ctrl.textValue)
            );
          })
      } else if (this.ctrl.kind === 'number_input') {
        TextInput({ text: this.ctrl.textValue, placeholder: this.ctrl.placeholder })
          .type(this.ctrl.precision > 0 ? InputType.NUMBER_DECIMAL : InputType.Number)
          .enabled(!this.ctrl.disabled)
          .fontSize(15)
          .fontColor(this.inputTextColor())
          .placeholderColor(this.inputPlaceholderColor())
          .caretColor('#C85A32')
          .backgroundColor(this.inputBgColor(false))
          .border({ width: 1, color: this.inputBorderColor() })
          .borderRadius(this.ctrl.cornerRadius)
          .position({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onFocus(() => {
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, true));
          })
          .onBlur(() => {
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, false));
          })
          .onChange((val: string) => {
            const ev = this.nativeIslandHost.buildNumberChangedEvent(this.ctrl.id, val);
            if (ev) {
              this.onDispatchEvent(ev);
            }
          })
      } else if (this.ctrl.kind === 'text_area') {
        TextArea({ text: this.ctrl.textValue, placeholder: this.ctrl.placeholder, controller: this.areaController })
          .enabled(!this.ctrl.disabled)
          // Match Mise Typography::BODY for both explicit and wrapped lines.
          .fontSize(15)
          .lineHeight(24)
          .fontColor(this.inputTextColor())
          .placeholderColor(this.inputPlaceholderColor())
          .caretColor('#C85A32')
          .backgroundColor(this.inputBgColor(true))
          .border({ width: 1, color: this.inputBorderColor() })
          .borderRadius(Math.max(12, this.ctrl.cornerRadius))
          .padding({ left: 16, right: 16, top: 12, bottom: 12 })
          .translate({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onFocus(() => {
            this.nativeIslandHost.endInput = () => this.areaController.stopEditing();
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, true));
          })
          .onBlur(() => {
            this.onDispatchEvent(this.nativeIslandHost.buildFocusEvent(this.ctrl.id, false));
          })
          .onChange((val: string) => {
            this.onDispatchEvent(this.nativeIslandHost.buildTextChangedEvent(this.ctrl.id, val));
          })
      } else if (this.ctrl.kind === 'date_picker') {
        DatePicker({
          selected: new Date(this.ctrl.year, Math.max(0, this.ctrl.month - 1), this.ctrl.day),
        })
          .enabled(!this.ctrl.disabled)
          .position({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onDateChange((date: Date) => {
            this.onDispatchEvent(
              this.nativeIslandHost.buildDateChangedEvent(
                this.ctrl.id,
                date.getFullYear(),
                date.getMonth() + 1,
                date.getDate()
              )
            );
          })
      } else if (this.ctrl.kind === 'select') {
        Select(this.ctrl.options.map((opt): SelectOption => ({ value: opt.label })))
          .selected(
            Math.max(0, this.ctrl.options.findIndex((opt) => opt.value === this.ctrl.selectedValue))
          )
          .value(
            this.ctrl.options.find((opt) => opt.value === this.ctrl.selectedValue)?.label ??
            (this.ctrl.placeholder || 'Select')
          )
          .enabled(!this.ctrl.disabled)
          .position({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onSelect((index: number) => {
            const opt = this.ctrl.options[index];
            if (opt) {
              this.onDispatchEvent(
                this.nativeIslandHost.buildSelectionChangedEvent(this.ctrl.id, opt.value)
              );
            }
          })
      } else if (this.ctrl.kind === 'switch') {
        Toggle({ type: ToggleType.Switch, isOn: this.ctrl.checked })
          .enabled(!this.ctrl.disabled)
          .position({
            x: this.ctrl.x - this.ctrl.clipX,
            y: this.ctrl.y - this.ctrl.clipY,
          })
          .width(this.ctrl.width)
          .height(this.ctrl.height)
          .onChange((isOn: boolean) => {
            this.onDispatchEvent(
              this.nativeIslandHost.buildSwitchToggledEvent(this.ctrl.id, isOn)
            );
          })
      }
    }
    .position({ x: this.ctrl.clipX, y: this.ctrl.clipY })
    .width(Math.max(0, this.ctrl.clipWidth))
    .height(Math.max(0, this.ctrl.clipHeight))
    .clip(true)
    // A drag inside a multi-line field belongs to its own scroller.
    .hitTestBehavior(HitTestMode.Default)
    .visibility(this.ctrl.visible ? Visibility.Visible : Visibility.None)
  }
}
