// Loaded only into the performance example. Observe the actual drawable, without
// changing the render loop, GPU commands, or the device's presentation policy.
#import <AppKit/AppKit.h>
#import <Foundation/Foundation.h>
#import <QuartzCore/QuartzCore.h>
#import <objc/runtime.h>
#import <sys/resource.h>
#import <unistd.h>
#import <stdatomic.h>

static void miseWriteLine(const char *buf, int len) {
    if (len > 0) {
        (void)write(STDERR_FILENO, buf, (size_t)len);
    }
}

static id<NSObject> gMisePerfActivity = nil;
static atomic_bool gMiseWindowRaised = false;

void mise_perf_begin_activity(void) {
    if (gMisePerfActivity == nil) {
        gMisePerfActivity = [[NSProcessInfo processInfo]
            beginActivityWithOptions:(NSActivityUserInitiated | NSActivityLatencyCritical)
                              reason:@"Mise Performance Measurement"];
    }
}

static void miseEnsureWindowVisible(BOOL discarded) {
    dispatch_async(dispatch_get_main_queue(), ^{
        for (NSWindow *w in NSApp.windows) {
            if ([w.title isEqualToString:@"Mise Performance"]) {
                BOOL visible = (w.occlusionState & NSWindowOcclusionStateVisible) != 0;
                char state[128];
                int length = snprintf(state, sizeof(state), "WINDOW %.9f %d %d %d %d %d\n",
                                      CACurrentMediaTime(), discarded, w.isVisible, visible,
                                      w.isOnActiveSpace, w.isKeyWindow);
                miseWriteLine(state, length);
                if (!w.isOnActiveSpace || !w.isVisible || !visible) {
                    if (!w.isOnActiveSpace) {
                        w.collectionBehavior = NSWindowCollectionBehaviorMoveToActiveSpace |
                                               NSWindowCollectionBehaviorFullScreenAuxiliary;
                    }
                    [w orderFrontRegardless];
                }
                gMiseWindowRaised = YES;
                break;
            }
        }
    });
}

@implementation CAMetalLayer (MiseTrace)
+ (void)load {
    mise_perf_begin_activity();
    method_exchangeImplementations(class_getInstanceMethod(self, @selector(nextDrawable)),
                                  class_getInstanceMethod(self, @selector(miseTraceDrawable)));
}
- (id<CAMetalDrawable>)miseTraceDrawable {
    if (!gMiseWindowRaised) {
        miseEnsureWindowVisible(NO);
    }
    id<CAMetalDrawable> drawable = [self miseTraceDrawable];
    double acquired = CACurrentMediaTime();
    char acqBuf[64];
    int acqLen = snprintf(acqBuf, sizeof(acqBuf), "ACQUIRE %.9f\n", acquired);
    miseWriteLine(acqBuf, acqLen);
    [drawable addPresentedHandler:^(id<MTLDrawable> frame) {
        if (frame.presentedTime <= 0.0) {
            miseEnsureWindowVisible(YES);
        }
        struct rusage usage;
        getrusage(RUSAGE_SELF, &usage);
        char frameBuf[128];
        int frameLen = snprintf(frameBuf, sizeof(frameBuf), "FRAME %.9f %.9f %ld\n",
                                acquired, frame.presentedTime, usage.ru_maxrss);
        miseWriteLine(frameBuf, frameLen);
    }];
    return drawable;
}
@end
