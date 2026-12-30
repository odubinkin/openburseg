// AppKit main-thread bridge. Miniquad retains ownership of the view.
#import <AppKit/AppKit.h>

NSInteger obs_window_style(NSView *view) {
    return view.window ? (NSInteger)view.window.styleMask : -1;
}

// Preserve unrelated options and let AppKit restore its own transition flags.
static void updatePresentation(BOOL fullscreen) {
    const NSApplicationPresentationOptions hidden =
        NSApplicationPresentationHideDock | NSApplicationPresentationHideMenuBar;
    const NSApplicationPresentationOptions mask = hidden |
        NSApplicationPresentationAutoHideDock | NSApplicationPresentationAutoHideMenuBar;
    static BOOL applied;
    static NSApplicationPresentationOptions previous;
    NSApplicationPresentationOptions options = NSApp.presentationOptions;
    if (fullscreen) {
        if (!applied) previous = options & mask;
        applied = YES;
        if ((options & mask) != hidden)
            NSApp.presentationOptions = (options & ~mask) | hidden;
    } else if (applied) {
        if ((options & mask) == hidden)
            NSApp.presentationOptions = (options & ~mask) | previous;
        applied = NO;
    }
}

bool obs_game_pointer(NSView *view, NSPoint *point) {
    NSWindow *window = view.window;
    BOOL active = NSApp.active && window.keyWindow;
    updatePresentation(active && (window.styleMask & NSWindowStyleMaskFullScreen));

    // AppKit can reset the cursor after a trip to the Dock. Reapply a blank
    // cursor without incrementing the process-wide NSCursor hide count.
    static NSCursor *blank;
    *point = [view convertPoint:window.mouseLocationOutsideOfEventStream fromView:nil];
    if (active && NSMouseInRect(*point, view.bounds, view.flipped)) {
        if (!blank) {
            NSImage *image = [NSImage imageWithSize:NSMakeSize(1, 1) flipped:NO
                drawingHandler:^BOOL(NSRect rect) {
                    NSRectFillUsingOperation(rect, NSCompositingOperationClear);
                    return YES;
                }];
            blank = [[NSCursor alloc] initWithImage:image hotSpot:NSZeroPoint];
        }
        [blank set];
        return true;
    }
    if (blank && NSCursor.currentCursor == blank) [NSCursor.arrowCursor set];
    return false;
}
