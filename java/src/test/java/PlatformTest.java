import com.ricemath.algebras.Algebras;

/** A platform that the jar does not hold gives an error that names the platform and the property. */
public final class PlatformTest {
    private PlatformTest() {}

    /**
     * Runs the check.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        System.setProperty("ricemath.algebras.platform", "plan9-mips");
        try {
            Algebras.isAlternative(new byte[0]);
            Check.that(false, "an error is thrown for a platform that the jar does not hold");
        } catch (UnsatisfiedLinkError e) {
            String m = String.valueOf(e.getMessage());
            Check.that(m.contains("plan9-mips"), "the error names the platform: " + m);
            Check.that(m.contains("ricemath.algebras.lib"), "the error names the property: " + m);
        }
        Check.finish("PlatformTest");
    }
}
