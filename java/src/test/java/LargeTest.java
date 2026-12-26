import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import java.nio.file.Files;
import java.util.List;

/** Replays tests/fixtures/large.tsv for double and float, and tests invalid inputs. */
public final class LargeTest {
    private LargeTest() {}

    private static byte[] parseGammas(String s) {
        String[] parts = s.split(" ");
        byte[] g = new byte[parts.length];
        for (int i = 0; i < parts.length; i++) {
            g[i] = Byte.parseByte(parts[i]);
        }
        return g;
    }

    private static double[] parseF64(String s) {
        String[] parts = s.split(" ");
        double[] v = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            v[i] = Double.parseDouble(parts[i]);
        }
        return v;
    }

    private static float[] toF32(double[] v) {
        float[] r = new float[v.length];
        for (int i = 0; i < v.length; i++) {
            r[i] = (float) v[i];
        }
        return r;
    }

    private static ErrorKind kind(Runnable r) {
        try {
            r.run();
        } catch (AlgebrasException e) {
            return e.kind();
        }
        return null;
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Check.repo("tests/fixtures/large.tsv"));
        int rows = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            String fn = f[0];
            if (fn.equals("large_work_len")) {
                long n = 1L << Integer.parseInt(f[1]);
                long want = Long.parseLong(f[6]);
                Check.that(Algebras.largeWorkLen(n) == want, "large_work_len " + f[1]);
            } else {
                byte[] g = parseGammas(f[3]);
                switch (fn) {
                    case "large_fast_multiplication_count" ->
                            Check.that(Algebras.largeFastMultiplicationCount(g) == Long.parseLong(f[6]), fn);
                    case "large_multiplication_count" ->
                            Check.that(Algebras.largeMultiplicationCount(g) == Long.parseLong(f[6]), fn);
                    case "norm_large" -> {
                        double[] a = parseF64(f[4]);
                        double want = Double.parseDouble(f[6]);
                        Check.that(Math.abs(Algebras.normLarge(g, a) - want) <= 1e-9, fn);
                        Check.that(Math.abs(Algebras.normLarge(g, toF32(a)) - want) <= 1e-3, fn + " f32");
                    }
                    case "conj_large" -> {
                        double[] a = parseF64(f[4]);
                        double[] want = parseF64(f[6]);
                        double[] got = Algebras.conjLarge(g, a);
                        float[] got32 = Algebras.conjLarge(g, toF32(a));
                        for (int i = 0; i < want.length; i++) {
                            Check.that(Math.abs(got[i] - want[i]) <= 1e-9, fn);
                            Check.that(Math.abs(got32[i] - want[i]) <= 1e-3, fn + " f32");
                        }
                    }
                    case "mul_large", "mul_large_fast", "mul_large_direct" -> {
                        double[] a = parseF64(f[4]);
                        double[] b = parseF64(f[5]);
                        double[] want = parseF64(f[6]);
                        double[] got = fn.equals("mul_large") ? Algebras.mulLarge(g, a, b)
                                : fn.equals("mul_large_fast") ? Algebras.mulLargeFast(g, a, b)
                                : Algebras.mulLargeDirect(g, a, b);
                        float[] a32 = toF32(a);
                        float[] b32 = toF32(b);
                        float[] got32 = fn.equals("mul_large") ? Algebras.mulLarge(g, a32, b32)
                                : fn.equals("mul_large_fast") ? Algebras.mulLargeFast(g, a32, b32)
                                : Algebras.mulLargeDirect(g, a32, b32);
                        for (int i = 0; i < want.length; i++) {
                            Check.that(Math.abs(got[i] - want[i]) <= 1e-9, fn);
                            Check.that(Math.abs(got32[i] - want[i]) <= 1e-3, fn + " f32");
                        }
                    }
                    default -> throw new IllegalStateException("unknown function " + fn);
                }
            }
            rows++;
        }
        Check.that(rows == 162, "large replay rows: " + rows);
        Check.that(kind(() -> Algebras.mulLarge(new byte[] {0}, new double[] {1, 2}, new double[] {3, 4})) == ErrorKind.INVALID_INPUT, "mulLarge invalid gamma");
        Check.that(kind(() -> Algebras.largeMultiplicationCount(new byte[0])) == ErrorKind.INVALID_INPUT, "largeMultiplicationCount empty");
        Check.finish("LargeTest");
    }
}
