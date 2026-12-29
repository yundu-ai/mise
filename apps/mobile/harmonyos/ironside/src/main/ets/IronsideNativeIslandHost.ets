// IronsideNativeIslandHost.ets
// Dual-mode HarmonyOS Native View Island coordinator & 6-control ArkUI `.native()` state model
// for Stack overlay views (`TextInput`, `TextArea`, `DatePicker`, `Select`, `Toggle`) alongside
// XComponent / OH_NativeBuffer external texture hooks (ADR-0011 / ADR-0035 §3 / ADR-0041).

export type IslandCompositionMode = 'overlay_host' | 'texture_backed';

export type NativeControlKindTag =
  | 'text_input'
  | 'number_input'
  | 'text_area'
  | 'date_picker'
  | 'select'
  | 'switch';

export interface NativeSelectOption {
  value: string;
  label: string;
}

@Observed
export class NativeControlModel {
  id: number = 0;
  kind: NativeControlKindTag = 'text_input';
  x: number = 0;
  y: number = 0;
  width: number = 1;
  height: number = 1;
  clipX: number = 0;
  clipY: number = 0;
  clipWidth: number = 0;
  clipHeight: number = 0;
  cornerRadius: number = 8;
  visible: boolean = true;
  disabled: boolean = false;
  isDark: boolean = false;
  syncRevision: number = 0;
  textValue: string = '';
  placeholder: string = '';
  keyboard: string = 'default';
  returnKey: string = 'default';
  numValue: number = 0;
  minVal: number = 0;
  maxVal: number = 100;
  stepVal: number = 1;
  precision: number = 0;
  year: number = 2026;
  month: number = 1;
  day: number = 1;
  mode: string = 'date';
  options: NativeSelectOption[] = [];
  selectedValue: string = '';
  checked: boolean = false;
  label: string = '';
}

interface RawColorDto {
  r: number;
  g: number;
  b: number;
  a: number;
}

interface RawControlKindDto {
  kind: string;
  value?: string | number;
  placeholder?: string;
  keyboard?: string;
  return_key?: string;
  disabled?: boolean;
  min?: number;
  max?: number;
  step?: number;
  precision?: number;
  year?: number;
  month?: number;
  day?: number;
  mode?: string;
  options?: NativeSelectOption[];
  selected_value?: string;
  checked?: boolean;
  label?: string;
}

interface RawControlDescriptorDto {
  kind: RawControlKindDto;
  corner_radius?: number;
  accent_color?: RawColorDto;
  is_dark?: boolean;
  sync_revision?: number;
}

interface RawControlSnapshotDto {
  id: number;
  x: number;
  y: number;
  width: number;
  height: number;
  clip_x?: number | null;
  clip_y?: number | null;
  clip_width?: number | null;
  clip_height?: number | null;
  visible: boolean;
  descriptor: RawControlDescriptorDto;
}

export interface HarmonyIslandEntry {
  id: number;
  factoryKind: string;
  mode: IslandCompositionMode;
  x: number;
  y: number;
  width: number;
  height: number;
  cornerRadius: number;
  visible: boolean;
  occluded: boolean;
  externalTextureId?: number;
}

export class IronsideNativeIslandHost {
  private entries: Map<number, HarmonyIslandEntry> = new Map();
  private controls: Map<number, NativeControlModel> = new Map();
  private lastEmittedRevisions: Map<number, number> = new Map();
  private registeredFactories: Set<string> = new Set();
  private focusedId: number | null = null;
  endInput: (() => void) | null = null;

  registerFactory(kind: string): boolean {
    const normalized = kind.trim().toLowerCase();
    if (
      normalized.length === 0 ||
      normalized.includes('webview') ||
      normalized.includes('web_view')
    ) {
      return false;
    }
    this.registeredFactories.add(kind);
    return true;
  }

  mount(entry: HarmonyIslandEntry): boolean {
    if (!this.registeredFactories.has(entry.factoryKind)) {
      return false;
    }
    const visible = entry.mode === 'overlay_host' && entry.visible && !entry.occluded;
    const mounted = this.cloneEntry(entry);
    mounted.visible = visible;
    this.entries.set(entry.id, mounted);
    return true;
  }

  private cloneEntry(entry: HarmonyIslandEntry): HarmonyIslandEntry {
    return {
      id: entry.id,
      factoryKind: entry.factoryKind,
      mode: entry.mode,
      x: entry.x,
      y: entry.y,
      width: entry.width,
      height: entry.height,
      cornerRadius: entry.cornerRadius,
      visible: entry.visible,
      occluded: entry.occluded,
      externalTextureId: entry.externalTextureId,
    };
  }

  /**
   * Reconciles all 6 `.native()` ArkUI control models from `exportNativeControlsJson()`.
   * Suppresses RTT / stale `sync_revision` echo on the focused control and clips occluded views.
   */
  syncFromEngineJson(rawJson: string | null): NativeControlModel[] {
    if (!rawJson) {
      return this.controlModels();
    }
    let parsed: RawControlSnapshotDto[];
    try {
      parsed = JSON.parse(rawJson) as RawControlSnapshotDto[];
    } catch {
      return this.controlModels();
    }
    if (!Array.isArray(parsed)) {
      return this.controlModels();
    }
    const liveIds: Set<number> = new Set();
    for (const snap of parsed) {
      const rawKind = snap.descriptor?.kind?.kind;
      if (!this.isSupportedControlKind(rawKind)) {
        continue;
      }
      const kindTag = rawKind as NativeControlKindTag;
      liveIds.add(snap.id);
      const prev = this.controls.get(snap.id);
      const syncRev = snap.descriptor.sync_revision ?? 0;
      const emitted = this.lastEmittedRevisions.get(snap.id) ?? 0;
      const skipEcho = this.focusedId === snap.id && syncRev <= emitted;

      let visible = snap.visible;
      let clipX = snap.x;
      let clipY = snap.y;
      let clipW = Math.max(1, snap.width);
      let clipH = Math.max(1, snap.height);
      if (
        snap.clip_x !== undefined &&
        snap.clip_x !== null &&
        snap.clip_y !== undefined &&
        snap.clip_y !== null &&
        snap.clip_width !== undefined &&
        snap.clip_width !== null &&
        snap.clip_height !== undefined &&
        snap.clip_height !== null
      ) {
        // ArkUI hit-tests the wrapper too. Its bounds must be the intersection,
        // not the entire scroll viewport surrounding the native editor.
        clipX = Math.max(snap.x, snap.clip_x);
        clipY = Math.max(snap.y, snap.clip_y);
        const right = Math.min(snap.x + snap.width, snap.clip_x + snap.clip_width);
        const bottom = Math.min(snap.y + snap.height, snap.clip_y + snap.clip_height);
        clipW = Math.max(0, right - clipX);
        clipH = Math.max(0, bottom - clipY);
        visible = visible && clipW >= 1 && clipH >= 1;
      }
      if (!visible && this.focusedId === snap.id) {
        this.releaseFocus();
      }

      const k = snap.descriptor.kind;
      const rawTextVal = typeof k.value === 'string' ? k.value : '';
      const rawNumVal = typeof k.value === 'number' ? k.value : (prev?.numValue ?? 0);
      const precision = k.precision ?? 0;
      const nextReturnKey = k.return_key ?? 'default';

      // Guard against WidgetId reuse across tab/screen transitions (e.g. SearchBar -> TextArea):
      // never carry stale text, focus, or revision state into a different control kind.
      const sameIdentity = prev !== undefined && prev.kind === kindTag && prev.returnKey === nextReturnKey;
      if (!sameIdentity) {
        if (this.focusedId === snap.id) {
          this.releaseFocus();
        }
        this.lastEmittedRevisions.delete(snap.id);
      }

      // Mutate existing @Observed instance in-place so ArkUI @ObjectLink children update
      // geometry/clip/visibility every scroll frame without destroying IME focus.
      const model: NativeControlModel = sameIdentity ? prev! : new NativeControlModel();
      model.id = snap.id;
      model.kind = kindTag;
      model.x = snap.x;
      model.y = snap.y;
      model.width = Math.max(1, snap.width);
      model.height = Math.max(1, snap.height);
      model.clipX = clipX;
      model.clipY = clipY;
      model.clipWidth = clipW;
      model.clipHeight = clipH;
      model.cornerRadius = snap.descriptor.corner_radius ?? 8;
      model.visible = visible;
      model.disabled = k.disabled ?? false;
      model.isDark = snap.descriptor.is_dark ?? false;
      model.syncRevision = syncRev;
      if (!(skipEcho && sameIdentity)) {
        model.textValue = kindTag === 'number_input' ? rawNumVal.toFixed(precision) : rawTextVal;
        model.numValue = rawNumVal;
      }
      model.placeholder = k.placeholder ?? '';
      model.keyboard = k.keyboard ?? 'default';
      model.returnKey = nextReturnKey;
      model.minVal = k.min ?? 0;
      model.maxVal = k.max ?? 100;
      model.stepVal = k.step ?? 1;
      model.precision = precision;
      model.year = k.year ?? prev?.year ?? 2026;
      model.month = k.month ?? prev?.month ?? 1;
      model.day = k.day ?? prev?.day ?? 1;
      model.mode = k.mode ?? 'date';
      model.options = Array.isArray(k.options) ? k.options : [];
      model.selectedValue = k.selected_value ?? '';
      model.checked = k.checked ?? false;
      model.label = k.label ?? '';
      this.controls.set(snap.id, model);
    }

    for (const existingId of Array.from(this.controls.keys())) {
      if (!liveIds.has(existingId)) {
        if (this.focusedId === existingId) {
          this.releaseFocus();
        }
        this.controls.delete(existingId);
        this.lastEmittedRevisions.delete(existingId);
      }
    }
    return this.controlModels();
  }

  controlModels(): NativeControlModel[] {
    return Array.from(this.controls.values());
  }

  nextControlRevision(id: number): number {
    const next = (this.lastEmittedRevisions.get(id) ?? 0) + 1;
    this.lastEmittedRevisions.set(id, next);
    return next;
  }

  buildTextChangedEvent(id: number, value: string): string {
    const existing = this.controls.get(id);
    if (existing) {
      existing.textValue = value;
    }
    return JSON.stringify({
      event: 'text_changed',
      widget_id: id,
      value,
      revision: this.nextControlRevision(id),
    });
  }

  buildNumberChangedEvent(id: number, rawText: string): string | null {
    const parsed = Number(rawText);
    if (!Number.isFinite(parsed)) {
      return null;
    }
    const existing = this.controls.get(id);
    const minVal = existing?.minVal ?? 0;
    const maxVal = existing?.maxVal ?? 100;
    const clamped = Math.max(minVal, Math.min(maxVal, parsed));
    if (existing) {
      existing.numValue = clamped;
      existing.textValue = rawText;
    }
    return JSON.stringify({
      event: 'number_changed',
      widget_id: id,
      value: clamped,
      revision: this.nextControlRevision(id),
    });
  }

  buildDateChangedEvent(id: number, year: number, month: number, day: number): string {
    const existing = this.controls.get(id);
    if (existing) {
      existing.year = year;
      existing.month = month;
      existing.day = day;
    }
    return JSON.stringify({
      event: 'date_changed',
      widget_id: id,
      year,
      month,
      day,
      revision: this.nextControlRevision(id),
    });
  }

  buildSelectionChangedEvent(id: number, value: string): string {
    const existing = this.controls.get(id);
    if (existing) {
      existing.selectedValue = value;
    }
    return JSON.stringify({
      event: 'selection_changed',
      widget_id: id,
      value,
      revision: this.nextControlRevision(id),
    });
  }

  buildSwitchToggledEvent(id: number, checked: boolean): string {
    const existing = this.controls.get(id);
    if (existing) {
      existing.checked = checked;
    }
    return JSON.stringify({
      event: 'switch_toggled',
      widget_id: id,
      checked,
      revision: this.nextControlRevision(id),
    });
  }

  buildFocusEvent(id: number, focused: boolean): string {
    if (focused) {
      this.focusedId = id;
    } else if (this.focusedId === id) {
      this.releaseFocus();
    }
    return JSON.stringify({
      event: focused ? 'focused' : 'blurred',
      widget_id: id,
    });
  }

  buildSubmitEvent(id: number, value: string): string {
    return JSON.stringify({
      event: 'submitted',
      widget_id: id,
      value,
    });
  }

  private isSupportedControlKind(kind: string | undefined): boolean {
    return kind === 'text_input' ||
      kind === 'number_input' ||
      kind === 'text_area' ||
      kind === 'date_picker' ||
      kind === 'select' ||
      kind === 'switch';
  }

  updateGeometry(
    id: number,
    x: number,
    y: number,
    width: number,
    height: number,
    cornerRadius: number
  ): void {
    const existing = this.entries.get(id);
    if (!existing) {
      return;
    }
    existing.x = x;
    existing.y = y;
    existing.width = width;
    existing.height = height;
    existing.cornerRadius = cornerRadius;
  }

  attachExternalTexture(id: number, textureHandleId: number): void {
    const existing = this.entries.get(id);
    if (!existing) {
      return;
    }
    existing.externalTextureId = textureHandleId;
  }

  setOccluded(id: number, occluded: boolean): void {
    const existing = this.entries.get(id);
    if (existing) {
      if (occluded && this.focusedId === id) {
        this.releaseFocus();
      }
      const visible = existing.mode === 'overlay_host' && !occluded;
      existing.occluded = occluded;
      existing.visible = visible;
    }
    const ctrl = this.controls.get(id);
    if (ctrl) {
      if (occluded && this.focusedId === id) {
        this.releaseFocus();
      }
      ctrl.visible = !occluded;
    }
  }

  focus(id: number): boolean {
    const existing = this.entries.get(id);
    if (existing && existing.visible) {
      this.focusedId = id;
      return true;
    }
    const ctrl = this.controls.get(id);
    if (ctrl && ctrl.visible) {
      this.focusedId = id;
      return true;
    }
    return false;
  }

  private releaseFocus(): void {
    this.focusedId = null;
    this.endInput = null;
  }

  onGpuSurfaceTouch(): number | null {
    const prev = this.focusedId;
    const end = this.endInput;
    this.releaseFocus();
    end?.();
    return prev;
  }

  suspendBackground(): void {
    this.onGpuSurfaceTouch();
    this.entries.forEach((entry, id) => {
      entry.visible = false;
    });
    this.controls.forEach((ctrl) => {
      ctrl.visible = false;
    });
  }

  unmount(id: number): void {
    if (this.focusedId === id) {
      this.releaseFocus();
    }
    this.entries.delete(id);
    this.controls.delete(id);
    this.lastEmittedRevisions.delete(id);
  }

  unmountAll(): void {
    this.releaseFocus();
    this.entries.clear();
    this.controls.clear();
    this.lastEmittedRevisions.clear();
  }

  snapshot(): HarmonyIslandEntry[] {
    return Array.from(this.entries.values());
  }
}
