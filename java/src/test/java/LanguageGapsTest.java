import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import java.math.BigInteger;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

/** Replay and edge checks for the Java expression, interval, fraction and rotation bindings. */
public final class LanguageGapsTest {
    private static final byte[] Q = {-1, -1};
    private static final double[] A = {0.7310585786, -1.2345678901, 0.3183008862, 2.2360679775};
    private static final double[] B = {-0.4142135624, 0.5772156649, 1.6180339887, -0.6931481806};
    private static final double[] ROT = {0.18257418584, 0.36514837167, 0.54772255751, 0.73029674334};
    private static final double[] ANGLES = {0.31, -0.27, 0.19};
    private static final Pattern NUMBER = Pattern.compile("[-+]?(?:[0-9]+(?:\\.[0-9]*)?|\\.[0-9]+)(?:[eE][-+]?[0-9]+)?");

    private LanguageGapsTest() {}

    private static double[] numbers(String text) {
        return NUMBER.matcher(text).results().mapToDouble(m -> Double.parseDouble(m.group())).toArray();
    }

    private static void close(double[] got, double[] expected, String name) {
        Check.that(got.length == expected.length, name + " length");
        for (int i = 0; i < Math.min(got.length, expected.length); i++) {
            Check.that(Math.abs(got[i] - expected[i]) <= 1e-12 * Math.max(1, Math.abs(expected[i])), name + "[" + i + "]");
        }
    }

    private static double[][] points(double[] v) {
        double[][] out = new double[v.length][2];
        for (int i = 0; i < v.length; i++) {
            out[i][0] = v[i];
            out[i][1] = v[i];
        }
        return out;
    }

    private static void encloses(double[] got, double[] expected, String name) {
        Check.that(got.length == expected.length * 2, name + " length");
        for (int i = 0; i < expected.length; i++) {
            Check.that(got[2 * i] <= expected[i] + 1e-13 && got[2 * i + 1] >= expected[i] - 1e-13,
                    name + " encloses coefficient " + i);
        }
    }

    private static void rejects(ErrorKind kind, Runnable action, String name) {
        try {
            action.run();
            Check.that(false, name + " must reject");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == kind, name + " error kind: " + e.kind());
        }
    }

    /** Runs from RotationTest so the existing Java gate always includes these checks. */
    static void run() throws Exception {
        Map<String, String> rows = new HashMap<>();
        for (String line : Files.readAllLines(Check.repo("tests/data/plain_api.tsv"))) {
            String[] row = line.split("\t");
            rows.put(row[0].split(" ", 2)[0], row[1]);
        }
        close(Algebras.quaternionMul(A, B), numbers(rows.get("quaternion_mul")), "quaternion_mul replay");
        close(Algebras.rotationFromMatrix(Algebras.rotationToMatrix(ROT)), numbers(rows.get("rotation_from_matrix")), "matrix replay");
        close(Algebras.toAxisAngle(ROT), numbers(rows.get("to_axis_angle")), "axis replay");
        close(Algebras.fromRotationVector(ANGLES), numbers(rows.get("from_rotation_vector")), "from vector replay");
        close(Algebras.toRotationVector(ROT), numbers(rows.get("to_rotation_vector")), "to vector replay");
        close(Algebras.fromEuler(ANGLES, 0), numbers(rows.get("from_euler")), "from Euler replay");
        Algebras.EulerAngles euler = Algebras.toEuler(ROT, 0);
        close(euler.angles(), numbers(rows.get("to_euler")), "to Euler replay");
        Check.that(!euler.gimbal(), "Euler replay is not at gimbal lock");
        close(Algebras.meanRotation(new double[][] {{0.5, 0.5, 0.5, 0.5}, ROT}, new double[] {0.3, 0.7}),
                numbers(rows.get("mean_rotation")), "mean replay");

        BigInteger[] fraction = Algebras.ratioNew(BigInteger.valueOf(6), BigInteger.valueOf(-4));
        double[] expectedRatio = numbers(rows.get("fraction"));
        Check.that(fraction[0].equals(BigInteger.valueOf((long) expectedRatio[0]))
                && fraction[1].equals(BigInteger.valueOf((long) expectedRatio[1])), "ratio_new replay");
        Check.that(Algebras.bigRatioNormalize("-6/4").equals(fraction[0] + "/" + fraction[1]), "big ratio replay");
        String huge = "12345678901234567890123456789012345678901234567890";
        Check.that(Algebras.bigRatioNormalize(huge + "/" + huge).equals("1/1"), "big ratio exceeds i128");

        double[][] a = points(A);
        double[][] b = points(B);
        encloses(Algebras.conjInterval(Q, a), numbers(rows.get("cd_conj")), "conj replay");
        double[][] box = {{0.31, 0.37}, {-0.77, -0.71}, {1.13, 1.19}, {0.29, 0.31}};
        close(Algebras.intervalInverse(Q, box), numbers(rows.get("inverse_interval")), "inverse interval replay");
        double[] product = numbers(rows.get("cd_mul"));
        double[][][] pair = {a, b};
        int[] steps = {0, 1, -1};
        encloses(Algebras.evaluateInterval(Q, steps, pair), product, "evaluate replay");
        encloses(Algebras.productAllOrdersInterval(Q, pair), product, "all orders replay");
        double[] a8 = {0.31, -0.77, 1.13, 0.29, -0.61, 0.43, 0.97, -0.17};
        double[] b8 = {-0.53, 0.19, 0.83, -1.07, 0.41, 0.67, -0.23, 0.59};
        double[] c8 = {0.11, 0.37, -0.89, 0.71, 0.13, -0.47, 0.53, 0.07};
        encloses(Algebras.associatorInterval(new byte[] {-1, -1, -1}, points(a8), points(b8), points(c8)),
                numbers(rows.get("division_associator")), "associator replay");

        // Replay the product through each generated bracketing, with exact unit factors padding it.
        double[][] unit = points(new double[] {1, 0, 0, 0});
        double[][][] factors = {a, b, unit, unit};
        Check.that(Algebras.bracketingLength(4) == 7, "bracketing length");
        Check.that(Algebras.checkExpression(Algebras.leftBracketing(4), 4) == 2, "left stack depth");
        Check.that(Algebras.checkExpression(Algebras.rightBracketing(4), 4) == 4, "right stack depth");
        Check.that(Algebras.checkExpression(Algebras.balancedBracketing(4), 4) == 3, "balanced stack depth");
        for (int[] single : new int[][] {Algebras.leftBracketing(1), Algebras.rightBracketing(1), Algebras.balancedBracketing(1)}) {
            Check.that(Arrays.equals(single, new int[] {0}), "singleton bracketing");
            Check.that(!Algebras.nextBracketing(single), "singleton has no successor");
        }
        Check.that(Algebras.bracketingCount(1).equals(BigInteger.ONE), "singleton count");
        int[] word = Algebras.rightBracketing(4);
        Set<String> seen = new HashSet<>();
        do {
            Check.that(seen.add(Arrays.toString(word)), "unique bracketing");
            Check.that(Algebras.checkExpression(word, 4) > 0, "valid stack size");
            encloses(Algebras.evaluateInterval(Q, word, factors), product, "bracketing replay");
        } while (Algebras.nextBracketing(word));
        Check.that(BigInteger.valueOf(seen.size()).equals(Algebras.bracketingCount(4)), "Catalan count");
        Check.that(Arrays.equals(word, Algebras.leftBracketing(4)), "last bracketing is left-associated");
        int[] last = word.clone();
        Check.that(!Algebras.nextBracketing(word) && Arrays.equals(last, word), "last word unchanged");
        encloses(Algebras.evaluateInterval(Q, Algebras.balancedBracketing(4), factors), product, "balanced replay");
        encloses(Algebras.productAllOrdersInterval(Q, factors), product, "four-factor bound");
        Check.that(Algebras.bracketingCount(37).bitLength() == 64, "unsigned Catalan count preserved");

        String[] orders = {"xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz"};
        int replayed = 0;
        for (String line : Files.readAllLines(Check.repo("tests/fixtures/rotation.tsv"))) {
            String[] row = line.split("\t");
            if (row.length < 6 || !row[0].startsWith("from_euler_")) {
                continue;
            }
            int order = Arrays.asList(orders).indexOf(row[0].substring(11));
            double[] got = Algebras.fromEuler(ReplayTest.nums(row[1]), order);
            double[] expected = ReplayTest.nums(row[2]);
            double[] scale = ReplayTest.nums(row[4]);
            for (int i = 0; i < 4; i++) {
                Check.that(Math.abs(got[i] - expected[i]) <= Double.parseDouble(row[5]) * Math.ulp(1.0) * scale[i], row[0]);
            }
            Algebras.EulerAngles back = Algebras.toEuler(got, order);
            close(Algebras.rotationToMatrix(Algebras.fromEuler(back.angles(), order)), Algebras.rotationToMatrix(got), "Euler roundtrip");
            replayed++;
        }
        Check.that(replayed == 12, "all twelve Euler orders replayed");
        Check.that(Algebras.toEuler(Algebras.fromEuler(new double[] {0, Math.PI / 2, 0}, 0), 0).gimbal(), "gimbal flag retained");
        close(Algebras.fromRotationVector(new double[3]), new double[] {1, 0, 0, 0}, "zero rotation vector");
        close(Algebras.toRotationVector(new double[] {1, 0, 0, 0}), new double[3], "identity vector");
        rejects(ErrorKind.INVALID_INPUT, () -> Algebras.fromRotationVector(new double[] {Double.NaN, 0, 0}), "nonfinite rotation vector");
        rejects(ErrorKind.INVALID_INPUT, () -> Algebras.fromEuler(new double[] {0, Double.POSITIVE_INFINITY, 0}, 0), "nonfinite Euler angle");
        try {
            Algebras.evaluateInterval(Q, null, pair);
            Check.that(false, "null steps must reject before native call");
        } catch (NullPointerException expected) {
            Check.that(true, "null steps rejected");
        }
        errors(a, pair);
    }

    private static void errors(double[][] a, double[][][] pair) {
        ErrorKind invalid = ErrorKind.INVALID_INPUT;
        rejects(invalid, () -> Algebras.ratioNew(BigInteger.ONE, BigInteger.ZERO), "zero denominator");
        rejects(invalid, () -> Algebras.ratioNew(BigInteger.ONE.shiftLeft(127), BigInteger.ONE), "i128 range");
        rejects(invalid, () -> Algebras.bigRatioNormalize("1/0"), "big zero denominator");
        rejects(invalid, () -> Algebras.bigRatioNormalize("bad"), "big invalid text");
        rejects(invalid, () -> Algebras.bracketingLength(0), "zero length");
        rejects(ErrorKind.NO_VALUE, () -> Algebras.bracketingCount(0), "zero count");
        rejects(ErrorKind.NO_VALUE, () -> Algebras.bracketingCount(38), "Catalan overflow");
        rejects(invalid, () -> Algebras.leftBracketing(0), "left zero");
        rejects(invalid, () -> Algebras.rightBracketing(0), "right zero");
        rejects(invalid, () -> Algebras.balancedBracketing(0), "balanced zero");
        rejects(invalid, () -> Algebras.checkExpression(new int[] {-1}, 2), "stack underflow");
        rejects(invalid, () -> Algebras.checkExpression(new int[] {2}, 2), "input index");
        int[] bad = {0, -2};
        rejects(invalid, () -> Algebras.nextBracketing(bad), "bad bracketing");
        Check.that(Arrays.equals(bad, new int[] {0, -2}), "error leaves bracketing unchanged");
        rejects(ErrorKind.NO_VALUE, () -> Algebras.intervalInverse(Q, points(new double[4])), "zero inverse");
        rejects(invalid, () -> Algebras.conjInterval(Q, new double[][] {{0, 1}}), "short interval element");
        rejects(invalid, () -> Algebras.conjInterval(Q, new double[][] {{1, 0}, {0, 0}, {0, 0}, {0, 0}}), "reversed interval");
        rejects(invalid, () -> Algebras.associatorInterval(Q, a, a, new double[0][]), "short associator");
        rejects(invalid, () -> Algebras.evaluateInterval(Q, new int[] {-1}, pair), "invalid interval steps");
        rejects(invalid, () -> Algebras.evaluateInterval(Q, new int[] {0}, new double[][][] {{{1}}}), "invalid interval shape");
        rejects(invalid, () -> Algebras.productAllOrdersInterval(Q, new double[0][][]), "empty product");
        rejects(invalid, () -> Algebras.quaternionMul(new double[3], new double[4]), "short quaternion");
        rejects(invalid, () -> Algebras.rotationFromMatrix(new double[8]), "short matrix");
        rejects(invalid, () -> Algebras.rotationFromMatrix(new double[9]), "nonrotation matrix");
        rejects(invalid, () -> Algebras.toAxisAngle(new double[3]), "short axis quaternion");
        rejects(invalid, () -> Algebras.toAxisAngle(new double[4]), "zero quaternion");
        rejects(invalid, () -> Algebras.fromRotationVector(new double[2]), "short vector");
        rejects(invalid, () -> Algebras.toRotationVector(new double[4]), "zero vector quaternion");
        rejects(invalid, () -> Algebras.fromEuler(ANGLES, 12), "invalid Euler order");
        rejects(invalid, () -> Algebras.fromEuler(new double[2], 0), "short angles");
        rejects(invalid, () -> Algebras.toEuler(ROT, -1), "invalid inverse Euler order");
        rejects(invalid, () -> Algebras.toEuler(new double[3], 0), "short Euler quaternion");
        rejects(invalid, () -> Algebras.meanRotation(new double[][] {ROT}, new double[0]), "weight count");
        rejects(invalid, () -> Algebras.meanRotation(new double[][] {new double[3]}, new double[] {1}), "mean row length");
        rejects(invalid, () -> Algebras.meanRotation(new double[0][], new double[0]), "empty mean");
        rejects(invalid, () -> Algebras.meanRotation(new double[][] {ROT}, new double[] {-1}), "negative weight");
    }
}
