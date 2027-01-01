package com.ricemath.algebras;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Map;
import java.util.OptionalDouble;
import java.util.OptionalLong;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The functions of the library, as static methods over the C library {@code ricemath_algebras_capi}.
 *
 * <p>An algebra is given by its gamma values, a {@code byte[]} of at most 6 entries, each -1, 0 or 1.
 * An element of an algebra with n gamma values is a {@code double[]} of 2^n numbers. A method throws an
 * {@link AlgebrasException} when the library rejects an input. The methods keep no state, so more than
 * one thread may call them at the same time.
 *
 * <p>The library is found in this order: the file named by the system property
 * {@code ricemath.algebras.lib}, the file named by the environment variable
 * {@code RICEMATH_ALGEBRAS_LIB}, a library packed in the jar, the system library path.
 */
@SuppressWarnings("restricted") // the package calls the native library on purpose; the user enables native access
public final class Algebras {
    private static final String LIB = "ricemath_algebras_capi";
    private static final long DETAIL_SIZE = 208;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Algebras() {}

    // ---- loader ----

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = openLibrary();
        }
        return lookup;
    }

    private static SymbolLookup openLibrary() {
        String file = System.mapLibraryName(LIB);
        String prop = System.getProperty("ricemath.algebras.lib");
        String env = System.getenv("RICEMATH_ALGEBRAS_LIB");
        for (String path : new String[] {prop, env}) {
            if (path != null && !path.isEmpty()) {
                try {
                    return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
                } catch (IllegalArgumentException | UnsupportedOperationException e) {
                    // Try the next place.
                }
            }
        }
        String platform = platform();
        String entry = "/native/" + platform + "/" + file;
        try (InputStream in = Algebras.class.getResourceAsStream(entry)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-");
                Path tmp = dir.resolve(file);
                // Registered first, so that it is removed last at the end of the process.
                dir.toFile().deleteOnExit();
                tmp.toFile().deleteOnExit();
                Files.copy(in, tmp);
                return SymbolLookup.libraryLookup(tmp, Arena.global());
            }
        } catch (IOException | IllegalArgumentException e) {
            // Try the system path.
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError(
                    "cannot load the library " + file + " for the platform " + platform
                            + ": the jar holds no " + entry.substring(1) + "; set the system property ricemath.algebras.lib"
                            + " or the environment variable RICEMATH_ALGEBRAS_LIB to the path of " + file);
        }
    }

    /**
     * Names the platform as {@code <os>-<arch>}, for example {@code linux-x86_64}. The system property
     * {@code ricemath.algebras.platform} replaces the detected name.
     */
    private static String platform() {
        String forced = System.getProperty("ricemath.algebras.platform");
        if (forced != null && !forced.isEmpty()) {
            return forced;
        }
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos" : "linux";
        String archName = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("arm64") || arch.equals("aarch64") ? "aarch64" : arch;
        return osName + "-" + archName;
    }

    // ---- calls ----

    private static MethodHandle handle(String name, FunctionDescriptor fd) {
        return HANDLES.computeIfAbsent(name + fd, k -> {
            MemorySegment sym = lookup().find("rm_algebras_" + name).orElseThrow(
                    () -> new UnsatisfiedLinkError("the library has no function rm_algebras_" + name));
            return Linker.nativeLinker().downcallHandle(sym, fd);
        });
    }

    private static void call(String name, Arena arena, Object... args) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        Object[] all = Arrays.copyOf(args, args.length + 1);
        all[args.length] = detail;
        MemoryLayout[] layouts = new MemoryLayout[all.length];
        for (int i = 0; i < all.length; i++) {
            Object v = all[i];
            layouts[i] = v instanceof Long ? ValueLayout.JAVA_LONG
                    : v instanceof Integer ? ValueLayout.JAVA_INT
                    : v instanceof Double ? ValueLayout.JAVA_DOUBLE : ValueLayout.ADDRESS;
        }
        MethodHandle h = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        int code;
        try {
            code = (int) h.invokeWithArguments(all);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
        if (code != 0) {
            throw error(code, detail);
        }
    }

    private static AlgebrasException error(int code, MemorySegment d) {
        ErrorKind kind = switch (code & 255) {
            case 1 -> ErrorKind.INVALID_INPUT;
            case 2 -> ErrorKind.NO_VALUE;
            case 3 -> ErrorKind.NULL_POINTER;
            case 4 -> ErrorKind.PANIC;
            default -> ErrorKind.UNKNOWN_ERROR;
        };
        int set = d.get(ValueLayout.JAVA_INT, 4);
        long expected = d.get(ValueLayout.JAVA_LONG, 8);
        long found = d.get(ValueLayout.JAVA_LONG, 16);
        long index = d.get(ValueLayout.JAVA_LONG, 24);
        return new AlgebrasException(
                kind,
                (code >> 8) - 1,
                d.asSlice(48, 32).getString(0),
                d.asSlice(80, 128).getString(0),
                (set & 1) != 0 ? OptionalLong.of(expected) : OptionalLong.empty(),
                (set & 2) != 0 ? OptionalLong.of(found) : OptionalLong.empty(),
                (set & 4) != 0 ? OptionalLong.of(index) : OptionalLong.empty(),
                (set & 8) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 32)) : OptionalDouble.empty(),
                (set & 16) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 40)) : OptionalDouble.empty());
    }

    private static AlgebrasException invalid(String field, int position, String reason, long expected, long found) {
        return new AlgebrasException(ErrorKind.INVALID_INPUT, position, field, reason, OptionalLong.of(expected),
                OptionalLong.of(found), OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.empty());
    }

    private static MemorySegment vec(Arena arena, double[] v) {
        MemorySegment s = arena.allocate(Math.max(1L, v.length) * 8L, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }

    private static MemorySegment gammas(Arena arena, byte[] g) {
        MemorySegment s = arena.allocate(Math.max(1L, g.length), 1);
        MemorySegment.copy(g, 0, s, ValueLayout.JAVA_BYTE, 0, g.length);
        return s;
    }

    private static MemorySegment outBuf(Arena arena, long n) {
        return arena.allocate(Math.max(1L, n) * 8L, 8);
    }

    private static double[] read(MemorySegment s, int n) {
        return s.asSlice(0, n * 8L).toArray(ValueLayout.JAVA_DOUBLE);
    }

    private static int dim(byte[] sig) {
        return 1 << Math.min(sig.length, 7);
    }

    private static double[] element(String fn, byte[] sig, int outLen, Double p, double[]... vs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[2 + 2 * vs.length + (p == null ? 0 : 1) + 2];
            int k = 0;
            args[k++] = gammas(arena, sig);
            args[k++] = (long) sig.length;
            for (double[] v : vs) {
                args[k++] = vec(arena, v);
                args[k++] = (long) v.length;
            }
            if (p != null) {
                args[k++] = p;
            }
            MemorySegment out = outBuf(arena, outLen);
            args[k++] = out;
            args[k] = (long) outLen;
            call(fn, arena, args);
            return read(out, outLen);
        }
    }

    private static double[] dual(String fn, double[] x, Double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 2);
            if (p == null) {
                call(fn, arena, vec(arena, x), (long) x.length, out, 2L);
            } else {
                call(fn, arena, vec(arena, x), (long) x.length, p, out, 2L);
            }
            return read(out, 2);
        }
    }

    private static void length(String name, int position, double[] v, int n) {
        if (v.length != n) {
            throw invalid(name, position, "the length must be " + n, n, v.length);
        }
    }

    private static double[] fixed(String fn, int outLen, String[] names, int[] lens, double[]... vs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[vs.length + 1];
            for (int i = 0; i < vs.length; i++) {
                length(names[i], i, vs[i], lens[i]);
                args[i] = vec(arena, vs[i]);
            }
            MemorySegment out = outBuf(arena, outLen);
            args[vs.length] = out;
            call(fn, arena, args);
            return read(out, outLen);
        }
    }

    private static boolean property(String fn, byte[] sig, double[]... vs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[2 + 2 * vs.length + 1];
            int k = 0;
            args[k++] = gammas(arena, sig);
            args[k++] = (long) sig.length;
            for (double[] v : vs) {
                args[k++] = vec(arena, v);
                args[k++] = (long) v.length;
            }
            MemorySegment out = arena.allocate(4, 4);
            args[k] = out;
            call(fn, arena, args);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    // ---- hand-written functions ----

    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        MethodHandle h = handle("version", FunctionDescriptor.of(ValueLayout.ADDRESS));
        try {
            MemorySegment p = (MemorySegment) h.invokeExact();
            return p.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /**
     * Gives the sign and the index of the basis product {@code e_i e_j}.
     *
     * @param gammas the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param i the index of the first basis element
     * @param j the index of the second basis element
     * @return the sign and the index of the product
     * @throws AlgebrasException when the library rejects an input
     */
    public static BasisProduct basisProduct(byte[] gammas, long i, long j) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sign = arena.allocate(1, 1);
            MemorySegment index = arena.allocate(8, 8);
            call("basis_product", arena, gammas(arena, gammas), (long) gammas.length, i, j, sign, index);
            return new BasisProduct(sign.get(ValueLayout.JAVA_BYTE, 0), index.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Gives the norm of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element
     * @return the norm (unitless)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double norm(byte[] sig, double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("cd_norm", arena, gammas(arena, sig), (long) sig.length, vec(arena, a), (long) a.length, out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers
     * {@code [i, j, s, k, l, t]} (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return the pairs, each an array of 6 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static byte[][] twoTermZeroDivisors(byte[] sig) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment count = arena.allocate(8, 8);
            MemorySegment probe = arena.allocate(6, 1);
            call("two_term_zero_divisors", arena, gammas(arena, sig), (long) sig.length, probe, 0L, count);
            int n = (int) count.get(ValueLayout.JAVA_LONG, 0);
            MemorySegment out = arena.allocate(Math.max(1L, n) * 6L, 1);
            call("two_term_zero_divisors", arena, gammas(arena, sig), (long) sig.length, out, (long) n, count);
            byte[][] pairs = new byte[n][];
            for (int r = 0; r < n; r++) {
                pairs[r] = out.asSlice(r * 6L, 6).toArray(ValueLayout.JAVA_BYTE);
            }
            return pairs;
        }
    }

    /**
     * Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the first element
     * @param b the second element
     * @return true when the product of the pair is zero
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isZeroDivisorPair(byte[] sig, double[] a, double[] b) {
        return property("is_zero_divisor_pair", sig, a, b);
    }

    /**
     * Gives the kind of the split quaternion {@code q}.
     *
     * @param q the split quaternion, 4 numbers
     * @return the kind (unitless)
     * @throws AlgebrasException when the library rejects an input
     */
    public static int splitQuaternionKind(double[] q) {
        try (Arena arena = Arena.ofConfined()) {
            length("q", 0, q, 4);
            MemorySegment out = arena.allocate(1, 1);
            call("split_quaternion_kind", arena, vec(arena, q), out);
            return out.get(ValueLayout.JAVA_BYTE, 0);
        }
    }

    /**
     * Tests commutativity of the algebra.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isCommutative(byte[] sig) {
        return property("is_commutative", sig);
    }

    /**
     * Tests associativity of the algebra.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAssociative(byte[] sig) {
        return property("is_associative", sig);
    }

    /**
     * Tests alternativity of the algebra.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAlternative(byte[] sig) {
        return property("is_alternative", sig);
    }

    /**
     * Tests flexibility of the algebra.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isFlexible(byte[] sig) {
        return property("is_flexible", sig);
    }

    /**
     * Tests the composition property of the algebra.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isComposition(byte[] sig) {
        return property("is_composition", sig);
    }

    /**
     * The conjugate (unitless) of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the conjugate of a
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] conj(byte[] sig, double[] a) {
        return element("cd_conj", sig, dim(sig), null, a);
    }

    /**
     * The inverse (unitless) of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the inverse of a
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] inverse(byte[] sig, double[] a) {
        return element("division_inverse", sig, dim(sig), null, a);
    }

    /**
     * The element exponential (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the exponential
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] exp(byte[] sig, double[] a) {
        return element("exp", sig, dim(sig), null, a);
    }

    /**
     * The principal element logarithm (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the principal logarithm
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] ln(byte[] sig, double[] a) {
        return element("ln", sig, dim(sig), null, a);
    }

    /**
     * The element sine (radians).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the sine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] sin(byte[] sig, double[] a) {
        return element("sin", sig, dim(sig), null, a);
    }

    /**
     * The element cosine (radians).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the cosine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] cos(byte[] sig, double[] a) {
        return element("cos", sig, dim(sig), null, a);
    }

    /**
     * The element hyperbolic sine (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the hyperbolic sine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] sinh(byte[] sig, double[] a) {
        return element("sinh", sig, dim(sig), null, a);
    }

    /**
     * The element hyperbolic cosine (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the hyperbolic cosine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] cosh(byte[] sig, double[] a) {
        return element("cosh", sig, dim(sig), null, a);
    }

    /**
     * The row-major left multiplication matrix, in the units of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the matrix, row by row, 4^n numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] leftMulMatrix(byte[] sig, double[] a) {
        return element("left_mul_matrix", sig, dim(sig) * dim(sig), null, a);
    }

    /**
     * The row-major right multiplication matrix, in the units of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the matrix, row by row, 4^n numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] rightMulMatrix(byte[] sig, double[] a) {
        return element("right_mul_matrix", sig, dim(sig) * dim(sig), null, a);
    }

    /**
     * The product {@code a b} (unitless) of two elements.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the product a b
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] mul(byte[] sig, double[] a, double[] b) {
        return element("cd_mul", sig, dim(sig), null, a, b);
    }

    /**
     * The right quotient {@code a b^-1} (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the right quotient a b^-1
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] divRight(byte[] sig, double[] a, double[] b) {
        return element("division_div_right", sig, dim(sig), null, a, b);
    }

    /**
     * The left quotient {@code b^-1 a} (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the left quotient b^-1 a
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] divLeft(byte[] sig, double[] a, double[] b) {
        return element("division_div_left", sig, dim(sig), null, a, b);
    }

    /**
     * The commutator {@code a b - b a} (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the commutator a b - b a
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] commutator(byte[] sig, double[] a, double[] b) {
        return element("division_commutator", sig, dim(sig), null, a, b);
    }

    /**
     * The associator {@code (a b) c - a (b c)} (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @param c an element, 2^n numbers
     * @return the associator (a b) c - a (b c)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] associator(byte[] sig, double[] a, double[] b, double[] c) {
        return element("division_associator", sig, dim(sig), null, a, b, c);
    }

    /**
     * The left Moufang defect (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the left Moufang defect
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] moufangLeft(byte[] sig, double[] x, double[] y, double[] z) {
        return element("division_moufang_left", sig, dim(sig), null, x, y, z);
    }

    /**
     * The right Moufang defect (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the right Moufang defect
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] moufangRight(byte[] sig, double[] x, double[] y, double[] z) {
        return element("division_moufang_right", sig, dim(sig), null, x, y, z);
    }

    /**
     * The middle Moufang defect (unitless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the middle Moufang defect
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] moufangMiddle(byte[] sig, double[] x, double[] y, double[] z) {
        return element("division_moufang_middle", sig, dim(sig), null, x, y, z);
    }

    /**
     * The real element power (dimensionless).
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param p the real power
     * @return a to the real power p
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] powf(byte[] sig, double[] a, double p) {
        return element("powf", sig, dim(sig), p, a);
    }

    /**
     * The dual sine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the sine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualSin(double[] x) {
        return dual("dual_sin", x, null);
    }

    /**
     * The dual cosine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the cosine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualCos(double[] x) {
        return dual("dual_cos", x, null);
    }

    /**
     * The dual tangent: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the tangent: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualTan(double[] x) {
        return dual("dual_tan", x, null);
    }

    /**
     * The dual hyperbolic sine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic sine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualSinh(double[] x) {
        return dual("dual_sinh", x, null);
    }

    /**
     * The dual hyperbolic cosine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic cosine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualCosh(double[] x) {
        return dual("dual_cosh", x, null);
    }

    /**
     * The dual hyperbolic tangent: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic tangent: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualTanh(double[] x) {
        return dual("dual_tanh", x, null);
    }

    /**
     * The dual arc tangent: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc tangent: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAtan(double[] x) {
        return dual("dual_atan", x, null);
    }

    /**
     * The dual square root: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the square root: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualSqrt(double[] x) {
        return dual("dual_sqrt", x, null);
    }

    /**
     * The dual arc sine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc sine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAsin(double[] x) {
        return dual("dual_asin", x, null);
    }

    /**
     * The dual arc cosine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc cosine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAcos(double[] x) {
        return dual("dual_acos", x, null);
    }

    /**
     * The dual inverse hyperbolic sine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic sine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAsinh(double[] x) {
        return dual("dual_asinh", x, null);
    }

    /**
     * The dual inverse hyperbolic cosine: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic cosine: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAcosh(double[] x) {
        return dual("dual_acosh", x, null);
    }

    /**
     * The dual inverse hyperbolic tangent: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic tangent: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualAtanh(double[] x) {
        return dual("dual_atanh", x, null);
    }

    /**
     * The dual {@code exp(x) - 1}: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return exp(x) - 1: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualExpM1(double[] x) {
        return dual("dual_exp_m1", x, null);
    }

    /**
     * The dual {@code ln(1 + x)}: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @return ln(1 + x): the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualLn1p(double[] x) {
        return dual("dual_ln_1p", x, null);
    }

    /**
     * The dual power: the value and its seeded derivative.
     *
     * @param x the value and its seeded derivative, 2 numbers
     * @param p the real power
     * @return x to the real power p: the value and its derivative
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] dualPowf(double[] x, double p) {
        return dual("dual_powf", x, p);
    }

    /**
     * The seven-dimensional cross product.
     *
     * @param u 7 numbers
     * @param v 7 numbers
     * @return the cross product, 7 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] cross7(double[] u, double[] v) {
        return fixed("cross7", 7, new String[] {"u", "v"}, new int[] {7, 7}, u, v);
    }

    /**
     * The hyperbolic polar form {@code [rho, phi]} (unitless) of {@code z}.
     *
     * @param z 2 numbers
     * @return the polar form [rho, phi]
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitPolar(double[] z) {
        return fixed("split_polar", 2, new String[] {"z"}, new int[] {2}, z);
    }

    /**
     * The null-basis coordinates (unitless) of {@code z}.
     *
     * @param z 2 numbers
     * @return the null-basis coordinates
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] toNullBasis(double[] z) {
        return fixed("to_null_basis", 2, new String[] {"z"}, new int[] {2}, z);
    }

    /**
     * The split-complex number (unitless) of null-basis coordinates {@code p}.
     *
     * @param p 2 numbers
     * @return the split-complex number
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] fromNullBasis(double[] p) {
        return fixed("from_null_basis", 2, new String[] {"p"}, new int[] {2}, p);
    }

    /**
     * The split-complex square root (unitless) of {@code z}.
     *
     * @param z 2 numbers
     * @return the square root
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitSqrt(double[] z) {
        return fixed("split_sqrt", 2, new String[] {"z"}, new int[] {2}, z);
    }

    /**
     * The split-complex sine (radians) of {@code z}.
     *
     * @param z 2 numbers
     * @return the sine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitSin(double[] z) {
        return fixed("split_sin", 2, new String[] {"z"}, new int[] {2}, z);
    }

    /**
     * The split-complex cosine (radians) of {@code z}.
     *
     * @param z 2 numbers
     * @return the cosine
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitCos(double[] z) {
        return fixed("split_cos", 2, new String[] {"z"}, new int[] {2}, z);
    }

    /**
     * The matrix entries (row-major, unitless) of the split quaternion {@code q}.
     *
     * @param q 4 numbers
     * @return the 4 matrix entries, row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitQuaternionToMatrix(double[] q) {
        return fixed("split_quaternion_to_matrix", 4, new String[] {"q"}, new int[] {4}, q);
    }

    /**
     * The split quaternion (unitless) of the matrix entries {@code m} (row-major).
     *
     * @param m 4 numbers
     * @return the split quaternion, 4 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitQuaternionFromMatrix(double[] m) {
        return fixed("split_quaternion_from_matrix", 4, new String[] {"m"}, new int[] {4}, m);
    }

    /**
     * The split-complex number (unitless) of the polar form {@code rho} and {@code phi}.
     *
     * @param rho the radius
     * @param phi the hyperbolic angle
     * @return the split-complex number, 2 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitFromPolar(double rho, double phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 2);
            call("split_from_polar", arena, rho, phi, out);
            return read(out, 2);
        }
    }

    // ---- integral quaternions and octonions, zero divisors to dimension 64, octonion symmetries ----

    /**
     * The quotient and the remainder of a division with remainder of integral elements.
     *
     * @param quotient the quotient, in doubled coordinates
     * @param remainder the remainder, in doubled coordinates
     */
    public record DivRem(long[] quotient, long[] remainder) {}

    /**
     * The exponential of a derivation matrix and its defect.
     *
     * @param matrix the matrix of 8 by 8, 64 numbers row by row
     * @param defect how far the matrix is from an automorphism
     */
    public record ExpDerivation(double[] matrix, double defect) {}

    private static MemorySegment ints(Arena arena, String name, int position, long[] v, int n) {
        if (v.length != n) {
            throw invalid(name, position, "the length must be " + n, n, v.length);
        }
        MemorySegment s = arena.allocate(Math.max(1L, v.length) * 8L, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_LONG, 0, v.length);
        return s;
    }

    private static MemorySegment vecChecked(Arena arena, String name, int position, double[] v, int n) {
        length(name, position, v, n);
        return vec(arena, v);
    }

    private static long[] readInts(MemorySegment s, int n) {
        return s.asSlice(0, n * 8L).toArray(ValueLayout.JAVA_LONG);
    }

    private static int zdDim(byte[] sig) {
        if (sig.length > 6) {
            throw invalid("sig", 0, "at most 6 gamma values", 6, sig.length);
        }
        return 1 << sig.length;
    }

    private static int sideCode(String side) {
        if ("left".equals(side)) {
            return 0;
        }
        if ("right".equals(side)) {
            return 1;
        }
        throw new AlgebrasException(ErrorKind.INVALID_INPUT, 1, "side", "side must be \"left\" or \"right\"",
                OptionalLong.empty(), OptionalLong.empty(), OptionalLong.empty(), OptionalDouble.empty(),
                OptionalDouble.empty());
    }

    /** Collects the elements that the library gives to a callback. */
    private static final class Collector {
        private final java.util.List<long[]> rows = new java.util.ArrayList<>();
        private final int dim;

        Collector(int dim) {
            this.dim = dim;
        }

        @SuppressWarnings("unused") // called by the native library through the upcall stub
        void accept(MemorySegment element, MemorySegment ctx) {
            rows.add(element.reinterpret(dim * 8L).toArray(ValueLayout.JAVA_LONG));
        }
    }

    private static long[][] collect(String fn, int dim, Object... args) {
        Collector c = new Collector(dim);
        try (Arena arena = Arena.ofConfined()) {
            MethodHandle h = java.lang.invoke.MethodHandles.lookup().findVirtual(Collector.class, "accept",
                    java.lang.invoke.MethodType.methodType(void.class, MemorySegment.class, MemorySegment.class)).bindTo(c);
            MemorySegment stub = Linker.nativeLinker().upcallStub(h,
                    FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.ADDRESS), arena);
            Object[] all = Arrays.copyOf(args, args.length + 2);
            all[args.length] = stub;
            all[args.length + 1] = arena.allocate(8, 8); // the library rejects a null context
            call(fn, arena, all);
        } catch (NoSuchMethodException | IllegalAccessException e) {
            throw new IllegalStateException(e);
        }
        return c.rows.toArray(new long[0][]);
    }

    /**
     * Tests whether the element is a Hurwitz quaternion.
     *
     * @param x the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isHurwitz(long[] x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_hurwitz", arena, ints(arena, "x", 0, x, 4), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Multiplies two Hurwitz quaternions.
     *
     * @param a the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the product, in the same form
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzMul(long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            call("hurwitz_mul", arena, ints(arena, "a", 0, a, 4), ints(arena, "b", 1, b, 4), out);
            return readInts(out, 4);
        }
    }

    /**
     * Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.
     *
     * @param a the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the norm
     * @throws AlgebrasException when the library rejects an input
     */
    public static long hurwitzNorm(long[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("hurwitz_norm", arena, ints(arena, "a", 0, a, 4), out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Counts the Hurwitz quaternions of norm n.
     *
     * @param n the norm, a whole number from 0
     * @return the number of elements
     * @throws AlgebrasException when the library rejects an input
     */
    public static long hurwitzCount(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("hurwitz_count", arena, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.
     *
     * @param n the norm, a whole number from 0
     * @return the elements, each in the same form
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] hurwitzForEach(long n) {
        return collect("hurwitz_for_each", 4, n);
    }

    /**
     * Gives a Hurwitz quaternion of norm 1 by its index.
     *
     * @param index the index of the unit, from 0
     * @return the unit
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzUnit(int index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            call("hurwitz_unit", arena, (long) index, out);
            return readInts(out, 4);
        }
    }

    /**
     * Gives the Hurwitz quaternion nearest to a point.
     *
     * @param p the point: 4 real coordinates (not doubled)
     * @return the nearest element
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzNearest(double[] p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            call("hurwitz_nearest", arena, vecChecked(arena, "p", 0, p, 4), out);
            return readInts(out, 4);
        }
    }

    /**
     * Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.
     *
     * @param num the 4 numerators
     * @param den the 4 denominators, each above 0
     * @return the nearest element
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzNearestExact(long[] num, long[] den) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            call("hurwitz_nearest_exact", arena, ints(arena, "num", 0, num, 4), ints(arena, "den", 1, den, 4), out);
            return readInts(out, 4);
        }
    }

    /**
     * Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.
     *
     * @param a the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem hurwitzDivRemRight(long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment q = arena.allocate(32, 8);
            MemorySegment r = arena.allocate(32, 8);
            call("hurwitz_div_rem_right", arena, ints(arena, "a", 0, a, 4), ints(arena, "b", 1, b, 4), q, r);
            return new DivRem(readInts(q, 4), readInts(r, 4));
        }
    }

    /**
     * Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.
     *
     * @param a the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem hurwitzDivRemLeft(long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment q = arena.allocate(32, 8);
            MemorySegment r = arena.allocate(32, 8);
            call("hurwitz_div_rem_left", arena, ints(arena, "a", 0, a, 4), ints(arena, "b", 1, b, 4), q, r);
            return new DivRem(readInts(q, 4), readInts(r, 4));
        }
    }

    /**
     * Tests whether the element is a integral octonion.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param x the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isIntegralOctonion(int order, long[] x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_integral_octonion", arena, (long) order, ints(arena, "x", 1, x, 8), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Multiplies two integral octonions.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the product, in the same form
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] integralOctonionMul(int order, long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(64, 8);
            call("integral_octonion_mul", arena, (long) order, ints(arena, "a", 1, a, 8), ints(arena, "b", 2, b, 8), out);
            return readInts(out, 8);
        }
    }

    /**
     * Gives the norm of a integral octonion, as the library defines it for doubled coordinates.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the norm
     * @throws AlgebrasException when the library rejects an input
     */
    public static long octonionNorm(int order, long[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("octonion_norm", arena, (long) order, ints(arena, "a", 1, a, 8), out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Counts the integral octonions of norm n.
     *
     * @param n the norm, a whole number from 0
     * @return the number of elements
     * @throws AlgebrasException when the library rejects an input
     */
    public static long octonionCount(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("octonion_count", arena, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Lists the integral octonions of norm n. The list is held in memory: the library bounds n.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param n the norm, a whole number from 0
     * @return the elements, each in the same form
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] octonionForEach(int order, long n) {
        return collect("octonion_for_each", 8, (long) order, n);
    }

    /**
     * Gives a integral octonion of norm 1 by its index.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param index the index of the unit, from 0
     * @return the unit
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionUnit(int order, int index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(64, 8);
            call("octonion_unit", arena, (long) order, (long) index, out);
            return readInts(out, 8);
        }
    }

    /**
     * Gives the integral octonion nearest to a point.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param p the point: 8 real coordinates (not doubled)
     * @return the nearest element
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionNearest(int order, double[] p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(64, 8);
            call("octonion_nearest", arena, (long) order, vecChecked(arena, "p", 1, p, 8), out);
            return readInts(out, 8);
        }
    }

    /**
     * Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param num the 8 numerators
     * @param den the 8 denominators, each above 0
     * @return the nearest element
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionNearestExact(int order, long[] num, long[] den) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(64, 8);
            call("octonion_nearest_exact", arena, (long) order, ints(arena, "num", 1, num, 8), ints(arena, "den", 2, den, 8), out);
            return readInts(out, 8);
        }
    }

    /**
     * Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem octonionDivRemRight(int order, long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment q = arena.allocate(64, 8);
            MemorySegment r = arena.allocate(64, 8);
            call("octonion_div_rem_right", arena, (long) order, ints(arena, "a", 1, a, 8), ints(arena, "b", 2, b, 8), q, r);
            return new DivRem(readInts(q, 8), readInts(r, 8));
        }
    }

    /**
     * Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.
     *
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem octonionDivRemLeft(int order, long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment q = arena.allocate(64, 8);
            MemorySegment r = arena.allocate(64, 8);
            call("octonion_div_rem_left", arena, (long) order, ints(arena, "a", 1, a, 8), ints(arena, "b", 2, b, 8), q, r);
            return new DivRem(readInts(q, 8), readInts(r, 8));
        }
    }

    /**
     * Gives the size of the work array that the zero-divisor tests need.
     *
     * @param levels the number of gamma values, at most 6
     * @return the number of entries
     * @throws AlgebrasException when the library rejects an input
     */
    public static long zeroDivisorWorkLen(int levels) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("zero_divisor_work_len", arena, (long) levels, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Tests whether the element is a zero divisor.
     *
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side0 the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)
     * @return true when it is a zero divisor
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isZeroDivisorIn(byte[] sig, String side0, long[] v) {
        int dim = zdDim(sig);
        int side = sideCode(side0);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment work = arena.allocate((zeroDivisorWorkLen(sig.length) + 1) * 8L, 8);
            MemorySegment out = arena.allocate(4, 4);
            call("is_zero_divisor_in", arena, gammas(arena, sig), (long) sig.length, side, ints(arena, "v", 2, v, dim), (long) dim, work, work.byteSize() / 8 - 1, out);
            int f = out.get(ValueLayout.JAVA_INT, 0);
            return f != 0;
        }
    }

    /**
     * Tests whether the element is a zero divisor, with a float test that may not decide.
     *
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side0 the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values
     * @return true or false, or empty when the float test cannot decide
     * @throws AlgebrasException when the library rejects an input
     */
    public static java.util.Optional<Boolean> isZeroDivisorFloatIn(byte[] sig, String side0, double[] v) {
        int dim = zdDim(sig);
        int side = sideCode(side0);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment work = arena.allocate((zeroDivisorWorkLen(sig.length) + 1) * 8L, 8);
            MemorySegment out = arena.allocate(4, 4);
            call("is_zero_divisor_float_in", arena, gammas(arena, sig), (long) sig.length, side, vecChecked(arena, "v", 2, v, dim), (long) dim, work, work.byteSize() / 8 - 1, out);
            int f = out.get(ValueLayout.JAVA_INT, 0);
            return f == 2 ? java.util.Optional.empty() : java.util.Optional.of(f == 1);
        }
    }

    /**
     * Gives a basis of the annihilator of the element.
     *
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side0 the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)
     * @return the basis vectors of the annihilator, one per row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] annihilatorIn(byte[] sig, String side0, long[] v) {
        int dim = zdDim(sig);
        int side = sideCode(side0);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment work = arena.allocate((zeroDivisorWorkLen(sig.length) + 1) * 8L, 8);
            MemorySegment out = arena.allocate((long) dim * dim * 8L + 8L, 8);
            MemorySegment count = arena.allocate(8, 8);
            call("annihilator_in", arena, gammas(arena, sig), (long) sig.length, side, ints(arena, "v", 2, v, dim), (long) dim, work, work.byteSize() / 8 - 1, out, (long) dim * dim, count);
            int rows = (int) count.get(ValueLayout.JAVA_LONG, 0);
            long[][] r = new long[rows][dim];
            for (int i = 0; i < rows; i++) {
                r[i] = out.asSlice(i * dim * 8L, dim * 8L).toArray(ValueLayout.JAVA_LONG);
            }
            return r;
        }
    }

    /**
     * Gives a basis of the annihilator of the element.
     *
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side0 the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values
     * @return the basis vectors of the annihilator, one per row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] annihilatorFloatIn(byte[] sig, String side0, double[] v) {
        int dim = zdDim(sig);
        int side = sideCode(side0);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment work = arena.allocate((zeroDivisorWorkLen(sig.length) + 1) * 8L, 8);
            MemorySegment out = arena.allocate((long) dim * dim * 8L + 8L, 8);
            MemorySegment count = arena.allocate(8, 8);
            call("annihilator_float_in", arena, gammas(arena, sig), (long) sig.length, side, vecChecked(arena, "v", 2, v, dim), (long) dim, work, work.byteSize() / 8 - 1, out, (long) dim * dim, count);
            int rows = (int) count.get(ValueLayout.JAVA_LONG, 0);
            double[][] r = new double[rows][dim];
            for (int i = 0; i < rows; i++) {
                r[i] = out.asSlice(i * dim * 8L, dim * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            }
            return r;
        }
    }

    /**
     * Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.
     *
     * @param levels the number of doublings, at most 6
     * @return the number of elements and the number of planes, in this order
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] twoTermZeroDivisorCount(int levels) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment e = arena.allocate(8, 8);
            MemorySegment p = arena.allocate(8, 8);
            call("two_term_zero_divisor_count", arena, (long) levels, e, p);
            return new long[] {e.get(ValueLayout.JAVA_LONG, 0), p.get(ValueLayout.JAVA_LONG, 0)};
        }
    }

    /**
     * Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.
     *
     * @param levels the number of doublings, at most 6
     * @return the planes, each a pair of basis indices
     * @throws AlgebrasException when the library rejects an input
     */
    public static int[][] twoTermZeroDivisorPlanes(int levels) {
        long planes = twoTermZeroDivisorCount(levels)[1];
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(2 * planes + 8, 1);
            MemorySegment total = arena.allocate(8, 8);
            call("two_term_zero_divisor_planes", arena, (long) levels, out, planes, total);
            int[][] r = new int[(int) planes][2];
            for (int i = 0; i < planes; i++) {
                r[i][0] = out.get(ValueLayout.JAVA_BYTE, 2L * i) & 255;
                r[i][1] = out.get(ValueLayout.JAVA_BYTE, 2L * i + 1) & 255;
            }
            return r;
        }
    }

    /**
     * Gives the four angles of the annihilators of two zero divisors of dimension 16.
     *
     * @param v the first zero divisor: 16 numbers
     * @param u the second zero divisor: 16 numbers
     * @return the four angles, in radians
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] annihilatorAngles(double[] v, double[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            call("annihilator_angles", arena, vec(arena, v), (long) v.length, vec(arena, u), (long) u.length, out, 4L);
            return read(out, 4);
        }
    }

    /**
     * Builds the zero divisor of dimension 16 from two octonions.
     *
     * @param a the first octonion: 8 numbers
     * @param b the second octonion: 8 numbers
     * @return the zero divisor: 16 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] zeroDivisorFromOctonions(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(128, 8);
            call("zero_divisor_from_octonions", arena, vec(arena, a), (long) a.length, vec(arena, b), (long) b.length, out, 16L);
            return read(out, 16);
        }
    }

    /**
     * Gives the derivation matrix of an octonion pair. The float form.
     *
     * @param a the first octonion: 8 real numbers
     * @param b the second octonion: 8 real numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] derivationMatrix(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            call("derivation_matrix", arena, vecChecked(arena, "a", 0, a, 8), vecChecked(arena, "b", 1, b, 8), out);
            return read(out, 64);
        }
    }

    /**
     * Tests whether a matrix is a derivation of the octonions. The float form.
     *
     * @param m the matrix of 8 by 8: 64 real numbers row by row
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isDerivation(double[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_derivation", arena, vecChecked(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Tests whether a matrix is a automorphism of the octonions. The float form.
     *
     * @param m the matrix of 8 by 8: 64 real numbers row by row
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAutomorphism(double[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_automorphism", arena, vecChecked(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives the 14 derivation matrices that span the derivation algebra. The float form.
     *
     * @return 14 matrices, each 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] derivationBasis() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(896 * 8L, 8);
            call("derivation_basis", arena, out);
            double[][] r = new double[14][];
            for (int i = 0; i < 14; i++) {
                r[i] = out.asSlice(i * 512L, 512L).toArray(ValueLayout.JAVA_DOUBLE);
            }
            return r;
        }
    }

    /**
     * Gives the automorphism matrix of a triple of octonions. The float form.
     *
     * @param u the triple: 24 real numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] automorphismFromTriple(double[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            call("automorphism_from_triple", arena, vecChecked(arena, "u", 0, u, 24), out);
            return read(out, 64);
        }
    }

    /**
     * Gives the three triality matrices of a triple of octonions. The float form.
     *
     * @param u the triple: 24 real numbers
     * @return 3 matrices, each 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] trialityMatrices(double[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192 * 8L, 8);
            call("triality_matrices", arena, vecChecked(arena, "u", 0, u, 24), out);
            double[][] r = new double[3][];
            for (int i = 0; i < 3; i++) {
                r[i] = out.asSlice(i * 512L, 512L).toArray(ValueLayout.JAVA_DOUBLE);
            }
            return r;
        }
    }

    /**
     * Tests the triality identity for a triple and two octonions. The float form.
     *
     * @param u the triple: 24 real numbers
     * @param x the first octonion: 8 real numbers
     * @param y the second octonion: 8 real numbers
     * @return true when the identity holds
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean trialityIdentityHolds(double[] u, double[] x, double[] y) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("triality_identity_holds", arena, vecChecked(arena, "u", 0, u, 24), vecChecked(arena, "x", 1, x, 8), vecChecked(arena, "y", 2, y, 8), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.
     *
     * @param a the first octonion: 8 whole numbers
     * @param b the second octonion: 8 whole numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] derivationMatrixI64(long[] a, long[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            call("derivation_matrix_i64", arena, ints(arena, "a", 0, a, 8), ints(arena, "b", 1, b, 8), out);
            return readInts(out, 64);
        }
    }

    /**
     * Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.
     *
     * @param m the matrix of 8 by 8: 64 whole numbers row by row
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isDerivationI64(long[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_derivation_i64", arena, ints(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.
     *
     * @param m the matrix of 8 by 8: 64 whole numbers row by row
     * @return true when it is
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAutomorphismI64(long[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("is_automorphism_i64", arena, ints(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.
     *
     * @return 14 matrices, each 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] derivationBasisI64() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(896 * 8L, 8);
            call("derivation_basis_i64", arena, out);
            long[][] r = new long[14][];
            for (int i = 0; i < 14; i++) {
                r[i] = out.asSlice(i * 512L, 512L).toArray(ValueLayout.JAVA_LONG);
            }
            return r;
        }
    }

    /**
     * Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.
     *
     * @param u the triple: 24 whole numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] automorphismFromTripleI64(long[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            call("automorphism_from_triple_i64", arena, ints(arena, "u", 0, u, 24), out);
            return readInts(out, 64);
        }
    }

    /**
     * Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.
     *
     * @param u the triple: 24 whole numbers
     * @return 3 matrices, each 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] trialityMatricesI64(long[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192 * 8L, 8);
            call("triality_matrices_i64", arena, ints(arena, "u", 0, u, 24), out);
            long[][] r = new long[3][];
            for (int i = 0; i < 3; i++) {
                r[i] = out.asSlice(i * 512L, 512L).toArray(ValueLayout.JAVA_LONG);
            }
            return r;
        }
    }

    /**
     * Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.
     *
     * @param u the triple: 24 whole numbers
     * @param x the first octonion: 8 whole numbers
     * @param y the second octonion: 8 whole numbers
     * @return true when the identity holds
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean trialityIdentityHoldsI64(long[] u, long[] x, long[] y) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("triality_identity_holds_i64", arena, ints(arena, "u", 0, u, 24), ints(arena, "x", 1, x, 8), ints(arena, "y", 2, y, 8), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives how far a matrix is from a derivation of the octonions.
     *
     * @param m the matrix of 8 by 8: 64 numbers row by row
     * @return the defect, 0 for an exact derivation
     * @throws AlgebrasException when the library rejects an input
     */
    public static double derivationDefect(double[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("derivation_defect", arena, vecChecked(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives how far a matrix is from a automorphism of the octonions.
     *
     * @param m the matrix of 8 by 8: 64 numbers row by row
     * @return the defect, 0 for an exact automorphism
     * @throws AlgebrasException when the library rejects an input
     */
    public static double automorphismDefect(double[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("automorphism_defect", arena, vecChecked(arena, "m", 0, m, 64), out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives the automorphism matrix of a triple of octonions that is near a valid triple.
     *
     * @param u the triple: 24 numbers
     * @param tol the tolerance, above 0
     * @return the matrix of 8 by 8, 64 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] automorphismFromTripleFloat(double[] u, double tol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            call("automorphism_from_triple_float", arena, vecChecked(arena, "u", 0, u, 24), tol, out);
            return read(out, 64);
        }
    }

    /**
     * Gives the exponential of a derivation matrix.
     *
     * @param d the derivation matrix of 8 by 8: 64 numbers row by row
     * @return the matrix and its defect
     * @throws AlgebrasException when the library rejects an input
     */
    public static ExpDerivation expDerivation(double[] d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(512, 8);
            MemorySegment defect = arena.allocate(8, 8);
            call("exp_derivation", arena, vecChecked(arena, "d", 0, d, 64), out, defect);
            return new ExpDerivation(read(out, 64), defect.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    // ---- exact division, determinant and uncertain quotient ----

    private static MemorySegment ratios(Arena arena, String name, int position, Ratio[] v) {
        MemorySegment s = arena.allocate(Math.max(1L, v.length) * 32L, 16);
        for (int i = 0; i < v.length; i++) {
            if (v[i] == null) {
                throw invalid(name, position, "an entry is null", 0, i);
            }
            put128(s, i * 32L, v[i].num());
            put128(s, i * 32L + 16, v[i].den());
        }
        return s;
    }

    private static void put128(MemorySegment s, long offset, java.math.BigInteger x) {
        if (x.bitLength() > 127) {
            throw invalid("a", 0, "a part does not fit in 128 bits", 127, x.bitLength());
        }
        byte[] be = x.toByteArray();
        byte fill = (byte) (x.signum() < 0 ? -1 : 0);
        for (int k = 0; k < 16; k++) {
            int src = be.length - 1 - k;
            s.set(ValueLayout.JAVA_BYTE, offset + k, src >= 0 ? be[src] : fill);
        }
    }

    private static java.math.BigInteger get128(MemorySegment s, long offset) {
        byte[] be = new byte[16];
        for (int k = 0; k < 16; k++) {
            be[15 - k] = s.get(ValueLayout.JAVA_BYTE, offset + k);
        }
        return new java.math.BigInteger(be);
    }

    private static Ratio[] readRatios(MemorySegment s, int n) {
        Ratio[] r = new Ratio[n];
        for (int i = 0; i < n; i++) {
            r[i] = new Ratio(get128(s, i * 32L), get128(s, i * 32L + 16));
        }
        return r;
    }

    private static Ratio[] exactCall(String fn, byte[] sig, int outLen, Ratio[]... vs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[2 + 2 * vs.length + 2];
            int k = 0;
            args[k++] = gammas(arena, sig);
            args[k++] = (long) sig.length;
            for (int i = 0; i < vs.length; i++) {
                args[k++] = ratios(arena, "a", i, vs[i]);
                args[k++] = (long) vs[i].length;
            }
            MemorySegment out = arena.allocate(Math.max(1L, outLen) * 32L, 16);
            args[k++] = out;
            args[k] = (long) outLen;
            call(fn, arena, args);
            return readRatios(out, outLen);
        }
    }

    // ---- rotations, uncertain forms, intervals, big fractions and tables ----

    private static final String[] Q = {"q"};
    private static final String[] QV = {"q", "v"};
    private static final String[] AB = {"a", "b"};

    /**
     * Rotates a vector by a unit quaternion.
     *
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param v the vector: 3 numbers
     * @return the rotated vector, 3 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] rotate(double[] q, double[] v) {
        return fixed("rotate", 3, QV, new int[] {4, 3}, q, v);
    }

    /**
     * Gives the rotation matrix of a quaternion.
     *
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @return the matrix of 3 by 3, 9 numbers row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] rotationToMatrix(double[] q) {
        return fixed("rotation_to_matrix", 9, Q, new int[] {4}, q);
    }

    /**
     * Gives the unit quaternion of a rotation about an axis.
     *
     * @param axis the axis: 3 numbers
     * @param angle the angle in radians
     * @return the quaternion (w, x, y, z), 4 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] fromAxisAngle(double[] axis, double angle) {
        try (Arena arena = Arena.ofConfined()) {
            length("axis", 0, axis, 3);
            MemorySegment out = outBuf(arena, 4);
            call("from_axis_angle", arena, vec(arena, axis), angle, out);
            return read(out, 4);
        }
    }

    /**
     * Gives the angle between two rotations.
     *
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @return the angle in radians
     * @throws AlgebrasException when the library rejects an input
     */
    public static double angleBetween(double[] a, double[] b) {
        return fixed("angle_between", 1, AB, new int[] {4, 4}, a, b)[0];
    }

    /**
     * Gives the spherical interpolation between two rotations.
     *
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @param t the parameter, 0 gives a and 1 gives b
     * @return the quaternion (w, x, y, z), 4 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] slerp(double[] a, double[] b, double t) {
        try (Arena arena = Arena.ofConfined()) {
            length("a", 0, a, 4);
            length("b", 1, b, 4);
            MemorySegment out = outBuf(arena, 4);
            call("slerp", arena, vec(arena, a), vec(arena, b), t, out);
            return read(out, 4);
        }
    }

    private static double[][] withCov(String fn, int outLen, int covLen, String[] names, int[] lens, double[]... vs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[vs.length + 2];
            for (int i = 0; i < vs.length; i++) {
                length(names[i], i, vs[i], lens[i]);
                args[i] = vec(arena, vs[i]);
            }
            MemorySegment out = outBuf(arena, outLen);
            MemorySegment cov = outBuf(arena, covLen);
            args[vs.length] = out;
            args[vs.length + 1] = cov;
            call(fn, arena, args);
            return new double[][] {read(out, outLen), read(cov, covLen)};
        }
    }

    private static final String[] QCQVCV = {"q", "cq", "v", "cv"};
    private static final String[] ACABCB = {"a", "ca", "b", "cb"};
    private static final String[] QCQ = {"q", "cq"};

    /**
     * Rotates a vector by a quaternion with uncertainty.
     *
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param cq the covariance of the quaternion, 9 numbers row by row
     * @param v the vector: 3 numbers
     * @param cv the covariance of the vector, 9 numbers row by row
     * @return the vector (3 numbers) and its covariance (9 numbers)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] rotateU(double[] q, double[] cq, double[] v, double[] cv) {
        return withCov("rotate_u", 3, 9, QCQVCV, new int[] {4, 9, 3, 9}, q, cq, v, cv);
    }

    /**
     * Composes two rotations with uncertainty.
     *
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param ca the covariance of a, 9 numbers row by row
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @param cb the covariance of b, 9 numbers row by row
     * @return the quaternion (4 numbers) and its covariance (9 numbers)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] composeU(double[] a, double[] ca, double[] b, double[] cb) {
        return withCov("compose_u", 4, 9, ACABCB, new int[] {4, 9, 4, 9}, a, ca, b, cb);
    }

    /**
     * Inverts a rotation with uncertainty.
     *
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param cq the covariance of the quaternion, 9 numbers row by row
     * @return the quaternion (4 numbers) and its covariance (9 numbers)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] inverseRotationU(double[] q, double[] cq) {
        return withCov("inverse_rotation_u", 4, 9, QCQ, new int[] {4, 9}, q, cq);
    }

    /**
     * The product {@code a b} with uncertainty.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param covA the covariance of a, (2^n)^2 numbers
     * @param b an element, 2^n numbers
     * @param covB the covariance of b, (2^n)^2 numbers
     * @return the product (2^n numbers) and its covariance ((2^n)^2 numbers)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] mulU(byte[] sig, double[] a, double[] covA, double[] b, double[] covB) {
        int d = dim(sig);
        length("a", 0, a, d);
        length("cov_a", 1, covA, d * d);
        length("b", 2, b, d);
        length("cov_b", 3, covB, d * d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, d);
            MemorySegment cov = outBuf(arena, (long) d * d);
            call("mul_u", arena, gammas(arena, sig), (long) sig.length, vec(arena, a), vec(arena, covA),
                    vec(arena, b), vec(arena, covB), out, cov);
            return new double[][] {read(out, d), read(cov, d * d)};
        }
    }

    /**
     * The product of two elements of the split octonions (fast form).
     *
     * @param a an element: 8 numbers
     * @param b an element: 8 numbers
     * @return the product, 8 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] splitOctonionMul(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 8);
            call("split_octonion_mul", arena, vec(arena, a), (long) a.length, vec(arena, b), (long) b.length, out, 8L);
            return read(out, 8);
        }
    }

    private static double[] intervalCall(String fn, byte[] sig, int outLen, double[][]... xs) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[2 + 2 * xs.length + 2];
            int k = 0;
            args[k++] = gammas(arena, sig);
            args[k++] = (long) sig.length;
            for (double[][] x : xs) {
                MemorySegment s = intervals(arena, x);
                args[k++] = s;
                args[k++] = (long) x.length;
            }
            MemorySegment out = arena.allocate(Math.max(1L, outLen) * 16L, 8);
            args[k++] = out;
            if (!fn.equals("interval_norm")) {
                args[k] = (long) outLen;
            } else {
                args = Arrays.copyOf(args, k);
            }
            call(fn, arena, args);
            return read(out, outLen * 2);
        }
    }

    /**
     * Gives the exact associator {@code (a b) c - a (b c)}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n fractions
     * @param b an element: 2^n fractions
     * @param c an element: 2^n fractions
     * @return 2^n fractions (unit: product of the three units)
     * @throws AlgebrasException when the library rejects an input or a value does not fit
     */
    public static Ratio[] associatorExact(byte[] sig, Ratio[] a, Ratio[] b, Ratio[] c) {
        return exactCall("associator_exact", sig, dim(sig), a, b, c);
    }

    /**
     * Gives the exact inverse of {@code a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: inverse of the unit of {@code a})
     * @throws AlgebrasException when the library rejects an input, the norm is 0 or a value does not fit
     */
    public static Ratio[] inverseExact(byte[] sig, Ratio[] a) {
        return exactCall("inverse_exact", sig, dim(sig), a);
    }

    /**
     * Gives the exact right quotient {@code a inverse(b)}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n fractions
     * @param b the divisor: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: unit of {@code a} over unit of {@code b})
     * @throws AlgebrasException when the library rejects an input, the norm is 0 or a value does not fit
     */
    public static Ratio[] divRightExact(byte[] sig, Ratio[] a, Ratio[] b) {
        return exactCall("div_right_exact", sig, dim(sig), a, b);
    }

    /**
     * Gives the exact left quotient {@code inverse(b) a}.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n fractions
     * @param b the divisor: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: unit of {@code a} over unit of {@code b})
     * @throws AlgebrasException when the library rejects an input, the norm is 0 or a value does not fit
     */
    public static Ratio[] divLeftExact(byte[] sig, Ratio[] a, Ratio[] b) {
        return exactCall("div_left_exact", sig, dim(sig), a, b);
    }

    private static Ratio sedenion(String fn, Ratio[] v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 16);
            call(fn, arena, ratios(arena, "v", 0, v), (long) v.length, out);
            return readRatios(out, 1)[0];
        }
    }

    /**
     * Gives the exact quartic of a sedenion; it is 0 for a zero divisor.
     *
     * @param v the sedenion: 16 fractions
     * @return the quartic
     * @throws AlgebrasException when the length is not 16 or a value does not fit
     */
    public static Ratio zeroDivisorQuartic(Ratio[] v) {
        return sedenion("zero_divisor_quartic", v);
    }

    /**
     * Gives the exact determinant of the left multiplication matrix of a sedenion.
     *
     * @param v the sedenion: 16 fractions
     * @return the determinant
     * @throws AlgebrasException when the length is not 16 or a value does not fit
     */
    public static Ratio leftDeterminant(Ratio[] v) {
        return sedenion("left_determinant", v);
    }

    private static double[][] quotientU(String fn, byte[] sig, double[] a, double[] ca, double[] b, double[] cb) {
        try (Arena arena = Arena.ofConfined()) {
            int n = dim(sig);
            MemorySegment out = outBuf(arena, n);
            MemorySegment cov = outBuf(arena, (long) n * n);
            call(fn, arena, gammas(arena, sig), (long) sig.length, vec(arena, a), vec(arena, ca), vec(arena, b),
                    vec(arena, cb), out, cov);
            return new double[][] {read(out, n), read(cov, n * n)};
        }
    }

    private static void sized(String name, int position, double[] v, int n) {
        if (v == null || v.length != n) {
            throw invalid(name, position, "the length must be " + n, n, v == null ? 0 : v.length);
        }
    }

    /**
     * Gives the right quotient {@code a inverse(b)} and its covariance.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n numbers
     * @param covA the covariance of {@code a}: 4^n numbers, row by row
     * @param b the divisor: 2^n numbers
     * @param covB the covariance of {@code b}: 4^n numbers, row by row
     * @return the quotient (2^n numbers) and its covariance (4^n numbers)
     * @throws AlgebrasException when the library rejects an input or the divisor has no inverse
     */
    public static double[][] divRightU(byte[] sig, double[] a, double[] covA, double[] b, double[] covB) {
        checkQuotient(sig, a, covA, b, covB);
        return quotientU("div_right_u", sig, a, covA, b, covB);
    }

    /**
     * Gives the left quotient {@code inverse(b) a} and its covariance.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n numbers
     * @param covA the covariance of {@code a}: 4^n numbers, row by row
     * @param b the divisor: 2^n numbers
     * @param covB the covariance of {@code b}: 4^n numbers, row by row
     * @return the quotient (2^n numbers) and its covariance (4^n numbers)
     * @throws AlgebrasException when the library rejects an input or the divisor has no inverse
     */
    public static double[][] divLeftU(byte[] sig, double[] a, double[] covA, double[] b, double[] covB) {
        checkQuotient(sig, a, covA, b, covB);
        return quotientU("div_left_u", sig, a, covA, b, covB);
    }

    private static void checkQuotient(byte[] sig, double[] a, double[] covA, double[] b, double[] covB) {
        int n = dim(sig);
        sized("a", 0, a, n);
        sized("cov_a", 1, covA, n * n);
        sized("b", 2, b, n);
        sized("cov_b", 3, covB, n * n);
    }

    /**
     * Evaluates a postfix expression and gives the covariance of the result. A step is one
     * number: k &gt;= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param steps the steps
     * @param inputs the inputs, each 2^n numbers
     * @param covs the covariance of each input, each 4^n numbers, row by row
     * @return the value (2^n numbers) and its covariance (4^n numbers)
     * @throws AlgebrasException when the library rejects an input or an inverse has no value
     */
    public static double[][] evaluateU(byte[] sig, int[] steps, double[][] inputs, double[][] covs) {
        int n = dim(sig);
        if (covs.length != inputs.length) {
            throw invalid("covs", 3, "one covariance for each input", inputs.length, covs.length);
        }
        double[] flat = new double[inputs.length * n];
        double[] flatCov = new double[inputs.length * n * n];
        for (int i = 0; i < inputs.length; i++) {
            sized("inputs", 2, inputs[i], n);
            sized("covs", 3, covs[i], n * n);
            System.arraycopy(inputs[i], 0, flat, i * n, n);
            System.arraycopy(covs[i], 0, flatCov, i * n * n, n * n);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment st = arena.allocate(Math.max(1L, steps.length) * 4L, 4);
            MemorySegment.copy(steps, 0, st, ValueLayout.JAVA_INT, 0, steps.length);
            MemorySegment out = outBuf(arena, n);
            MemorySegment cov = outBuf(arena, (long) n * n);
            call("evaluate_u", arena, gammas(arena, sig), (long) sig.length, st, (long) steps.length, vec(arena, flat),
                    vec(arena, flatCov), (long) inputs.length, out, cov);
            return new double[][] {read(out, n), read(cov, n * n)};
        }
    }

    /**
     * The product of two elements with interval coefficients.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n intervals, each (lo, hi)
     * @param b an element: 2^n intervals, each (lo, hi)
     * @return the intervals of the product as 2 * 2^n numbers (lo, hi, lo, hi, ...)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] intervalMul(byte[] sig, double[][] a, double[][] b) {
        return intervalCall("interval_mul", sig, dim(sig), a, b);
    }

    /**
     * The norm of an element with interval coefficients.
     *
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n intervals, each (lo, hi)
     * @return the interval (lo, hi) of the norm
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] intervalNorm(byte[] sig, double[][] a) {
        return intervalCall("interval_norm", sig, 1, a);
    }

    /**
     * Divides two big fractions given as decimal text.
     *
     * @param x the dividend, text "p/q" or "p"
     * @param y the divisor, text "p/q" or "p"
     * @return the quotient in lowest terms, text "p/q" or "p"
     * @throws AlgebrasException when the library rejects an input (a zero divisor gives NO_VALUE)
     */
    public static String bigRatioQuotient(String x, String y) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment needed = arena.allocate(8, 8);
            call("big_ratio_quotient", arena, arena.allocateFrom(x), arena.allocateFrom(y), MemorySegment.NULL, 0L, needed);
            long n = needed.get(ValueLayout.JAVA_LONG, 0);
            MemorySegment out = arena.allocate(n, 1);
            call("big_ratio_quotient", arena, arena.allocateFrom(x), arena.allocateFrom(y), out, n, needed);
            return out.getString(0);
        }
    }

    /**
     * Gives the exact inverse of a fraction.
     *
     * @param num the numerator
     * @param den the denominator
     * @return the numerator and the denominator of the inverse, in lowest terms
     * @throws AlgebrasException when the library rejects an input (zero gives NO_VALUE)
     */
    public static java.math.BigInteger[] ratioInverse(java.math.BigInteger num, java.math.BigInteger den) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocate(32, 16);
            MemorySegment out = arena.allocate(32, 16);
            putI128(in, 0, num);
            putI128(in, 16, den);
            call("ratio_inverse", arena, in, out);
            return new java.math.BigInteger[] {getI128(out, 0), getI128(out, 16)};
        }
    }

    private static void putI128(MemorySegment s, long off, java.math.BigInteger v) {
        if (v.bitLength() > 127) {
            throw invalid("ratio", 0, "the number does not fit in 128 bits", 127, v.bitLength());
        }
        java.math.BigInteger lo = v.and(java.math.BigInteger.ONE.shiftLeft(64).subtract(java.math.BigInteger.ONE));
        s.set(ValueLayout.JAVA_LONG, off, lo.longValue());
        s.set(ValueLayout.JAVA_LONG, off + 8, v.shiftRight(64).longValue());
    }

    private static java.math.BigInteger getI128(MemorySegment s, long off) {
        java.math.BigInteger lo = new java.math.BigInteger(Long.toUnsignedString(s.get(ValueLayout.JAVA_LONG, off)));
        return java.math.BigInteger.valueOf(s.get(ValueLayout.JAVA_LONG, off + 8)).shiftLeft(64).add(lo);
    }

    /**
     * Gives the sign and index of a product of two basis elements of the octonions.
     *
     * @param table 0 for the doubling table, 1 for the cycling table
     * @param i the first index, 0 to 7
     * @param j the second index, 0 to 7
     * @return the sign (-1 or 1) and the index of the product
     * @throws AlgebrasException when the library rejects an input
     */
    public static int[] tableProduct(int table, long i, long j) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sign = arena.allocate(1, 1);
            MemorySegment index = arena.allocate(8, 8);
            call("octonion_table_product", arena, table, i, j, sign, index);
            return new int[] {sign.get(ValueLayout.JAVA_BYTE, 0), (int) index.get(ValueLayout.JAVA_LONG, 0)};
        }
    }

    private static MemorySegment vecF32(Arena arena, float[] v) {
        MemorySegment s = arena.allocate(Math.max(1L, v.length) * 4L, 4);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }

    private static MemorySegment outBufF32(Arena arena, long n) {
        return arena.allocate(Math.max(1L, n) * 4L, 4);
    }

    private static float[] readF32(MemorySegment s, int n) {
        return s.asSlice(0, n * 4L).toArray(ValueLayout.JAVA_FLOAT);
    }

    private static int largeDim(byte[] g) {
        return (g.length >= 1 && g.length <= 12) ? (1 << g.length) : 1;
    }

    /**
     * Gives the work-buffer length required by {@link #mulLarge(byte[], double[], double[])} for dimension n (0 if invalid).
     *
     * @param n the algebra dimension (a power of 2 from 2 to 4096)
     * @return the required work-buffer length, or 0 if n is not valid
     * @throws AlgebrasException when the library rejects an input
     */
    public static long largeWorkLen(long n) {
        if (n < 0) {
            return 0;
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("large_work_len", arena, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static double[] mulLargeOp(String fn, boolean withWork, byte[] g, double[] a, double[] b) {
        int n = largeDim(g);
        long wlen = withWork ? Math.max(1L, largeWorkLen(n)) : 0L;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, n);
            if (withWork) {
                MemorySegment work = outBuf(arena, wlen);
                call(fn, arena, gammas(arena, g), (long) g.length, vec(arena, a), (long) a.length, vec(arena, b), (long) b.length, out, (long) n, work, wlen);
            } else {
                call(fn, arena, gammas(arena, g), (long) g.length, vec(arena, a), (long) a.length, vec(arena, b), (long) b.length, out, (long) n);
            }
            return read(out, n);
        }
    }

    private static float[] mulLargeOpF32(String fn, boolean withWork, byte[] g, float[] a, float[] b) {
        int n = largeDim(g);
        long wlen = withWork ? Math.max(1L, largeWorkLen(n)) : 0L;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBufF32(arena, n);
            if (withWork) {
                MemorySegment work = outBufF32(arena, wlen);
                call(fn, arena, gammas(arena, g), (long) g.length, vecF32(arena, a), (long) a.length, vecF32(arena, b), (long) b.length, out, (long) n, work, wlen);
            } else {
                call(fn, arena, gammas(arena, g), (long) g.length, vecF32(arena, a), (long) a.length, vecF32(arena, b), (long) b.length, out, (long) n);
            }
            return readF32(out, n);
        }
    }

    /**
     * Multiplies two large-dimension elements ({@code double}), using the fast method above dimension 4.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] mulLarge(byte[] gammas, double[] a, double[] b) {
        return mulLargeOp("mul_large", true, gammas, a, b);
    }

    /**
     * Multiplies two large-dimension elements ({@code float}), using the fast method above dimension 4.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static float[] mulLarge(byte[] gammas, float[] a, float[] b) {
        return mulLargeOpF32("mul_large_f32", true, gammas, a, b);
    }

    /**
     * Multiplies two large-dimension elements ({@code double}) using the fast O(N log N) method.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] mulLargeFast(byte[] gammas, double[] a, double[] b) {
        return mulLargeOp("mul_large_fast", true, gammas, a, b);
    }

    /**
     * Multiplies two large-dimension elements ({@code float}) using the fast O(N log N) method.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static float[] mulLargeFast(byte[] gammas, float[] a, float[] b) {
        return mulLargeOpF32("mul_large_fast_f32", true, gammas, a, b);
    }

    /**
     * Multiplies two large-dimension elements ({@code double}) using the direct O(N^2) method.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] mulLargeDirect(byte[] gammas, double[] a, double[] b) {
        return mulLargeOp("mul_large_direct", false, gammas, a, b);
    }

    /**
     * Multiplies two large-dimension elements ({@code float}) using the direct O(N^2) method.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     * @throws AlgebrasException when the library rejects an input
     */
    public static float[] mulLargeDirect(byte[] gammas, float[] a, float[] b) {
        return mulLargeOpF32("mul_large_direct_f32", false, gammas, a, b);
    }

    /**
     * Gives the conjugate of a large-dimension element ({@code double}).
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the conjugate element
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] conjLarge(byte[] gammas, double[] a) {
        int n = largeDim(gammas);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, n);
            call("conj_large", arena, gammas(arena, gammas), (long) gammas.length, vec(arena, a), (long) a.length, out, (long) n);
            return read(out, n);
        }
    }

    /**
     * Gives the conjugate of a large-dimension element ({@code float}).
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the conjugate element
     * @throws AlgebrasException when the library rejects an input
     */
    public static float[] conjLarge(byte[] gammas, float[] a) {
        int n = largeDim(gammas);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBufF32(arena, n);
            call("conj_large_f32", arena, gammas(arena, gammas), (long) gammas.length, vecF32(arena, a), (long) a.length, out, (long) n);
            return readF32(out, n);
        }
    }

    /**
     * Gives the norm of a large-dimension element ({@code double}).
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the norm
     * @throws AlgebrasException when the library rejects an input
     */
    public static double normLarge(byte[] gammas, double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("norm_large", arena, gammas(arena, gammas), (long) gammas.length, vec(arena, a), (long) a.length, out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives the norm of a large-dimension element ({@code float}).
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the norm
     * @throws AlgebrasException when the library rejects an input
     */
    public static float normLarge(byte[] gammas, float[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            call("norm_large_f32", arena, gammas(arena, gammas), (long) gammas.length, vecF32(arena, a), (long) a.length, out);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Gives the scalar multiplication count of {@link #mulLargeFast(byte[], double[], double[])}.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @return the multiplication count
     * @throws AlgebrasException when the library rejects an input
     */
    public static long largeFastMultiplicationCount(byte[] gammas) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("large_fast_multiplication_count", arena, gammas(arena, gammas), (long) gammas.length, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Gives the scalar multiplication count of {@link #mulLarge(byte[], double[], double[])}.
     *
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @return the multiplication count
     * @throws AlgebrasException when the library rejects an input
     */
    public static long largeMultiplicationCount(byte[] gammas) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("large_multiplication_count", arena, gammas(arena, gammas), (long) gammas.length, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    // ---- expression, interval and rotation parity ----

    private static MemorySegment ints(Arena arena, int[] values) {
        MemorySegment out = arena.allocate(Math.max(1L, values.length) * 4L, 4);
        MemorySegment.copy(values, 0, out, ValueLayout.JAVA_INT, 0, values.length);
        return out;
    }

    private static MemorySegment intervals(Arena arena, double[][] values) {
        MemorySegment out = arena.allocate(Math.max(1L, values.length) * 16L, 8);
        for (int i = 0; i < values.length; i++) {
            sized("interval", i, values[i], 2);
            out.setAtIndex(ValueLayout.JAVA_DOUBLE, 2L * i, values[i][0]);
            out.setAtIndex(ValueLayout.JAVA_DOUBLE, 2L * i + 1, values[i][1]);
        }
        return out;
    }

    /**
     * Normalizes a fraction with signed 128-bit parts.
     * @param num the numerator
     * @param den the denominator
     * @return numerator and positive denominator in lowest terms
     * @throws AlgebrasException when the denominator is zero or a part does not fit
     */
    public static java.math.BigInteger[] ratioNew(java.math.BigInteger num, java.math.BigInteger den) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocate(32, 16);
            MemorySegment out = arena.allocate(32, 16);
            putI128(in, 0, num);
            putI128(in, 16, den);
            call("ratio_new", arena, in, out);
            return new java.math.BigInteger[] {getI128(out, 0), getI128(out, 16)};
        }
    }

    /**
     * Normalizes an arbitrarily large fraction given as decimal text.
     * @param x text p/q or p
     * @return the fraction in lowest terms, as p/q
     * @throws AlgebrasException when the text or denominator is invalid
     */
    public static String bigRatioNormalize(String x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocateFrom(x);
            MemorySegment needed = arena.allocate(8, 8);
            call("big_ratio_normalize", arena, in, MemorySegment.NULL, 0L, needed);
            long n = needed.get(ValueLayout.JAVA_LONG, 0);
            MemorySegment out = arena.allocate(n, 1);
            call("big_ratio_normalize", arena, in, out, n, needed);
            return out.getString(0);
        }
    }

    private static long bracketingSize(String fn, long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call(fn, arena, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Gives the number of postfix steps for n factors.
     * @param n the positive factor count
     * @return 2n - 1
     * @throws AlgebrasException when n is zero or the length overflows
     */
    public static long bracketingLength(long n) {
        return bracketingSize("bracketing_length", n);
    }

    /**
     * Counts all bracketings of n factors.
     * @param n the positive factor count
     * @return the unsigned 64-bit Catalan number, represented exactly
     * @throws AlgebrasException when n is zero or the count overflows
     */
    public static java.math.BigInteger bracketingCount(long n) {
        return new java.math.BigInteger(Long.toUnsignedString(bracketingSize("bracketing_count", n)));
    }

    /**
     * Checks postfix steps and gives their maximum stack size.
     * A nonnegative code selects an input; -1 multiply, -2 add, -3 subtract,
     * -4 negate, -5 conjugate, -6 inverse.
     * @param steps the postfix codes
     * @param inputCount the number of available inputs
     * @return the stack size in elements
     * @throws AlgebrasException when the expression is invalid
     */
    public static long checkExpression(int[] steps, long inputCount) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            call("check_expression", arena, ints(arena, steps), (long) steps.length, inputCount, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static int[] bracketing(String fn, long n) {
        long size = bracketingLength(n);
        if (size > Integer.MAX_VALUE) {
            throw invalid("n", 0, "the result exceeds the Java array limit", Integer.MAX_VALUE, size);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(size * 4L, 4);
            MemorySegment written = arena.allocate(8, 8);
            call(fn, arena, n, out, size, written);
            return out.asSlice(0, written.get(ValueLayout.JAVA_LONG, 0) * 4L).toArray(ValueLayout.JAVA_INT);
        }
    }

    /**
     * Makes the left-associated product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     * @throws AlgebrasException when n is invalid
     */
    public static int[] leftBracketing(long n) {
        return bracketing("left_bracketing", n);
    }

    /**
     * Makes the right-associated product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     * @throws AlgebrasException when n is invalid
     */
    public static int[] rightBracketing(long n) {
        return bracketing("right_bracketing", n);
    }

    /**
     * Makes a balanced product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     * @throws AlgebrasException when n is invalid
     */
    public static int[] balancedBracketing(long n) {
        return bracketing("balanced_bracketing", n);
    }

    /**
     * Replaces a bracketing by its successor, leaving the last one unchanged.
     * @param word the postfix codes, updated only after a successful call
     * @return true if a successor was written
     * @throws AlgebrasException when word is not a bracketing
     */
    public static boolean nextBracketing(int[] word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = ints(arena, word);
            MemorySegment more = arena.allocate(4, 4);
            call("next_bracketing", arena, in, (long) word.length, more);
            MemorySegment.copy(in, ValueLayout.JAVA_INT, 0, word, 0, word.length);
            return more.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives an interval enclosure of the inverse.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the coefficient intervals, each a pair (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     * @throws AlgebrasException when an input is invalid or the norm contains zero
     */
    public static double[] intervalInverse(byte[] sig, double[][] a) {
        return intervalCall("interval_inverse", sig, dim(sig), a);
    }

    /**
     * Conjugates an interval element.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the coefficient intervals, each a pair (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] conjInterval(byte[] sig, double[][] a) {
        return intervalCall("conj_interval", sig, dim(sig), a);
    }

    /**
     * Encloses the associator (ab)c - a(bc).
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the first element as coefficient pairs (lo, hi)
     * @param b the second element as coefficient pairs (lo, hi)
     * @param c the third element as coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] associatorInterval(byte[] sig, double[][] a, double[][] b, double[][] c) {
        return intervalCall("associator_interval", sig, dim(sig), a, b, c);
    }

    private static double[] expressionInterval(String fn, byte[] sig, int[] steps, double[][][] inputs) {
        int n = dim(sig);
        double[][] flat = new double[Math.multiplyExact(inputs.length, n)][];
        for (int i = 0; i < inputs.length; i++) {
            if (inputs[i].length != n) {
                throw invalid("inputs", i, "one interval per coefficient", n, inputs[i].length);
            }
            System.arraycopy(inputs[i], 0, flat, i * n, n);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(n * 16L, 8);
            if (steps == null) {
                call(fn, arena, gammas(arena, sig), (long) sig.length, intervals(arena, flat),
                        (long) flat.length, (long) inputs.length, out, (long) n);
            } else {
                call(fn, arena, gammas(arena, sig), (long) sig.length, ints(arena, steps), (long) steps.length,
                        intervals(arena, flat), (long) flat.length, (long) inputs.length, out, (long) n);
            }
            return read(out, n * 2);
        }
    }

    /**
     * Evaluates postfix steps over interval elements.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param steps the postfix codes described by {@link #checkExpression}
     * @param inputs the elements, each a list of coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     * @throws AlgebrasException when an input is invalid or an inverse does not exist
     */
    public static double[] evaluateInterval(byte[] sig, int[] steps, double[][][] inputs) {
        return expressionInterval("evaluate_interval", sig, java.util.Objects.requireNonNull(steps, "steps"), inputs);
    }

    /**
     * Encloses the product under every bracketing.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param factors the elements, each a list of coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] productAllOrdersInterval(byte[] sig, double[][][] factors) {
        return expressionInterval("product_all_orders_interval", sig, null, factors);
    }

    /**
     * Multiplies two quaternions with the fast native product.
     * @param a the first quaternion (w, x, y, z)
     * @param b the second quaternion (w, x, y, z)
     * @return the four product coefficients
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] quaternionMul(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 4);
            call("quaternion_mul", arena, vec(arena, a), (long) a.length, vec(arena, b), (long) b.length, out, 4L);
            return read(out, 4);
        }
    }

    /**
     * Converts a rotation matrix to a quaternion.
     * @param matrix the nine entries, row by row
     * @return the quaternion (w, x, y, z)
     * @throws AlgebrasException when the matrix is invalid
     */
    public static double[] rotationFromMatrix(double[] matrix) {
        return fixed("rotation_from_matrix", 4, new String[] {"matrix"}, new int[] {9}, matrix);
    }

    /**
     * Converts a quaternion to an axis and angle.
     * @param q the quaternion (w, x, y, z)
     * @return axis x, y, z followed by angle in radians
     * @throws AlgebrasException when q is invalid
     */
    public static double[] toAxisAngle(double[] q) {
        sized("q", 0, q, 4);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment axis = outBuf(arena, 4);
            call("to_axis_angle", arena, vec(arena, q), axis, axis.asSlice(24, 8));
            return read(axis, 4);
        }
    }

    /**
     * Converts a rotation vector to a quaternion.
     * @param vector the three components, with length equal to angle in radians
     * @return the quaternion (w, x, y, z)
     * @throws AlgebrasException when vector is invalid
     */
    public static double[] fromRotationVector(double[] vector) {
        return fixed("from_rotation_vector", 4, new String[] {"vector"}, new int[] {3}, vector);
    }

    /**
     * Converts a quaternion to a rotation vector.
     * @param q the quaternion (w, x, y, z)
     * @return three components with length equal to angle in radians
     * @throws AlgebrasException when q is invalid
     */
    public static double[] toRotationVector(double[] q) {
        return fixed("to_rotation_vector", 3, Q, new int[] {4}, q);
    }

    /**
     * Converts three Euler angles to a quaternion.
     * @param angles the three angles in radians
     * @param order 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx,
     *              6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz
     * @return the quaternion (w, x, y, z)
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] fromEuler(double[] angles, int order) {
        sized("angles", 0, angles, 3);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 4);
            call("from_euler", arena, vec(arena, angles), order, out);
            return read(out, 4);
        }
    }

    /**
     * The Euler angles and the gimbal-lock flag of a rotation.
     * @param angles the three angles in radians
     * @param gimbal true at gimbal lock
     */
    public record EulerAngles(double[] angles, boolean gimbal) {}

    /**
     * Converts a quaternion to Euler angles, retaining the gimbal-lock flag.
     * @param q the quaternion (w, x, y, z)
     * @param order the order code described by {@link #fromEuler}
     * @return the angles and the gimbal-lock flag
     * @throws AlgebrasException when an input is invalid
     */
    public static EulerAngles toEuler(double[] q, int order) {
        sized("q", 0, q, 4);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 3);
            MemorySegment gimbal = arena.allocate(4, 4);
            call("to_euler", arena, vec(arena, q), order, out, gimbal);
            return new EulerAngles(read(out, 3), gimbal.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Gives the weighted mean of rotations.
     * @param quaternions the rotations, each (w, x, y, z), at most 64
     * @param weights one weight per rotation
     * @return the mean quaternion (w, x, y, z)
     * @throws AlgebrasException when an input is invalid
     */
    public static double[] meanRotation(double[][] quaternions, double[] weights) {
        if (weights.length != quaternions.length) {
            throw invalid("weights", 1, "one weight per rotation", quaternions.length, weights.length);
        }
        double[] flat = new double[Math.multiplyExact(quaternions.length, 4)];
        for (int i = 0; i < quaternions.length; i++) {
            sized("quaternions", 0, quaternions[i], 4);
            System.arraycopy(quaternions[i], 0, flat, 4 * i, 4);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = outBuf(arena, 4);
            call("mean_rotation", arena, vec(arena, flat), vec(arena, weights), (long) weights.length, out);
            return read(out, 4);
        }
    }
}
