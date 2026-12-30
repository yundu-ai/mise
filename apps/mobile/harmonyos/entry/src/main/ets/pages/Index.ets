// Index.ets
// Main ArkUI entry page hosting the pure-native Ironside XComponent embedder (zero ArkWeb).

import { IronsidePage } from '@ironside/shell';

@Entry
@Component
struct Index {
  private handleBack: () => boolean = (): boolean => false;

  onBackPress(): boolean {
    return this.handleBack();
  }

  build() {
    Column() {
      IronsidePage({ registerBack: (handler: () => boolean) => { this.handleBack = handler; } })
    }
    .width('100%')
    .height('100%')
  }
}
