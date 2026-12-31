// Loaded only into the performance example. Observe the actual drawable, without
// changing the render loop, GPU commands, or the device's presentation policy.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#import <objc/runtime.h>
#import <sys/resource.h>

@implementation CAMetalLayer (MiseTrace)
+ (void)load {
    method_exchangeImplementations(class_getInstanceMethod(self, @selector(nextDrawable)),
                                  class_getInstanceMethod(self, @selector(miseTraceDrawable)));
}
- (id<CAMetalDrawable>)miseTraceDrawable {
    static double last;
    if (CACurrentMediaTime() > last + .25) {
        last = CACurrentMediaTime();
        dispatch_async(dispatch_get_main_queue(), ^{
            for (NSWindow *w in NSApp.windows) {
                if ([w.title isEqualToString:@"Mise Performance"]) {
                    w.level = NSFloatingWindowLevel;
                    [w orderFrontRegardless];
                }
            }
        });
    }
    id<CAMetalDrawable> drawable = [self miseTraceDrawable];
    double acquired = CACurrentMediaTime();
    fprintf(stderr, "ACQUIRE %.9f\n", acquired);
    [drawable addPresentedHandler:^(id<MTLDrawable> frame) {
        struct rusage usage;
        getrusage(RUSAGE_SELF, &usage);
        fprintf(stderr, "FRAME %.9f %.9f %ld\n", acquired, frame.presentedTime, usage.ru_maxrss);
    }];
    return drawable;
}
@end
