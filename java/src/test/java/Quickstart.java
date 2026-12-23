import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import java.util.Arrays;

/** The example of java/README.md. */
public final class Quickstart {
    private Quickstart() {}

    public static void main(String[] args) {
        byte[] complex = {-1};
        double[] product = Algebras.mul(complex, new double[] {1, 2}, new double[] {3, 4});
        System.out.println("(1 + 2i)(3 + 4i) = " + Arrays.toString(product));
        try {
            Algebras.inverse(complex, new double[] {0, 0});
        } catch (AlgebrasException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("message: " + e.getMessage());
        }
    }
}
