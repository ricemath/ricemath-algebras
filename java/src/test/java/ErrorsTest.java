import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.BasisProduct;
import com.ricemath.algebras.ErrorKind;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Errors reach Java as exceptions with the error kind and the fields of the error detail. */
public final class ErrorsTest {
    private ErrorsTest() {}

    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("probe")) {
            try {
                Algebras.version();
                System.out.println("loaded");
            } catch (UnsatisfiedLinkError e) {
                System.out.println(e.getMessage());
            }
            return;
        }
        byte[] complex = {-1};
        try {
            Algebras.mul(complex, new double[] {1}, new double[] {1, 2});
            Check.that(false, "a wrong length is rejected");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind of a wrong length: " + e.kind());
            Check.that(e.field().equals("a"), "field of a wrong length: " + e.field());
            Check.that(e.argumentPosition() >= 0, "position of a wrong length");
            Check.that(!e.getMessage().isEmpty(), "the message is not empty");
        }
        try {
            Algebras.commutator(complex, new double[] {1, 2}, new double[] {Double.NaN, 1});
            Check.that(false, "NaN is rejected");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("b"), "NaN: " + e);
        }
        try {
            Algebras.inverse(new byte[0], new double[] {0});
            Check.that(false, "the inverse of zero has no value");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.NO_VALUE, "kind of the inverse of zero: " + e.kind());
        }
        try {
            Algebras.cross7(new double[6], new double[7]);
            Check.that(false, "a short cross7 input is rejected");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.found().orElse(-1) == 6, "cross7: " + e);
        }
        try {
            Algebras.basisProduct(new byte[0], 5, 0);
            Check.that(false, "an index out of range is rejected");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "basis_product: " + e);
        }
        // The process goes on after an error.
        double[] p = Algebras.mul(complex, new double[] {1, 2}, new double[] {3, 4});
        Check.that(p[0] == -5 && p[1] == 10, "a call after an error works");
        BasisProduct bp = Algebras.basisProduct(complex, 1, 1);
        Check.that(bp.sign() == -1 && bp.index() == 0, "e1 e1 = -e0 in the complex numbers");
        Check.that(!Algebras.version().isEmpty(), "version");

        // A missing library gives a message that names the property and the file.
        List<String> cmd = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.algebras.lib=/nonexistent/none",
                "-cp", System.getProperty("java.class.path"), "ErrorsTest", "probe"));
        ProcessBuilder pb = new ProcessBuilder(cmd).redirectErrorStream(true);
        pb.environment().remove("RICEMATH_ALGEBRAS_LIB");
        pb.environment().remove("LD_LIBRARY_PATH");
        Process proc = pb.start();
        String out = new String(proc.getInputStream().readAllBytes());
        proc.waitFor();
        Check.that(out.contains("ricemath.algebras.lib") && out.contains(System.mapLibraryName("ricemath_algebras_capi")),
                "the loader message names the property and the file: " + out);
        Check.finish("ErrorsTest");
    }
}
