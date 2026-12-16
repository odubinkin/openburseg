// Forward Finder's initial Open Documents event to the game as an argument.
#import <Cocoa/Cocoa.h>
#include <stdio.h>
#include <unistd.h>

static void runGame(NSArray<NSString *> *arguments) {
    NSString *game = [[[NSBundle mainBundle] executablePath]
        stringByDeletingLastPathComponent];
    game = [game stringByAppendingPathComponent:@"openburseg"];
    char *argv[arguments.count + 2];
    argv[0] = (char *)game.fileSystemRepresentation;
    for (NSUInteger index = 0; index < arguments.count; index++) {
        argv[index + 1] = (char *)arguments[index].fileSystemRepresentation;
    }
    argv[arguments.count + 1] = NULL;
    execv(argv[0], argv);
    perror(argv[0]);
    exit(EXIT_FAILURE);
}

@interface OpenBursegLauncher : NSObject <NSApplicationDelegate>
@property(nonatomic, copy) NSString *document;
@end

@implementation OpenBursegLauncher
- (void)application:(NSApplication *)app openFiles:(NSArray<NSString *> *)filenames {
    self.document = filenames.firstObject;
    [app replyToOpenOrPrint:self.document ? NSApplicationDelegateReplySuccess
                                         : NSApplicationDelegateReplyFailure];
}

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    // Give queued launch events a chance to reach the delegate before handing off.
    [self performSelector:@selector(launchGame) withObject:nil afterDelay:0];
}

- (void)launchGame {
    runGame(self.document ? @[self.document] : @[]);
}
@end

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        NSMutableArray<NSString *> *arguments = [NSMutableArray array];
        for (int index = 1; index < argc; index++) {
            if (strncmp(argv[index], "-psn_", 5) == 0) continue;
            [arguments addObject:[[NSFileManager defaultManager]
                stringWithFileSystemRepresentation:argv[index] length:strlen(argv[index])]];
        }
        if (arguments.count) runGame(arguments);

        NSApplication *app = [NSApplication sharedApplication];
        OpenBursegLauncher *delegate = [[OpenBursegLauncher alloc] init];
        app.delegate = delegate;
        [app run];
    }
    return EXIT_FAILURE;
}
