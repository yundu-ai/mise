#pragma once

#include "../../../../ironside/platform-shells/ios/IronsideBridge.h"

#ifdef __cplusplus
extern "C" {
#endif

/// Registers `MiseApp` as the default and `"mise"` mobile app factory inside Ironside's mobile bridge.
void mise_mobile_register(void);

#ifdef __cplusplus
}
#endif
