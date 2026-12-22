import java.nio.file.Files;
import java.nio.file.Path;

/** Small helpers of the plain Java tests: a check that counts failures, and the repository paths. */
final class Check {
    private static int failures;
    private static int checks;

    private Check() {}

    static synchronized void that(boolean ok, String what) {
        checks++;
        if (!ok) {
            failures++;
            System.out.println("FAIL: " + what);
        }
    }

    /** Ends a test program: prints the count and exits with 1 when a check failed. */
    static void finish(String name) {
        System.out.println(name + ": " + checks + " checks, " + failures + " failed");
        if (failures > 0 || checks == 0) {
            System.exit(1);
        }
    }

    static Path repo(String relative) {
        return Path.of(System.getProperty("ricemath.repo", ".")).resolve(relative);
    }

    static String text(String relative) throws java.io.IOException {
        return Files.readString(repo(relative));
    }
}
