// IronsideOsCapabilities.ets
// Real 8-domain native HarmonyOS NEXT OS capabilities executor & governed bridge (ADR-0035).

import { util } from '@kit.ArkTS';
import {
  abilityAccessCtrl,
  bundleManager,
  common,
  Permissions,
  Want,
} from '@kit.AbilityKit';
import { asset } from '@kit.AssetStoreKit';
import { batteryInfo, pasteboard, power } from '@kit.BasicServicesKit';
import { connection } from '@kit.NetworkKit';
import { notificationManager } from '@kit.NotificationKit';
import { userAuth } from '@kit.UserAuthenticationKit';
import { IronsideControlPlane } from './generated/IronsideControlPlane';

export type IronsideOsErrorCode =
  | 'denied'
  | 'restricted'
  | 'permanently_denied'
  | 'cancelled'
  | 'unavailable'
  | 'unsupported'
  | 'invalid_input'
  | 'internal';

export interface IronsideOsCapabilityOutcome {
  rc: number;
  rawJson: string | null;
}

interface NativeCapabilityEnvelope {
  domain?: string;
  op?: string;
  params?: Record<string, Object>;
}

interface DeepLinkEntry {
  url: string;
  scheme: string;
  is_universal: boolean;
}

interface CapabilityOkPayload {
  found?: boolean;
  secret_base64?: string;
  deleted?: boolean;
  status?: string;
  available?: boolean;
  enrolled?: boolean;
  kind?: string;
  fallback_available?: boolean;
  granted?: boolean;
  id?: string;
  delivered?: boolean;
  cancelled?: boolean;
  token?: string;
  provider?: string;
  completed?: boolean;
  links?: DeepLinkEntry[];
  opened?: boolean;
  text?: string;
  cleared?: boolean;
  has_image?: boolean;
  html?: string;
  network?: string;
  network_metered?: boolean;
  charging?: boolean;
  power_source?: string;
  low_power_mode?: boolean;
  thermal_state?: string;
  battery_level_percent?: number;
  battery_level?: number;
}

interface OhosBusinessError {
  code?: number;
  message?: string;
}

interface BiometricAvailability {
  available: boolean;
  enrolled: boolean;
  kind: string;
  fallbackAvailable: boolean;
}

export class IronsideOsCapabilitiesBridge {
  private abilityContext: common.UIAbilityContext | null = null;
  private pendingDeepLinks: DeepLinkEntry[] = [];
  private pushToken: string | null = null;
  private readonly base64 = new util.Base64Helper();
  private readonly textEncoder = new util.TextEncoder();

  attachContext(context: common.UIAbilityContext | null): void {
    this.abilityContext = context;
  }

  setPushToken(token: string | null): void {
    this.pushToken = token && token.trim().length > 0 ? token.trim() : null;
  }

  enqueueIncomingUri(rawUrl: string): void {
    const trimmed = rawUrl.trim();
    if (trimmed.length === 0) {
      return;
    }
    const colonIdx = trimmed.indexOf(':');
    const scheme = colonIdx > 0 ? trimmed.slice(0, colonIdx).toLowerCase() : '';
    this.pendingDeepLinks.push({
      url: trimmed,
      scheme,
      is_universal: scheme === 'https' || scheme === 'http',
    });
  }

  dispatchGovernedAction(
    action: string,
    params: Record<string, Object>,
    actor: 'human' | 'agent' = 'human'
  ): IronsideOsCapabilityOutcome {
    const requestJson = JSON.stringify({
      action,
      actor,
      params,
    });
    const rc = IronsideControlPlane.dispatchOsCapabilityJson(requestJson);
    const rawJson = IronsideControlPlane.takeOsCapabilityResultJson();
    return { rc, rawJson };
  }

  /**
   * Executes a canonical `CallbackOsCapabilityHost` JSON envelope
   * `{"domain":"...","op":"...","params":{...}}` against HarmonyOS NEXT standard Kit APIs.
   */
  executeNativeRequestJson(requestJson: string): string {
    let envelope: NativeCapabilityEnvelope;
    try {
      envelope = JSON.parse(requestJson) as NativeCapabilityEnvelope;
    } catch {
      return this.encodeError('invalid_input', 'malformed capability JSON envelope');
    }
    const domain = envelope.domain ?? '';
    const op = envelope.op ?? '';
    const params: Record<string, Object> = envelope.params ?? {};

    switch (domain) {
      case 'secure_storage':
        return this.handleSecureStorage(op, params);
      case 'permissions':
        return this.handlePermissions(op, params);
      case 'biometrics':
        return this.handleBiometrics(op, params);
      case 'notifications':
        return this.handleNotifications(op, params);
      case 'share_picker':
        return this.handleSharePicker(op, params);
      case 'deep_links':
        return this.handleDeepLinks(op, params);
      case 'clipboard':
        return this.handleClipboard(op, params);
      case 'device_state':
        return this.handleDeviceState(op);
      default:
        return this.encodeError('unsupported', `unknown domain: ${domain}`);
    }
  }

  // --- 1. SecureStorage (@kit.AssetStoreKit) ---

  private handleSecureStorage(op: string, params: Record<string, Object>): string {
    const service = this.getStr(params, 'service');
    const account = this.getStr(params, 'account');
    if (!this.isValidIdentifier(service) || !this.isValidIdentifier(account)) {
      return this.encodeError('invalid_input', 'invalid secure storage key');
    }
    const aliasBytes = this.textEncoder.encodeInto(`${service}:${account}`);
    try {
      if (op === 'get') {
        const query: asset.AssetMap = new Map();
        query.set(asset.Tag.ALIAS, aliasBytes);
        query.set(asset.Tag.RETURN_TYPE, asset.ReturnType.ALL);
        const results = asset.querySync(query);
        if (!results || results.length === 0) {
          return this.encodeOk({ found: false });
        }
        const secretBytes = results[0].get(asset.Tag.SECRET) as Uint8Array | undefined;
        if (!secretBytes) {
          return this.encodeOk({ found: false });
        }
        const b64 = this.base64.encodeToStringSync(secretBytes);
        return this.encodeOk({ found: true, secret_base64: b64 });
      }
      if (op === 'set') {
        const b64 = this.getStr(params, 'secret_base64');
        const plain = this.getStr(params, 'secret');
        let secretBytes: Uint8Array;
        if (b64.length > 0) {
          secretBytes = this.base64.decodeSync(b64);
        } else if (plain.length > 0) {
          secretBytes = this.textEncoder.encodeInto(plain);
        } else {
          return this.encodeError('invalid_input', 'missing secret_base64');
        }
        const attr: asset.AssetMap = new Map();
        attr.set(asset.Tag.ALIAS, aliasBytes);
        attr.set(asset.Tag.SECRET, secretBytes);
        attr.set(asset.Tag.ACCESSIBILITY, asset.Accessibility.DEVICE_FIRST_UNLOCKED);
        attr.set(asset.Tag.CONFLICT_RESOLUTION, asset.ConflictResolution.OVERWRITE);
        asset.addSync(attr);
        return this.encodeOk({});
      }
      if (op === 'delete') {
        const query: asset.AssetMap = new Map();
        query.set(asset.Tag.ALIAS, aliasBytes);
        try {
          asset.removeSync(query);
          return this.encodeOk({ deleted: true });
        } catch (err) {
          const code = (err as OhosBusinessError)?.code ?? 0;
          if (code === 24000002) {
            return this.encodeOk({ deleted: false });
          }
          throw err as Error;
        }
      }
      return this.encodeError('unsupported', `unknown secure_storage op: ${op}`);
    } catch (err) {
      return this.encodeOhosException(err, 'AssetStoreKit operation failed');
    }
  }

  // --- 2. Permissions (@kit.AbilityKit abilityAccessCtrl) ---

  private handlePermissions(op: string, params: Record<string, Object>): string {
    const perm = this.getStr(params, 'permission');
    if (perm.length === 0) {
      return this.encodeError('invalid_input', 'missing permission');
    }
    if (op === 'check') {
      return this.encodeOk({ status: this.checkPermissionStatus(perm) });
    }
    if (op === 'request') {
      const current = this.checkPermissionStatus(perm);
      if (current === 'granted' || current === 'unsupported') {
        return this.encodeOk({ status: current });
      }
      const ohosPerm = this.mapToOhosPermission(perm);
      if (!ohosPerm) {
        return this.encodeOk({ status: current });
      }
      if (!this.abilityContext) {
        return this.encodeError('unavailable', 'UIAbilityContext required to request permission');
      }
      try {
        const atManager = abilityAccessCtrl.createAtManager();
        atManager.requestPermissionsFromUser(this.abilityContext, [ohosPerm]).catch(() => {});
        return this.encodeOk({ status: 'not_determined' });
      } catch (err) {
        return this.encodeOhosException(err, 'abilityAccessCtrl request failed');
      }
    }
    return this.encodeError('unsupported', `unknown permissions op: ${op}`);
  }

  private checkPermissionStatus(perm: string): string {
    if (perm === 'files') {
      return 'granted';
    }
    if (perm === 'notifications') {
      try {
        return notificationManager.isNotificationEnabledSync() ? 'granted' : 'denied';
      } catch {
        return 'not_determined';
      }
    }
    if (perm === 'biometrics') {
      const avail = this.probeBiometricAvailability();
      return avail.available ? 'granted' : 'denied';
    }
    const ohosPerm = this.mapToOhosPermission(perm);
    if (!ohosPerm) {
      return 'unsupported';
    }
    try {
      const bundleInfo = bundleManager.getBundleInfoForSelfSync(
        bundleManager.BundleFlag.GET_BUNDLE_INFO_WITH_APPLICATION
      );
      const tokenId = bundleInfo.appInfo.accessTokenId;
      const atManager = abilityAccessCtrl.createAtManager();
      const grant = atManager.checkAccessTokenSync(tokenId, ohosPerm);
      return grant === abilityAccessCtrl.GrantStatus.PERMISSION_GRANTED ? 'granted' : 'denied';
    } catch {
      return 'not_determined';
    }
  }

  private mapToOhosPermission(perm: string): Permissions | null {
    switch (perm) {
      case 'camera':
        return 'ohos.permission.CAMERA';
      case 'microphone':
        return 'ohos.permission.MICROPHONE';
      case 'photos':
        return 'ohos.permission.READ_IMAGEVIDEO';
      case 'location_when_in_use':
        return 'ohos.permission.LOCATION';
      case 'location_always':
        return 'ohos.permission.LOCATION_IN_BACKGROUND';
      case 'contacts':
        return 'ohos.permission.READ_CONTACTS';
      case 'bluetooth':
        return 'ohos.permission.ACCESS_BLUETOOTH';
      default:
        return null;
    }
  }

  // --- 3. Biometrics (@kit.UserAuthenticationKit) ---

  private handleBiometrics(op: string, params: Record<string, Object>): string {
    if (op === 'availability') {
      const avail = this.probeBiometricAvailability();
      return this.encodeOk({
        available: avail.available,
        enrolled: avail.enrolled,
        kind: avail.kind,
        fallback_available: avail.fallbackAvailable,
      });
    }
    if (op === 'authenticate') {
      const reason = this.getStr(params, 'reason').trim();
      if (reason.length === 0) {
        return this.encodeError('invalid_input', 'biometric reason must not be empty');
      }
      const avail = this.probeBiometricAvailability();
      if (!avail.available && !avail.fallbackAvailable) {
        return this.encodeError('unavailable', 'no UserAuthenticationKit authenticator enrolled');
      }
      return this.encodeError(
        'unavailable',
        'HarmonyOS UserAuthInstance.start() is asynchronous; attach async callback bridge for interactive auth'
      );
    }
    return this.encodeError('unsupported', `unknown biometrics op: ${op}`);
  }

  private probeBiometricAvailability(): BiometricAvailability {
    const faceOk = this.isUserAuthTypeAvailable(userAuth.UserAuthType.FACE);
    const fingerOk = this.isUserAuthTypeAvailable(userAuth.UserAuthType.FINGERPRINT);
    const pinOk = this.isUserAuthTypeAvailable(userAuth.UserAuthType.PIN);
    const kind = faceOk && fingerOk
      ? 'multiple'
      : faceOk
        ? 'face'
        : fingerOk
          ? 'fingerprint'
          : 'none';
    const available = faceOk || fingerOk;
    return {
      available,
      enrolled: available,
      kind,
      fallbackAvailable: pinOk,
    };
  }

  private isUserAuthTypeAvailable(authType: userAuth.UserAuthType): boolean {
    try {
      userAuth.getAvailableStatus(authType, userAuth.AuthTrustLevel.ATL2);
      return true;
    } catch {
      return false;
    }
  }

  // --- 4. Notifications (@kit.NotificationKit) ---

  private handleNotifications(op: string, params: Record<string, Object>): string {
    try {
      if (op === 'authorize') {
        const enabled = notificationManager.isNotificationEnabledSync();
        if (!enabled && this.abilityContext) {
          notificationManager.requestEnableNotification(this.abilityContext).catch(() => {});
        }
        return this.encodeOk({
          granted: enabled,
          status: enabled ? 'granted' : 'not_determined',
        });
      }
      if (op === 'post') {
        const title = this.getStr(params, 'title');
        const body = this.getStr(params, 'body');
        if (title.trim().length === 0 && body.trim().length === 0) {
          return this.encodeError('invalid_input', 'empty notification payload');
        }
        const idStr = this.getStr(params, 'id') || `ironside-${Date.now()}`;
        const numericId = this.hashNotificationId(idStr);
        const req: notificationManager.NotificationRequest = {
          id: numericId,
          content: {
            notificationContentType: notificationManager.ContentType.NOTIFICATION_CONTENT_BASIC_TEXT,
            normal: {
              title,
              text: body,
              additionalText: this.getStr(params, 'subtitle'),
            },
          },
        };
        notificationManager.publish(req).catch(() => {});
        return this.encodeOk({ id: idStr, delivered: true });
      }
      if (op === 'cancel') {
        const idStr = this.getStr(params, 'id').trim();
        if (idStr.length === 0) {
          return this.encodeError('invalid_input', 'missing notification id');
        }
        notificationManager.cancel(this.hashNotificationId(idStr)).catch(() => {});
        return this.encodeOk({ cancelled: true });
      }
      if (op === 'request_push_token') {
        if (this.pushToken) {
          return this.encodeOk({ token: this.pushToken, provider: 'hms_push' });
        }
        return this.encodeError('unavailable', 'HarmonyOS PushKit token not registered');
      }
      return this.encodeError('unsupported', `unknown notifications op: ${op}`);
    } catch (err) {
      return this.encodeOhosException(err, 'NotificationKit operation failed');
    }
  }

  // --- 5. Share & Picker (@kit.AbilityKit Want) ---

  private handleSharePicker(op: string, params: Record<string, Object>): string {
    if (op === 'share' || op === 'share_text' || op === 'share_url') {
      const text = this.getStr(params, 'text');
      const url = this.getStr(params, 'url');
      const title = this.getStr(params, 'title');
      const combined = [text, url].filter((s) => s.length > 0).join('\n');
      if (combined.length === 0) {
        return this.encodeError('invalid_input', 'empty share payload');
      }
      if (!this.abilityContext) {
        return this.encodeError('unavailable', 'UIAbilityContext required for system share');
      }
      try {
        const want: Want = {
          action: 'ohos.want.action.sendData',
          type: 'text/plain',
          parameters: {
            'ability.params.stream': combined,
            title,
          },
        };
        this.abilityContext.startAbility(want).catch(() => {});
        return this.encodeOk({ completed: true });
      } catch (err) {
        return this.encodeOhosException(err, 'share Want dispatch failed');
      }
    }
    if (op === 'pick_files' || op === 'pick_media' || op === 'save_file') {
      return this.encodeError(
        'unavailable',
        'HarmonyOS DocumentViewPicker / PhotoViewPicker requires async UIAbility picker bridge'
      );
    }
    return this.encodeError('unsupported', `unknown share_picker op: ${op}`);
  }

  // --- 6. DeepLink (@kit.AbilityKit Want + pending queue) ---

  private handleDeepLinks(op: string, params: Record<string, Object>): string {
    if (op === 'consume_pending') {
      const links = this.pendingDeepLinks.slice();
      this.pendingDeepLinks = [];
      return this.encodeOk({ links });
    }
    if (op === 'open_url') {
      const raw = this.getStr(params, 'url').trim();
      if (raw.length === 0 || !raw.includes(':')) {
        return this.encodeError('invalid_input', 'invalid url');
      }
      const scheme = raw.slice(0, raw.indexOf(':')).toLowerCase();
      if (scheme === 'javascript' || scheme === 'file' || scheme === 'data' || scheme === 'vbscript') {
        return this.encodeError('denied', `blocked unsafe scheme: ${scheme}`);
      }
      if (!this.abilityContext) {
        return this.encodeError('unavailable', 'UIAbilityContext required to open external URL');
      }
      try {
        const want: Want = {
          action: 'ohos.want.action.viewData',
          uri: raw,
        };
        this.abilityContext.startAbility(want).catch(() => {});
        return this.encodeOk({ opened: true });
      } catch (err) {
        return this.encodeOhosException(err, 'open_url Want failed');
      }
    }
    if (op === 'register_scheme') {
      return this.encodeError(
        'unsupported',
        'URL schemes must be declared statically in HarmonyOS module.json5 skills'
      );
    }
    return this.encodeError('unsupported', `unknown deep_links op: ${op}`);
  }

  // --- 7. Clipboard (@kit.BasicServicesKit pasteboard) ---

  private handleClipboard(op: string, params: Record<string, Object>): string {
    try {
      const board = pasteboard.getSystemPasteboard();
      if (op === 'read_text') {
        if (!board.hasDataSync()) {
          return this.encodeOk({ found: false });
        }
        const data = board.getDataSync();
        const text = data.getPrimaryText();
        return text !== undefined && text !== null
          ? this.encodeOk({ found: true, text })
          : this.encodeOk({ found: false });
      }
      if (op === 'write_text') {
        const text = this.getStr(params, 'text');
        const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_PLAIN, text);
        board.setDataSync(data);
        return this.encodeOk({});
      }
      if (op === 'clear') {
        board.clearDataSync();
        return this.encodeOk({ cleared: true });
      }
      if (op === 'has_image') {
        const hasImg = board.hasDataSync()
          ? board.getDataSync().hasType(pasteboard.MIMETYPE_PIXELMAP)
          : false;
        return this.encodeOk({ has_image: hasImg });
      }
      if (op === 'read') {
        const fmt = this.getStr(params, 'format') || 'text';
        if (!board.hasDataSync()) {
          return this.encodeOk({ found: false });
        }
        const data = board.getDataSync();
        if (fmt === 'text') {
          const text = data.getPrimaryText();
          return text ? this.encodeOk({ found: true, text }) : this.encodeOk({ found: false });
        }
        if (fmt === 'html') {
          const html = data.getPrimaryHtml();
          return html ? this.encodeOk({ found: true, html }) : this.encodeOk({ found: false });
        }
        return this.encodeError('unsupported', `unsupported clipboard format: ${fmt}`);
      }
      if (op === 'write') {
        const fmt = this.getStr(params, 'format') || 'text';
        if (fmt === 'text') {
          const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_PLAIN, this.getStr(params, 'text'));
          board.setDataSync(data);
          return this.encodeOk({});
        }
        if (fmt === 'html') {
          const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_HTML, this.getStr(params, 'html'));
          board.setDataSync(data);
          return this.encodeOk({});
        }
        return this.encodeError('unsupported', `unsupported clipboard write format: ${fmt}`);
      }
      return this.encodeError('unsupported', `unknown clipboard op: ${op}`);
    } catch (err) {
      return this.encodeOhosException(err, 'pasteboard operation failed');
    }
  }

  // --- 8. DeviceState (@kit.BasicServicesKit batteryInfo/power + @kit.NetworkKit) ---

  private handleDeviceState(op: string): string {
    if (op !== 'sample') {
      return this.encodeError('unsupported', `unknown device_state op: ${op}`);
    }
    let pct: number | null = null;
    let charging = false;
    let powerSource = 'unknown';
    let lowPowerMode = false;
    let network = 'unknown';
    let networkMetered = false;

    try {
      const soc = batteryInfo.batterySOC;
      if (soc >= 0 && soc <= 100) {
        pct = soc;
      }
      const status = batteryInfo.chargingStatus;
      charging = status === batteryInfo.BatteryChargeState.ENABLE ||
        status === batteryInfo.BatteryChargeState.FULL;
      switch (batteryInfo.pluggedType) {
        case batteryInfo.BatteryPluggedType.AC:
          powerSource = 'ac';
          break;
        case batteryInfo.BatteryPluggedType.USB:
          powerSource = 'usb';
          break;
        case batteryInfo.BatteryPluggedType.NONE:
          powerSource = 'battery';
          break;
        default:
          powerSource = charging ? 'ac' : 'unknown';
      }
    } catch {
      // Fallback gracefully when batteryInfo kit is unavailable in simulator.
    }

    try {
      const mode = power.getPowerMode();
      lowPowerMode = mode === power.DevicePowerMode.MODE_POWER_SAVE ||
        mode === power.DevicePowerMode.MODE_EXTREME_POWER_SAVE;
    } catch {
      lowPowerMode = false;
    }

    try {
      const netHandle = connection.getDefaultNetSync();
      if (!netHandle || netHandle.netId === 0) {
        network = 'offline';
      } else {
        const caps = connection.getNetCapabilitiesSync(netHandle);
        const bearers = caps.bearerTypes ?? [];
        if (bearers.includes(connection.NetBearType.BEARER_WIFI)) {
          network = 'wifi';
        } else if (bearers.includes(connection.NetBearType.BEARER_CELLULAR)) {
          network = 'cellular';
        } else if (bearers.includes(connection.NetBearType.BEARER_ETHERNET)) {
          network = 'ethernet';
        }
        networkMetered = connection.isDefaultNetMeteredSync();
      }
    } catch {
      network = 'unknown';
    }

    const payload: CapabilityOkPayload = {
      network,
      network_metered: networkMetered,
      charging,
      power_source: powerSource,
      low_power_mode: lowPowerMode,
      thermal_state: 'nominal',
    };
    if (pct !== null) {
      payload.battery_level_percent = pct;
      payload.battery_level = pct / 100.0;
    }
    return this.encodeOk(payload);
  }

  /**
   * Maps HarmonyOS `abilityAccessCtrl` / HUKS / AssetStoreKit / UserAuthenticationKit error codes
   * into canonical cross-platform error tokens so failures never crash the ArkUI shell.
   */
  static normalizeOhosError(code: number): IronsideOsErrorCode {
    switch (code) {
      case 201:
      case 12100001:
      case 24000003:
        return 'denied';
      case 202:
      case 12100006:
        return 'restricted';
      case 12500003:
        return 'cancelled';
      case 12500005:
      case 12500010:
      case 24000005:
        return 'unavailable';
      case 801:
        return 'unsupported';
      case 401:
        return 'invalid_input';
      default:
        return 'internal';
    }
  }

  private isValidIdentifier(value: string): boolean {
    if (value.length === 0) {
      return false;
    }
    for (let i = 0; i < value.length; i++) {
      if (value.charCodeAt(i) < 0x20) {
        return false;
      }
    }
    return true;
  }

  private getStr(obj: Record<string, Object>, key: string): string {
    const val = obj[key];
    return typeof val === 'string' ? val : '';
  }

  private hashNotificationId(id: string): number {
    let h = 2166136261;
    for (let i = 0; i < id.length; i++) {
      h ^= id.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return Math.abs(h % 1000000) + 1;
  }

  private encodeOk(data: CapabilityOkPayload): string {
    return JSON.stringify({ ok: true, data });
  }

  private encodeError(code: IronsideOsErrorCode, detail: string): string {
    return JSON.stringify({ ok: false, code, error: detail });
  }

  private encodeOhosException(err: Object, fallback: string): string {
    const biz = err as OhosBusinessError;
    const code = typeof biz?.code === 'number'
      ? IronsideOsCapabilitiesBridge.normalizeOhosError(biz.code)
      : 'internal';
    const msg = typeof biz?.message === 'string' && biz.message.length > 0 ? biz.message : fallback;
    return this.encodeError(code, msg);
  }
}
