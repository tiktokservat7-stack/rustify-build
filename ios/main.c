// Entry point of the iOS app bundle. Rustify takes over from here and runs
// its event loop, which calls UIApplicationMain.
extern void rustify_ios_main(void);

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;
    rustify_ios_main();
    return 0;
}
