import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import java.math.BigInteger;
import java.nio.file.Files;
import java.util.List;

/** Replays tests/fixtures/rotation.tsv through the rotation methods, and checks the other new methods and their errors. */
public final class RotationTest {
    private static final double EPS = 2.220446049250313e-16;

    private RotationTest() {}

    static ErrorKind kind(Runnable r) {
        try {
            r.run();
        } catch (AlgebrasException e) {
            return e.kind();
        }
        return null;
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Check.repo("tests/fixtures/rotation.tsv"));
        int rows = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            String[] given = f[1].split("\\|");
            double[] got;
            switch (f[0]) {
                case "rotate" -> got = Algebras.rotate(ReplayTest.nums(given[0]), ReplayTest.nums(given[1]));
                case "rotation_to_matrix" -> got = Algebras.rotationToMatrix(ReplayTest.nums(given[0]));
                case "from_axis_angle" -> got = Algebras.fromAxisAngle(ReplayTest.nums(given[0]), ReplayTest.num(given[1]));
                default -> {
                    continue;
                }
            }
            rows++;
            double[] o = ReplayTest.nums(f[2]);
            double[] scale = ReplayTest.nums(f[4]);
            double k = Double.parseDouble(f[5]);
            Check.that(got.length == o.length, f[0] + ": length");
            for (int i = 0; i < Math.min(got.length, o.length); i++) {
                Check.that(Math.abs(got[i] - o[i]) <= k * EPS * scale[i], f[0] + "[" + i + "]: " + got[i] + " not " + o[i]);
            }
        }
        Check.that(rows >= 15, "the fixture has rows of the rotation functions");

        double[] id = {1, 0, 0, 0};
        double[] q = Algebras.fromAxisAngle(new double[] {0, 0, 1}, Math.PI / 2);
        Check.that(Algebras.angleBetween(id, id) == 0.0, "angle_between of equal rotations is 0");
        Check.that(Math.abs(Algebras.angleBetween(id, q) - Math.PI / 2) < 1e-12, "angle_between of a quarter turn");
        double[] mid = Algebras.slerp(id, q, 0.0);
        Check.that(Math.abs(mid[0] - 1) < 1e-15 && Math.abs(mid[3]) < 1e-15, "slerp at 0 gives the first rotation");
        double[] s = Algebras.splitOctonionMul(new double[] {1, 0, 0, 0, 0, 0, 0, 0}, new double[] {0, 1, 0, 0, 0, 0, 0, 0});
        Check.that(s[1] == 1.0 && s[0] == 0.0, "split octonion product with the unit");
        double[] c9 = new double[9];
        double[][] comp = Algebras.composeU(id, c9, q, c9);
        Check.that(Math.abs(comp[0][3] - q[3]) < 1e-15 && comp[1].length == 9, "compose_u with the identity");
        double[][] inv = Algebras.inverseRotationU(q, c9);
        Check.that(Math.abs(inv[0][3] + q[3]) < 1e-15, "inverse_rotation_u negates the vector part");
        double[][] rot = Algebras.rotateU(id, c9, new double[] {1, 2, 3}, c9);
        Check.that(Math.abs(rot[0][1] - 2) < 1e-15 && rot[1].length == 9, "rotate_u with the identity");
        double[][] mu = Algebras.mulU(new byte[] {-1}, new double[] {1, 2}, new double[4], new double[] {3, 4}, new double[4]);
        Check.that(Math.abs(mu[0][0] - -5) < 1e-15 && Math.abs(mu[0][1] - 10) < 1e-15 && mu[1].length == 4, "mul_u");
        double[] im = Algebras.intervalMul(new byte[] {-1}, new double[][] {{1, 1}, {2, 2}}, new double[][] {{3, 3}, {4, 4}});
        Check.that(im.length == 4 && im[0] <= -5 && im[1] >= -5 && im[2] <= 10 && im[3] >= 10, "interval_mul contains the product");
        double[] in = Algebras.intervalNorm(new byte[] {-1}, new double[][] {{3, 3}, {4, 4}});
        Check.that(in.length == 2 && in[0] <= 25 && in[1] >= 25, "interval_norm contains 25");
        Check.that(Algebras.bigRatioQuotient("1/2", "3/4").equals("2/3"), "big_ratio_quotient");
        BigInteger[] r = Algebras.ratioInverse(BigInteger.valueOf(-2), BigInteger.valueOf(6));
        Check.that(r[0].equals(BigInteger.valueOf(-3)) && r[1].equals(BigInteger.ONE), "ratio_inverse " + r[0] + "/" + r[1]);
        int[] t = Algebras.tableProduct(0, 1, 2);
        Check.that(Math.abs(t[0]) == 1 && t[1] >= 0 && t[1] < 8, "table_product");

        // one invalid input for each new function
        Check.that(kind(() -> Algebras.rotate(new double[3], new double[3])) == ErrorKind.INVALID_INPUT, "rotate: length");
        Check.that(kind(() -> Algebras.rotationToMatrix(new double[3])) == ErrorKind.INVALID_INPUT, "rotation_to_matrix: length");
        Check.that(kind(() -> Algebras.fromAxisAngle(new double[2], 1)) == ErrorKind.INVALID_INPUT, "from_axis_angle: length");
        Check.that(kind(() -> Algebras.angleBetween(new double[3], id)) == ErrorKind.INVALID_INPUT, "angle_between: length");
        Check.that(kind(() -> Algebras.slerp(id, new double[3], 0.5)) == ErrorKind.INVALID_INPUT, "slerp: length");
        Check.that(kind(() -> Algebras.composeU(id, new double[3], id, c9)) == ErrorKind.INVALID_INPUT, "compose_u: length");
        Check.that(kind(() -> Algebras.inverseRotationU(id, new double[3])) == ErrorKind.INVALID_INPUT, "inverse_rotation_u: length");
        Check.that(kind(() -> Algebras.rotateU(id, c9, new double[2], c9)) == ErrorKind.INVALID_INPUT, "rotate_u: length");
        Check.that(kind(() -> Algebras.splitOctonionMul(new double[7], new double[8])) != null, "split_octonion_mul: length");
        Check.that(kind(() -> Algebras.mulU(new byte[] {-1}, new double[3], new double[4], new double[2], new double[4])) != null, "mul_u: length");
        Check.that(kind(() -> Algebras.intervalMul(new byte[] {-1}, new double[][] {{2, 1}, {0, 0}}, new double[][] {{1, 1}, {1, 1}})) != null, "interval_mul: lo above hi");
        Check.that(kind(() -> Algebras.intervalNorm(new byte[] {-1}, new double[][] {{1, 1}})) != null, "interval_norm: length");
        Check.that(kind(() -> Algebras.bigRatioQuotient("1", "0")) == ErrorKind.NO_VALUE, "big_ratio_quotient: zero divisor");
        Check.that(kind(() -> Algebras.ratioInverse(BigInteger.ZERO, BigInteger.ONE)) == ErrorKind.NO_VALUE, "ratio_inverse: zero");
        Check.that(kind(() -> Algebras.tableProduct(0, 8, 0)) == ErrorKind.INVALID_INPUT, "table_product: index");
        LanguageGapsTest.run();
        Check.finish("RotationTest");
    }
}
