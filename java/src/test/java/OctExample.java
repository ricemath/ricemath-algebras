import com.ricemath.algebras.Algebras;
import java.util.Arrays;

/** The octonion examples of java/README.md. PageExampleTest checks that the page shows this output. */
public final class OctExample {
    private OctExample() {}

    public static void main(String[] args) {
        long[] a = {10, 4, 2, 6, 0, 0, 0, 0};
        long[] b = {4, 2, 0, 0, 0, 0, 0, 0};
        Algebras.DivRem d = Algebras.octonionDivRemRight(1, a, b);
        System.out.println("quotient " + Arrays.toString(d.quotient()));
        System.out.println("remainder " + Arrays.toString(d.remainder()));
        byte[] sig = {-1, -1, -1, -1, -1};
        long[] v = new long[32];
        v[1] = 1;
        v[10] = 1;
        System.out.println("zero divisor " + Algebras.isZeroDivisorIn(sig, "left", v));
        System.out.println("annihilator rows " + Algebras.annihilatorIn(sig, "left", v).length);
        System.out.println("two-term zero divisors " + Arrays.toString(Algebras.twoTermZeroDivisorCount(5)));
    }
}
