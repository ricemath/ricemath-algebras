import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import com.ricemath.algebras.ErrorKind;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays the float fixtures of the repository (tests/fixtures/values.tsv) through the Java methods. */
public final class ReplayTest {
    private static final double EPS = 2.220446049250313e-16;

    private ReplayTest() {}

    static double num(String s) {
        return switch (s) {
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(s);
        };
    }

    static double[] nums(String s) {
        if (s.equals("-")) {
            return new double[0];
        }
        String[] p = s.split(";");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = num(p[i]);
        }
        return v;
    }

    static byte[] sig(String s) {
        String g = s.substring(s.indexOf(':') + 1);
        if (g.isEmpty()) {
            return new byte[0];
        }
        String[] p = g.split(",");
        byte[] v = new byte[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Byte.parseByte(p[i]);
        }
        return v;
    }

    static Method find(String name) {
        for (Method m : Algebras.class.getDeclaredMethods()) {
            if (m.getName().equals(name) && java.lang.reflect.Modifier.isPublic(m.getModifiers())) {
                return m;
            }
        }
        throw new IllegalStateException("no method " + name);
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Check.repo("tests/fixtures/values.tsv"));
        Map<String, Integer> rows = new HashMap<>();
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            String fn = f[0];
            String id = fn + "/" + f[1];
            Method m = find(CoverageTest.camel(fn));
            Object[] call = new Object[m.getParameterCount()];
            String[] given = f[3].split("\\|");
            int next = 0;
            for (int i = 0; i < call.length; i++) {
                Class<?> t = m.getParameterTypes()[i];
                if (t == byte[].class) {
                    call[i] = sig(f[2]);
                } else if (t == double[].class) {
                    call[i] = nums(given[next++]);
                } else {
                    call[i] = nums(given[next++])[0];
                }
            }
            rows.merge(fn, 1, Integer::sum);
            Object result = null;
            AlgebrasException thrown = null;
            try {
                result = m.invoke(null, call);
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof AlgebrasException a) {
                    thrown = a;
                } else {
                    throw e;
                }
            }
            if (!f[4].equals("-")) {
                String[] want = f[4].split(":");
                ErrorKind kind = want[0].equals("NoValue") ? ErrorKind.NO_VALUE : ErrorKind.INVALID_INPUT;
                Check.that(thrown != null && thrown.kind() == kind, id + ": expected " + f[4] + " got " + thrown);
                if (thrown != null && want.length > 1) {
                    Check.that(thrown.field().equals(want[1]), id + ": field " + thrown.field() + " not " + want[1]);
                }
                continue;
            }
            Check.that(thrown == null, id + ": unexpected " + thrown);
            if (thrown != null) {
                continue;
            }
            double[] got = result instanceof double[] d ? d
                    : new double[] {((Number) result).doubleValue()};
            double[] o = nums(f[5]);
            double[] scale = nums(f[6]);
            double k = Double.parseDouble(f[7]);
            Check.that(got.length == o.length, id + ": length " + got.length + " not " + o.length);
            for (int i = 0; i < Math.min(got.length, o.length); i++) {
                double bound = k * EPS * scale[i];
                Check.that(Math.abs(got[i] - o[i]) <= bound, id + "[" + i + "]: " + got[i] + " not " + o[i]);
            }
        }
        for (String fn : List.of("mul", "conj", "norm", "inverse", "exp", "ln", "powf", "dual_sin", "dual_powf",
                "split_polar", "split_quaternion_kind")) {
            Check.that(rows.getOrDefault(fn, 0) > 0, "the fixture has rows of " + fn);
        }
        System.out.println("replayed " + rows.values().stream().mapToInt(Integer::intValue).sum() + " rows");
        Check.finish("ReplayTest");
    }
}
