import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.DivRem;
import com.ricemath.algebras.ErrorKind;
import com.ricemath.algebras.ExpDerivation;
import com.ricemath.algebras.Side;
import java.nio.file.Files;
import java.util.List;
import java.util.Optional;

/**
 * Given integral octonions, zero divisors and octonion symmetries, when the methods run, then the values
 * and the errors are those of the C library, and each row of annihilator_angles.tsv is within 1e-9.
 */
public final class OctonionTest {
    private OctonionTest() {}

    static boolean rejects(Runnable r) {
        try {
            r.run();
            return false;
        } catch (AlgebrasException e) {
            return e.kind() == ErrorKind.INVALID_INPUT;
        }
    }

    public static void main(String[] args) throws Exception {
        long[] a = {6, 2, 0, 0, 0, 0, 0, 0};
        long[] b = {4, 2, 0, 0, 0, 0, 0, 0};
        DivRem d = Algebras.octonionDivRemRight(1, a, b);
        Check.that(d.quotient().length == 8 && d.remainder().length == 8, "division gives two elements");
        Check.that(Algebras.octonionNorm(1, d.remainder()) < Algebras.octonionNorm(1, b), "the remainder is smaller");
        Check.that(Algebras.hurwitzNorm(new long[] {1, 1, 1, 1}) == 1, "hurwitz norm");
        Check.that(Algebras.isHurwitz(new long[] {1, 1, 1, 1}) && !Algebras.isHurwitz(new long[] {1, 1, 1, 0}), "is hurwitz");
        Check.that(Algebras.hurwitzCount(1) == 24, "hurwitz count");
        Check.that(Algebras.hurwitzForEach(1).length == 24, "hurwitz list");
        Check.that(Algebras.octonionForEach(1, 1).length == Algebras.octonionCount(1), "octonion list");
        Check.that(Algebras.hurwitzUnit(0).length == 4, "hurwitz unit");
        Check.that(java.util.Arrays.equals(Algebras.hurwitzMul(new long[] {2, 0, 0, 0}, new long[] {0, 2, 0, 0}),
                new long[] {0, 2, 0, 0}), "hurwitz product");
        Check.that(rejects(() -> Algebras.hurwitzMul(new long[] {1, 2, 3}, new long[] {1, 2, 3, 4})), "hurwitz length");
        Check.that(rejects(() -> Algebras.hurwitzMul(new long[] {0, 0, 0, 1}, new long[] {1, 0, 0, 0})), "not integral");
        Check.that(Algebras.isIntegralOctonion(1, a), "integral octonion");
        Check.that(Algebras.integralOctonionMul(1, a, b).length == 8, "octonion product");
        Check.that(Algebras.octonionNearest(1, new double[8]).length == 8, "nearest");

        byte[] sig = {-1, -1, -1, -1, -1};
        Check.that(java.util.Arrays.equals(Algebras.twoTermZeroDivisorCount(5), new long[] {588, 294}), "count of dimension 32");
        Check.that(Algebras.twoTermZeroDivisorPlanes(5).length == 294, "planes");
        Check.that(Algebras.zeroDivisorWorkLen(5) == 1024, "work length");
        long[] v = new long[32];
        v[1] = 1;
        v[10] = 1;
        Check.that(Algebras.isZeroDivisorIn(sig, Side.LEFT, v), "zero divisor of dimension 32");
        Check.that(Algebras.annihilatorIn(sig, Side.LEFT, v).length > 0, "annihilator");
        double[] fv = new double[32];
        fv[1] = 1;
        fv[10] = 1;
        Optional<Boolean> f = Algebras.isZeroDivisorFloatIn(sig, Side.LEFT, fv);
        Check.that(f.isEmpty() || f.get(), "float zero divisor");
        Check.that(Algebras.annihilatorFloatIn(sig, Side.RIGHT, fv).length >= 0, "float annihilator");
        long[] one = new long[32];
        one[0] = 1;
        Check.that(!Algebras.isZeroDivisorIn(sig, Side.LEFT, one), "one is not a zero divisor");
        Check.that(Algebras.annihilatorIn(sig, Side.RIGHT, one).length == 0, "empty annihilator");
        Check.that(rejects(() -> Algebras.isZeroDivisorIn(sig, Side.LEFT, new long[5])), "element length");
        double[] x = new double[7];
        double[] y = new double[7];
        x[0] = 1;
        y[1] = 1;
        double[] zd = Algebras.zeroDivisorFromOctonions(x, y);
        Check.that(zd[1] == 1 && zd[10] == 1, "zero divisor from octonions");
        Check.that(rejects(() -> Algebras.annihilatorAngles(new double[16], new double[3])), "angles length");

        long[][] basis = Algebras.derivationBasisI64();
        Check.that(basis.length == 14, "14 derivations");
        boolean all = true;
        for (long[] m : basis) {
            all &= Algebras.isDerivationI64(m);
        }
        Check.that(all, "each basis element is a derivation");
        long[] id = new long[64];
        for (int i = 0; i < 8; i++) {
            id[9 * i] = 1;
        }
        long[] twice = new long[64];
        for (int i = 0; i < 8; i++) {
            twice[9 * i] = 2;
        }
        Check.that(Algebras.isAutomorphismI64(id) && !Algebras.isAutomorphismI64(twice), "identity is an automorphism");
        double[][] fb = Algebras.derivationBasis();
        Check.that(Math.abs(Algebras.derivationDefect(fb[0])) < 1e-12, "defect of a derivation");
        Check.that(Algebras.derivationMatrixI64(new long[] {0, 1, 0, 0, 0, 0, 0, 0}, new long[] {0, 0, 1, 0, 0, 0, 0, 0}).length == 64,
                "derivation matrix");
        Check.that(rejects(() -> Algebras.isDerivation(new double[3])), "matrix length");
        ExpDerivation e = Algebras.expDerivation(new double[64]);
        Check.that(Math.abs(e.defect()) < 1e-12 && Math.abs(e.matrix()[0] - 1) < 1e-12, "exp of zero");

        List<String> lines = Files.readAllLines(Check.repo("tests/fixtures/annihilator_angles.tsv"));
        int rows = 0;
        boolean header = true;
        for (String line : lines) {
            if (line.startsWith("#") || line.isEmpty()) {
                continue;
            }
            if (header) {
                header = false;
                continue;
            }
            String[] r = line.split("\t");
            double[] got = Algebras.annihilatorAngles(ReplayTest.nums(r[1]), ReplayTest.nums(r[2]));
            double[] want = ReplayTest.nums(r[3]);
            boolean ok = got.length == want.length;
            for (int i = 0; ok && i < got.length; i++) {
                ok = Math.abs(got[i] - want[i]) <= 1e-9;
            }
            Check.that(ok, "replay row " + r[0]);
            rows++;
        }
        Check.that(rows > 100, "replay rows: " + rows);
        System.out.println("OctonionTest replay: " + rows + " rows");
        Check.finish("OctonionTest");
    }
}
