import com.ricemath.algebras.Algebras;
import java.lang.reflect.Method;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method, or an entry in the exception list and a reason in the README. */
public final class CoverageTest {
    /** Functions with no Java method. The README names each one with its reason. */
    private static final Set<String> EXCEPTIONS = Set.of("error_kind", "error_kind_name");

    /** Functions of ricemath_algebras_exact.h that the Java package must have: the test fails and names one that is missing. */
    private static final Set<String> EXACT_REQUIRED = Set.of("associator_interval", "balanced_bracketing", "big_ratio_normalize", "bracketing_count",
            "bracketing_length", "check_expression", "conj_interval", "evaluate_interval", "from_euler",
            "from_rotation_vector", "interval_inverse", "left_bracketing", "mean_rotation", "next_bracketing",
            "product_all_orders_interval", "quaternion_mul", "ratio_new", "right_bracketing",
            "rotation_from_matrix", "to_axis_angle", "to_euler", "to_rotation_vector",
            "ratio_inverse", "big_ratio_quotient", "interval_mul",
            "interval_norm", "rotate", "rotation_to_matrix", "from_axis_angle", "angle_between", "slerp",
            "split_octonion_mul", "octonion_table_product", "rotate_u", "compose_u", "inverse_rotation_u", "mul_u");

    private CoverageTest() {}

    static String camel(String c) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char ch : c.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return b.toString();
    }

    public static void main(String[] args) throws Exception {
        String header = Check.text("capi/include/ricemath_algebras.h") + Check.text("capi/include/ricemath_algebras_octonion.h");
        String numberForms = Check.text("capi/include/number_forms.inc");
        String readme = Check.text("java/README.md");
        Set<String> methods = new HashSet<>();
        for (Method m : Algebras.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        Matcher m = Pattern.compile("^(?:int32_t|const char \\*)\\s*rm_algebras_([a-z0-9_]+)\\(", Pattern.MULTILINE)
                .matcher(header);
        int found = 0;
        while (m.find()) {
            found++;
            String c = m.group(1);
            // The forms of this language come with its own task; preserve all existing name checks.
            if (numberForms.contains("rm_algebras_" + c + "(")) {
                continue;
            }
            String name = camel(c.replaceFirst("^(cd_|division_)", ""));
            if (EXCEPTIONS.contains(c)) {
                Check.that(!methods.contains(name), c + " is in the exception list but has a method");
                Check.that(readme.contains("rm_algebras_" + c), c + " has no reason in java/README.md");
            } else {
                Check.that(methods.contains(name), c + " has no Java method " + name);
            }
        }
        for (String c : EXACT_REQUIRED) {
            String name = camel(c.replaceFirst("^octonion_", ""));
            Check.that(methods.contains(name), c + " has no Java method " + name);
        }
        Check.that(found >= 50, "the header lists the functions (found " + found + ")");
        Check.finish("CoverageTest");
    }
}
