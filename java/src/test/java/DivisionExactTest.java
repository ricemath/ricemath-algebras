import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import com.ricemath.algebras.Ratio;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the exact division, determinant and uncertain quotient against the reference rows. */
public final class DivisionExactTest {
    private DivisionExactTest() {}

    private static Ratio ratio(String text) {
        String[] p = text.split("/");
        return new Ratio(new BigInteger(p[0]), new BigInteger(p[1]));
    }

    private static Ratio[] vec(String text) {
        String[] parts = text.split(";");
        Ratio[] r = new Ratio[parts.length];
        for (int i = 0; i < parts.length; i++) {
            r[i] = ratio(parts[i].split(",")[0]);
        }
        return r;
    }

    private static void ok(boolean c, String m) {
        if (!c) {
            throw new AssertionError(m);
        }
    }

    public static void main(String[] args) throws Exception {
        int count = 0;
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures/coefficients.tsv"));
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] row = line.split("\t");
            if (!row[1].equals("0") || row[0].equals("mul")) {
                continue;
            }
            byte[] sig;
            if (row[2].equals("-")) {
                sig = new byte[0];
            } else {
                String[] g = row[2].split(",");
                sig = new byte[g.length];
                for (int i = 0; i < g.length; i++) {
                    sig[i] = Byte.parseByte(g[i]);
                }
            }
            Ratio[] a = vec(row[3]);
            Ratio[] b = vec(row[4]);
            try {
                Ratio[] got = switch (row[0]) {
                    case "inverse_exact" -> Algebras.inverseExact(sig, b);
                    case "div_right_exact" -> Algebras.divRightExact(sig, a, b);
                    default -> Algebras.divLeftExact(sig, a, b);
                };
                ok(!row[5].equals("NoValue"), "expected NoValue: " + line);
                ok(java.util.Arrays.equals(got, vec(row[5])), line);
            } catch (AlgebrasException e) {
                ok(row[5].equals("NoValue") && e.kind() == ErrorKind.NO_VALUE, line);
            }
            count++;
        }
        ok(count > 20, "rows " + count);
        int sed = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/sedenion.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] row = line.split("\t");
            if (!row[0].equals("zero_divisor_quartic") && !row[0].equals("left_determinant")) {
                continue;
            }
            String[] parts = row[3].split(";");
            Ratio[] v = new Ratio[parts.length];
            for (int i = 0; i < v.length; i++) {
                v[i] = Ratio.of(Long.parseLong(parts[i]));
            }
            Ratio got = row[0].equals("left_determinant") ? Algebras.leftDeterminant(v) : Algebras.zeroDivisorQuartic(v);
            ok(got.equals(Ratio.of(Long.parseLong(row[5]))), line);
            sed++;
        }
        ok(sed > 10, "sedenion rows " + sed);
        Ratio[] z = {Ratio.of(0), Ratio.of(0)};
        Ratio[] ab = {Ratio.of(1, 2), Ratio.of(3)};
        ok(Algebras.associatorExact(new byte[] {-1}, ab, ab, ab)[0].num().signum() == 0, "associator");
        try {
            Algebras.leftDeterminant(new Ratio[3]);
            ok(false, "short sedenion");
        } catch (AlgebrasException e) {
            ok(e.kind() == ErrorKind.INVALID_INPUT, "kind");
        }
        try {
            Algebras.inverseExact(new byte[] {-1}, z);
            ok(false, "zero inverse");
        } catch (AlgebrasException e) {
            ok(e.kind() == ErrorKind.NO_VALUE, "kind");
        }
        byte[] sig = {-1, -1};
        double[] a = {1, 2, 3, 4};
        double[] b = {0.5, -1, 2, 0.25};
        double[] zero = new double[16];
        for (double[][] r : new double[][][] {Algebras.divRightU(sig, a, zero, b, zero), Algebras.divLeftU(sig, a, zero, b, zero)}) {
            for (double c : r[1]) {
                ok(Double.doubleToRawLongBits(c) == 0L, "zero covariance");
            }
        }
        double[][] e = Algebras.evaluateU(new byte[0], new int[] {0, 0, -1}, new double[][] {{2.0}}, new double[][] {{0.25}});
        ok(Math.abs(e[0][0] - 4.0) < 1e-12 && Math.abs(e[1][0] - 4.0) < 1e-9, "evaluateU");
        try {
            Algebras.evaluateU(new byte[0], new int[] {-1}, new double[][] {{2.0}}, new double[][] {{0.25}});
            ok(false, "bad steps");
        } catch (AlgebrasException ex) {
            ok(ex.kind() == ErrorKind.INVALID_INPUT, "kind");
        }
        try {
            Algebras.divRightU(sig, new double[1], zero, b, zero);
            ok(false, "short a");
        } catch (AlgebrasException ex) {
            ok(ex.kind() == ErrorKind.INVALID_INPUT, "kind");
        }
        System.out.println("DivisionExactTest ok");
    }
}
