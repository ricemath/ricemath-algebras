import com.ricemath.algebras.Algebras;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Four threads call the methods at the same time and get the results of a single thread. */
public final class ThreadsTest {
    private ThreadsTest() {}

    public static void main(String[] args) throws Exception {
        byte[] octonions = {-1, -1, -1};
        double[] a = {1, 2, 3, 4, 5, 6, 7, 8};
        double[] b = {0.5, -1, 2, -0.25, 1, 0, 3, -2};
        double[] wantMul = Algebras.mul(octonions, a, b);
        double[] wantExp = Algebras.exp(octonions, new double[] {0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8});
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                for (int i = 0; i < 2000; i++) {
                    Check.that(Arrays.equals(Algebras.mul(octonions, a, b), wantMul), "mul in a thread");
                    Check.that(Arrays.equals(
                            Algebras.exp(octonions, new double[] {0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8}), wantExp),
                            "exp in a thread");
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        Check.finish("ThreadsTest");
    }
}
