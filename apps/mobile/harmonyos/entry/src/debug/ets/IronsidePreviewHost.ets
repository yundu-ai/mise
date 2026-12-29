// Debug-only HarmonyOS Live Preview Host (ADR-0041 / ADR-0042).
// Strictly excluded from release HAP/HAR builds (resides exclusively in `entry/src/debug/ets/`).
// Uses `@kit.NetworkKit` (`socket.constructTCPSocketInstance()`) to speak the exact same `"IP"` v1
// length-prefixed JSON TCP protocol as iOS (`IronsidePreviewHost.swift`) and Android
// (`IronsidePreviewHost.kt`):
// - 128-bit Token handshake (`hello` / `hello_ack`)
// - Bidirectional heartbeat (`ping` / `pong`) with RTT measurement
// - Streaming TCP frame reassembly (handles partial reads & coalesced packets)
// - 1-slot frame coalescing & out-of-order frame dropping
// - `.native()` `sync_revision` echo suppression
// - On-demand LRU asset caching (`request_asset` / `asset_data`) and cold state reset

import { socket } from '@kit.NetworkKit';

export interface PreviewUriParts {
  host: string;
  port: number;
  token: string;
  version: number;
}

export interface PreviewViewportMetrics {
  logical_width: number;
  logical_height: number;
  scale_factor: number;
  safe_area: [number, number, number, number];
  platform: string;
  dark_mode: boolean;
  font_scale: number;
  reduce_motion: boolean;
}

export interface PreviewCoalescedFrame {
  frameSeq: number;
  kernelRevision: number;
  wrappedSceneJson: string;
  nativeControls: Array<Record<string, Object>>;
}

export interface PreviewHostCallbacks {
  onFrameReady: (frame: PreviewCoalescedFrame) => void;
  onUploadImageRgba?: (imageId: number, width: number, height: number, rgbaBase64: string) => void;
  onRegisterVectorJson?: (contentHash: number, vectorJson: string) => void;
  onRebuildingStatus?: (reason: string | null) => void;
  onConnectionStateChanged?: (connected: boolean, reason: string | null) => void;
}

export interface IronsidePreviewPageBridge {
  registerPreviewHooks: (
    onPreviewUri: (uri: string) => void,
    onDisconnect: () => void,
    onControlEvent: (eventJson: string) => void,
  ) => void;
  capturePreviewViewport: () => PreviewViewportMetrics;
  applyPreviewSceneJson: (wrappedSceneJson: string) => void;
  applyPreviewNativeControls: (controlsJson: string) => void;
  setPreviewRebuildingBanner: (reason: string | null) => void;
}

const MAGIC_0 = 0x49; // 'I'
const MAGIC_1 = 0x50; // 'P'
const PROTOCOL_VERSION = 1;
const ENCODING_JSON = 1;
const MAX_PAYLOAD_BYTES = 16 * 1024 * 1024;
const MAX_CACHED_ASSETS = 128;
const HEARTBEAT_INTERVAL_MS = 5000;

export function parsePreviewUri(raw: string): PreviewUriParts | null {
  const trimmed = raw.trim();
  if (!trimmed.startsWith('ironside-dev://')) {
    return null;
  }
  const rest = trimmed.slice('ironside-dev://'.length);
  const qIdx = rest.indexOf('?');
  if (qIdx <= 0) {
    return null;
  }
  const auth = rest.slice(0, qIdx);
  const query = rest.slice(qIdx + 1);
  const colon = auth.lastIndexOf(':');
  if (colon <= 0) {
    return null;
  }
  const host = auth.slice(0, colon);
  const port = Number(auth.slice(colon + 1));
  if (!host || !Number.isInteger(port) || port < 1 || port > 65535) {
    return null;
  }

  let token = '';
  let version = 1;
  for (const pair of query.split('&')) {
    const eq = pair.indexOf('=');
    if (eq <= 0) {
      continue;
    }
    const key = pair.slice(0, eq);
    const value = pair.slice(eq + 1);
    if (key === 'token' && value.length > 0) {
      token = value;
    } else if (key === 'v') {
      const parsedVer = Number(value);
      if (!Number.isInteger(parsedVer) || parsedVer <= 0) {
        return null;
      }
      version = parsedVer;
    }
  }
  if (!token) {
    return null;
  }
  return { host, port, token, version };
}

export class IronsidePreviewHost {
  private readonly debugEnabled: boolean;
  private readonly callbacks: PreviewHostCallbacks;
  private tcp: socket.TCPSocket | null = null;
  private connected: boolean = false;
  private sessionId: number | null = null;
  private lastAppliedFrameSeq: number = 0;
  private droppedFrames: number = 0;
  private pingNonce: number = 0;
  private lastRttUs: number = 0;
  private heartbeatTimerId: number = -1;
  private pendingFrameSlot: PreviewCoalescedFrame | null = null;
  private rxBuffer: Uint8Array = new Uint8Array(0);
  private localEditRevisions: Map<number, number> = new Map();
  private appliedRevisions: Map<number, number> = new Map();
  private pendingPingSentAtUs: Map<number, number> = new Map();
  private cachedAssetOrder: string[] = [];
  private cachedAssetKeys: Set<string> = new Set();
  private inflightAssets: Set<string> = new Set();

  constructor(callbacks: PreviewHostCallbacks, debugEnabled: boolean = true) {
    this.callbacks = callbacks;
    this.debugEnabled = debugEnabled;
  }

  public static attachDebugToPage(
    page: IronsidePreviewPageBridge,
    debugEnabled: boolean = true,
  ): IronsidePreviewHost | null {
    if (!debugEnabled) {
      return null;
    }
    const host = new IronsidePreviewHost(
      {
        onFrameReady: (frame: PreviewCoalescedFrame) => {
          page.applyPreviewSceneJson(frame.wrappedSceneJson);
          if (frame.nativeControls.length > 0) {
            page.applyPreviewNativeControls(JSON.stringify(frame.nativeControls));
          }
        },
        onRebuildingStatus: (reason: string | null) => {
          page.setPreviewRebuildingBanner(reason);
        },
      },
      debugEnabled,
    );

    page.registerPreviewHooks(
      (uri: string) => {
        host.connect(uri, page.capturePreviewViewport()).catch(() => {});
      },
      () => {
        host.disconnect();
      },
      (eventJson: string) => {
        if (!host.isConnected()) {
          return;
        }
        try {
          const ev = JSON.parse(eventJson) as Record<string, Object>;
          const widgetId = Number(ev['widget_id'] ?? 0);
          const rev = Number(ev['revision'] ?? 0);
          if (widgetId !== 0 && rev > 0) {
            host.recordLocalNativeEdit(widgetId, rev);
          }
          host.sendInputBatch([{ type: 'native_control', event: ev }]);
        } catch {
          // Ignore malformed control event JSON.
        }
      },
    );
    return host;
  }

  public isConnected(): boolean {
    return this.debugEnabled && this.connected;
  }

  public currentSessionId(): number | null {
    return this.sessionId;
  }

  public lastRttMicros(): number {
    return this.lastRttUs;
  }

  public droppedFrameCount(): number {
    return this.droppedFrames;
  }

  public recordLocalNativeEdit(widgetId: number, baseRevision: number): void {
    if (!this.debugEnabled) {
      return;
    }
    const prev = this.localEditRevisions.get(widgetId) ?? 0;
    if (baseRevision >= prev) {
      this.localEditRevisions.set(widgetId, baseRevision);
    }
  }

  public clearLocalNativeEdit(widgetId: number): void {
    this.localEditRevisions.delete(widgetId);
  }

  public shouldApplyNativeControl(widgetId: number, syncRevision: number): boolean {
    const localRev = this.localEditRevisions.get(widgetId);
    if (localRev !== undefined && syncRevision <= localRev) {
      return false;
    }
    const applied = this.appliedRevisions.get(widgetId);
    if (applied !== undefined && syncRevision < applied) {
      return false;
    }
    this.appliedRevisions.set(widgetId, syncRevision);
    return true;
  }

  public async connect(uriString: string, viewport: PreviewViewportMetrics): Promise<void> {
    if (!this.debugEnabled) {
      return;
    }
    const parsed = parsePreviewUri(uriString);
    if (!parsed) {
      this.callbacks.onConnectionStateChanged?.(false, '无效的 ironside-dev:// URI');
      return;
    }
    this.disconnect();

    const tcp = socket.constructTCPSocketInstance();
    this.tcp = tcp;

    tcp.on('message', (info: socket.SocketMessageInfo) => {
      this.appendIncomingBytes(new Uint8Array(info.message));
    });
    tcp.on('close', () => {
      this.disconnect('连接已关闭');
    });
    tcp.on('error', () => {
      this.disconnect('TCP 连接错误');
    });

    await tcp.connect({
      address: { address: parsed.host, port: parsed.port, family: 1 },
      timeout: 5000,
    });
    this.connected = true;
    this.startHeartbeat();

    this.sendJson({
      kind: 'hello',
      protocol_version: PROTOCOL_VERSION,
      supported_encodings: ['json'],
      token: parsed.token,
      viewport,
    });
  }

  public sendViewportChanged(viewport: PreviewViewportMetrics): void {
    if (this.isConnected()) {
      this.sendJson({ kind: 'viewport_changed', viewport });
    }
  }

  public sendResetState(): void {
    if (this.isConnected()) {
      this.sendJson({ kind: 'reset_state' });
    }
  }

  public sendInputBatch(events: Array<Record<string, Object>>): void {
    if (this.isConnected() && events.length > 0) {
      this.sendJson({ kind: 'input_batch', events });
    }
  }

  public sendPing(): void {
    if (!this.isConnected()) {
      return;
    }
    this.pingNonce += 1;
    this.pendingPingSentAtUs.set(this.pingNonce, Date.now() * 1000);
    this.sendJson({ kind: 'ping', nonce: this.pingNonce });
  }

  public disconnect(reason: string | null = null): void {
    const wasConnected = this.connected;
    this.connected = false;
    this.sessionId = null;
    this.lastAppliedFrameSeq = 0;
    this.pendingFrameSlot = null;
    this.rxBuffer = new Uint8Array(0);
    this.inflightAssets.clear();
    this.pendingPingSentAtUs.clear();
    if (this.heartbeatTimerId !== -1) {
      clearInterval(this.heartbeatTimerId);
      this.heartbeatTimerId = -1;
    }
    if (this.tcp) {
      this.tcp.close().catch(() => {});
      this.tcp = null;
    }
    this.callbacks.onRebuildingStatus?.(null);
    if (wasConnected || reason !== null) {
      this.callbacks.onConnectionStateChanged?.(false, reason);
    }
  }

  private startHeartbeat(): void {
    if (this.heartbeatTimerId !== -1) {
      clearInterval(this.heartbeatTimerId);
    }
    this.heartbeatTimerId = setInterval(() => {
      if (this.isConnected()) {
        this.sendPing();
      }
    }, HEARTBEAT_INTERVAL_MS);
  }

  private appendIncomingBytes(chunk: Uint8Array): void {
    if (chunk.length === 0) {
      return;
    }
    const merged = new Uint8Array(this.rxBuffer.length + chunk.length);
    merged.set(this.rxBuffer, 0);
    merged.set(chunk, this.rxBuffer.length);
    this.rxBuffer = merged;

    while (this.rxBuffer.length >= 8) {
      if (
        this.rxBuffer[0] !== MAGIC_0 ||
        this.rxBuffer[1] !== MAGIC_1 ||
        this.rxBuffer[2] !== PROTOCOL_VERSION ||
        this.rxBuffer[3] !== ENCODING_JSON
      ) {
        this.disconnect('协议帧头不匹配');
        return;
      }
      const len = (
        (this.rxBuffer[4] << 24) |
        (this.rxBuffer[5] << 16) |
        (this.rxBuffer[6] << 8) |
        this.rxBuffer[7]
      ) >>> 0;
      if (len === 0 || len > MAX_PAYLOAD_BYTES) {
        this.disconnect('帧长度越界');
        return;
      }
      if (this.rxBuffer.length < 8 + len) {
        return;
      }
      const payload = this.rxBuffer.slice(8, 8 + len);
      this.rxBuffer = this.rxBuffer.slice(8 + len);
      try {
        const msg = JSON.parse(decodeUtf8(payload)) as Record<string, Object>;
        this.handleHostMessage(msg);
      } catch {
        // Ignore malformed JSON frame.
      }
    }
  }

  private handleHostMessage(msg: Record<string, Object>): void {
    const kind = msg['kind'] as string;
    if (kind === 'hello_ack') {
      this.sessionId = msg['session_id'] !== undefined ? Number(msg['session_id']) : null;
      this.callbacks.onRebuildingStatus?.(null);
      this.callbacks.onConnectionStateChanged?.(true, null);
    } else if (kind === 'ping') {
      this.sendJson({ kind: 'pong', nonce: msg['nonce'] ?? 0 });
    } else if (kind === 'pong') {
      const nonce = Number(msg['nonce'] ?? 0);
      const sent = this.pendingPingSentAtUs.get(nonce);
      if (sent !== undefined) {
        this.pendingPingSentAtUs.delete(nonce);
        this.lastRttUs = Math.max(0, Date.now() * 1000 - sent);
      }
    } else if (kind === 'rebuilding') {
      this.callbacks.onRebuildingStatus?.((msg['reason'] as string) ?? 'Rebuilding...');
    } else if (kind === 'error') {
      const code = String(msg['code'] ?? 'unknown');
      const detail = String(msg['message'] ?? '');
      this.disconnect(`Preview Error (${code}): ${detail}`);
    } else if (kind === 'asset_data') {
      this.handleAssetData(msg);
    } else if (kind === 'frame') {
      this.handleFrame(msg);
    }
  }

  private handleAssetData(msg: Record<string, Object>): void {
    const key = msg['key'] as Record<string, Object>;
    const payload = msg['payload'] as Record<string, Object>;
    if (!key || !payload) {
      return;
    }
    const serialized = JSON.stringify(key);
    this.inflightAssets.delete(serialized);
    if (!this.cachedAssetKeys.has(serialized)) {
      this.cachedAssetKeys.add(serialized);
      this.cachedAssetOrder.push(serialized);
      if (this.cachedAssetOrder.length > MAX_CACHED_ASSETS) {
        const oldest = this.cachedAssetOrder.shift();
        if (oldest) {
          this.cachedAssetKeys.delete(oldest);
        }
      }
    }
    if (payload['payload_kind'] === 'image_rgba') {
      this.callbacks.onUploadImageRgba?.(
        Number(key['id'] ?? 0),
        Number(payload['width'] ?? 0),
        Number(payload['height'] ?? 0),
        String(payload['rgba_base64'] ?? ''),
      );
    } else if (payload['payload_kind'] === 'vector_graphic') {
      this.callbacks.onRegisterVectorJson?.(
        Number(key['content_hash'] ?? 0),
        JSON.stringify(payload['data']),
      );
    }
  }

  private handleFrame(msg: Record<string, Object>): void {
    const seq = Number(msg['frame_seq'] ?? 0);
    if (seq <= this.lastAppliedFrameSeq) {
      this.droppedFrames += 1;
      return;
    }

    const reqAssets = (msg['required_assets'] as Array<Record<string, Object>>) ?? [];
    for (const key of reqAssets) {
      const serialized = JSON.stringify(key);
      if (!this.cachedAssetKeys.has(serialized) && !this.inflightAssets.has(serialized)) {
        this.inflightAssets.add(serialized);
        this.sendJson({ kind: 'request_asset', key });
      }
    }

    const controls = (msg['native_controls'] as Array<Record<string, Object>>) ?? [];
    const filtered: Array<Record<string, Object>> = [];
    for (const item of controls) {
      const id = Number(item['id'] ?? 0);
      const desc = item['descriptor'] as Record<string, Object>;
      const rev = Number(desc?.['sync_revision'] ?? 0);
      if (this.shouldApplyNativeControl(id, rev)) {
        filtered.push(item);
      }
    }

    this.pendingFrameSlot = {
      frameSeq: seq,
      kernelRevision: Number(msg['kernel_revision'] ?? 0),
      wrappedSceneJson: JSON.stringify({
        scene: msg['scene'],
        vector_refs: msg['vector_refs'] ?? [],
      }),
      nativeControls: filtered,
    };
    this.drainPendingFrame();
  }

  private drainPendingFrame(): void {
    const frame = this.pendingFrameSlot;
    this.pendingFrameSlot = null;
    if (!frame) {
      return;
    }
    if (frame.frameSeq <= this.lastAppliedFrameSeq) {
      this.droppedFrames += 1;
      return;
    }
    this.lastAppliedFrameSeq = frame.frameSeq;
    this.callbacks.onRebuildingStatus?.(null);
    this.callbacks.onFrameReady(frame);
  }

  private sendJson(obj: Record<string, Object>): void {
    if (!this.tcp) {
      return;
    }
    const payload = encodeUtf8(JSON.stringify(obj));
    if (payload.length > MAX_PAYLOAD_BYTES) {
      return;
    }
    const frame = new Uint8Array(8 + payload.length);
    frame[0] = MAGIC_0;
    frame[1] = MAGIC_1;
    frame[2] = PROTOCOL_VERSION;
    frame[3] = ENCODING_JSON;
    frame[4] = (payload.length >>> 24) & 0xff;
    frame[5] = (payload.length >>> 16) & 0xff;
    frame[6] = (payload.length >>> 8) & 0xff;
    frame[7] = payload.length & 0xff;
    frame.set(payload, 8);
    this.tcp.send({ data: frame.buffer }).catch(() => {});
  }
}

function encodeUtf8(text: string): Uint8Array {
  const out: number[] = [];
  for (let i = 0; i < text.length; i++) {
    let c = text.charCodeAt(i);
    if (c >= 0xd800 && c <= 0xdbff && i + 1 < text.length) {
      const low = text.charCodeAt(i + 1);
      if (low >= 0xdc00 && low <= 0xdfff) {
        c = ((c - 0xd800) << 10) + (low - 0xdc00) + 0x10000;
        i += 1;
      }
    }
    if (c < 0x80) {
      out.push(c);
    } else if (c < 0x800) {
      out.push(0xc0 | (c >> 6), 0x80 | (c & 0x3f));
    } else if (c < 0x10000) {
      out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 0x3f), 0x80 | (c & 0x3f));
    } else {
      out.push(
        0xf0 | (c >> 18),
        0x80 | ((c >> 12) & 0x3f),
        0x80 | ((c >> 6) & 0x3f),
        0x80 | (c & 0x3f),
      );
    }
  }
  return new Uint8Array(out);
}

function decodeUtf8(bytes: Uint8Array): string {
  let out = '';
  let i = 0;
  while (i < bytes.length) {
    const b0 = bytes[i++];
    if (b0 < 0x80) {
      out += String.fromCharCode(b0);
    } else if ((b0 & 0xe0) === 0xc0 && i < bytes.length) {
      const b1 = bytes[i++];
      out += String.fromCharCode(((b0 & 0x1f) << 6) | (b1 & 0x3f));
    } else if ((b0 & 0xf0) === 0xe0 && i + 1 < bytes.length) {
      const b1 = bytes[i++];
      const b2 = bytes[i++];
      out += String.fromCharCode(((b0 & 0x0f) << 12) | ((b1 & 0x3f) << 6) | (b2 & 0x3f));
    } else if ((b0 & 0xf8) === 0xf0 && i + 2 < bytes.length) {
      const b1 = bytes[i++];
      const b2 = bytes[i++];
      const b3 = bytes[i++];
      const cp = ((b0 & 0x07) << 18) | ((b1 & 0x3f) << 12) | ((b2 & 0x3f) << 6) | (b3 & 0x3f);
      const u = cp - 0x10000;
      out += String.fromCharCode(0xd800 | (u >> 10), 0xdc00 | (u & 0x3ff));
    }
  }
  return out;
}
