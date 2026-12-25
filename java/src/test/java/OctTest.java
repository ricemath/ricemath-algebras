import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import java.nio.file.Files;
import java.util.List;

/** Tests the integral quaternions and octonions, the zero divisors and the octonion symmetries, and replays annihilator_angles.tsv. */
public final class OctTest {
    private OctTest() {}

    public static void main(String[] args) throws Exception {
        // Division with remainder of integral octonions: the remainder is smaller than the divisor.
        long[] a = {10, 4, 2, 6, 0, 0, 0, 0};
        long[] b = {4, 2, 0, 0, 0, 0, 0, 0};
        for (boolean right : new boolean[] {true, false}) {
            Algebras.DivRem d = right ? Algebras.octonionDivRemRight(1, a, b) : Algebras.octonionDivRemLeft(1, a, b);
            Check.that(Algebras.octonionNorm(1, d.remainder()) < Algebras.octonionNorm(1, b), "remainder is smaller");
            long[] back = right ? Algebras.integralOctonionMul(1, d.quotient(), b) : Algebras.integralOctonionMul(1, b, d.quotient());
            Check.that(Algebras.isIntegralOctonion(1, back), "product is integral");
        }
        Check.that(Algebras.isHurwitz(new long[] {1, 1, 1, 1}), "hurwitz");
        Check.that(!Algebras.isHurwitz(new long[] {1, 1, 1, 0}), "not hurwitz");
        Check.that(Algebras.hurwitzNorm(new long[] {1, 1, 1, 1}) == 1, "hurwitz norm");
        Check.that(Algebras.hurwitzCount(1) == 24, "hurwitz count");
        Check.that(Algebras.hurwitzForEach(1).length == 24, "hurwitz list");
        Check.that(Algebras.hurwitzUnit(0).length == 4, "hurwitz unit");
        Check.that(java.util.Arrays.equals(Algebras.hurwitzMul(new long[] {2, 0, 0, 0}, new long[] {0, 2, 0, 0}),
                new long[] {0, 2, 0, 0}), "hurwitz product");
        Check.that(Algebras.octonionCount(1) == Algebras.octonionForEach(1, 1).length, "octonion list");
        Check.that(Algebras.hurwitzNearest(new double[] {1, 0, 0, 0}).length == 4, "hurwitz nearest");
        Check.that(Algebras.octonionNearestExact(1, new long[] {1, 0, 0, 0, 0, 0, 0, 0}, new long[] {1, 1, 1, 1, 1, 1, 1, 1}).length == 8,
                "octonion nearest exact");
        try {
            Algebras.hurwitzMul(new long[] {1, 2, 3}, new long[] {2, 0, 0, 0});
            Check.that(false, "length error");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("a"), "length error " + e);
        }
        try {
            Algebras.hurwitzMul(new long[] {0, 0, 0, 1}, new long[] {2, 0, 0, 0});
            Check.that(false, "not integral");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "not integral " + e);
        }

        // Zero divisors of dimension 32.
        byte[] sig = {-1, -1, -1, -1, -1};
        long[] count = Algebras.twoTermZeroDivisorCount(5);
        Check.that(count[0] == 588 && count[1] == 294, "two-term count of dimension 32");
        Check.that(Algebras.twoTermZeroDivisorPlanes(5).length == 294, "planes");
        Check.that(Algebras.zeroDivisorWorkLen(5) == 1024, "work length");
        long[] v = new long[32];
        v[1] = 1;
        v[10] = 1;
        Check.that(Algebras.isZeroDivisorIn(sig, "left", v), "zero divisor of dimension 32");
        long[][] ann = Algebras.annihilatorIn(sig, "left", v);
        Check.that(ann.length > 0 && ann[0].length == 32, "annihilator rows");
        double[] vf = new double[32];
        vf[1] = 1;
        vf[10] = 1;
        Check.that(Algebras.isZeroDivisorFloatIn(sig, "left", vf).orElse(true), "float zero divisor");
        Check.that(Algebras.annihilatorFloatIn(sig, "left", vf).length == ann.length, "float annihilator");
        try {
            Algebras.isZeroDivisorIn(sig, "up", v);
            Check.that(false, "side error");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("side"), "side error " + e);
        }

        // Octonion symmetries.
        double[][] basis = Algebras.derivationBasis();
        Check.that(basis.length == 14, "derivation basis");
        for (double[] m : basis) {
            Check.that(Algebras.isDerivation(m), "basis is a derivation");
        }
        long[][] ibasis = Algebras.derivationBasisI64();
        Check.that(ibasis.length == 14 && Algebras.isDerivationI64(ibasis[0]), "exact derivation basis");
        Check.that(Algebras.derivationDefect(basis[0]) < 1e-12, "derivation defect");
        Algebras.ExpDerivation e0 = Algebras.expDerivation(new double[64]);
        Check.that(e0.defect() < 1e-12 && Math.abs(e0.matrix()[0] - 1) < 1e-12, "exp of zero");
        try {
            Algebras.isDerivation(new double[10]);
            Check.that(false, "matrix length");
        } catch (AlgebrasException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "matrix length " + e);
        }

        // Replay of annihilator_angles.tsv.
        int rows = 0;
        boolean first = true;
        for (String line : Files.readAllLines(Check.repo("tests/fixtures/annihilator_angles.tsv"))) {
            if (line.startsWith("#") || line.isEmpty()) {
                continue;
            }
            if (first) {
                first = false;
                continue;
            }
            String[] f = line.split("\t");
            double[] got = Algebras.annihilatorAngles(ReplayTest.nums(f[1]), ReplayTest.nums(f[2]));
            double[] want = ReplayTest.nums(f[3]);
            Check.that(got.length == 4 && want.length == 4, "angles length " + f[0]);
            for (int i = 0; i < 4; i++) {
                Check.that(Math.abs(got[i] - want[i]) <= 1e-9, "angle " + f[0] + "[" + i + "]");
            }
            rows++;
        }
        Check.that(rows > 100, "replay rows");
        System.out.println("oct replay: " + rows + " rows");
        Check.finish("OctTest");
    }
}
