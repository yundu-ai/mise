import { common } from '@kit.AbilityKit';
import { window } from '@kit.ArkUI';
import { systemShare } from '@kit.ShareKit';
import { scanBarcode, scanCore } from '@kit.ScanKit';
import { uniformTypeDescriptor } from '@kit.ArkData';

interface MiseAction {
  action: string;
  text?: string;
  enabled?: boolean;
}

export async function dispatchMiseAction(context: common.UIAbilityContext, raw: string,
  emit: (result: string) => void): Promise<void> {
  const request = JSON.parse(raw) as MiseAction;
  try {
    switch (request.action) {
      case 'share': {
        const data = new systemShare.SharedData({
          utd: uniformTypeDescriptor.UniformDataType.PLAIN_TEXT, content: request.text
        });
        await new systemShare.ShareController(data).show(context, {});
        emit('{"event":"share-handed-off"}');
        break;
      }
      case 'scan': {
        const result = await scanBarcode.startScanForResult(context, { scanTypes: [scanCore.ScanType.QR_CODE] });
        emit(JSON.stringify({ scan: result.originalValue }));
        break;
      }
      case 'keep_awake': {
        const current = await window.getLastWindow(context);
        await current.setWindowKeepScreenOn(request.enabled ?? false);
        break;
      }
      case 'timer_schedule':
        emit('{"event":"notification-error"}');
        break;
    }
  } catch {
    if (request.action === 'scan') emit('{"event":"paired","ok":false}');
    if (request.action === 'share') emit('{"event":"share-error"}');
  }
}
