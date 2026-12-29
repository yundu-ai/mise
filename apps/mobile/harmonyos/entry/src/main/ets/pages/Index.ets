// Index.ets
// Main ArkUI entry page hosting the pure-native Ironside XComponent embedder (zero ArkWeb).

import { IronsidePage } from '@ironside/shell';

@Entry
@Component
struct Index {
  build() {
    Column() {
      IronsidePage()
    }
    .width('100%')
    .height('100%')
  }
}
