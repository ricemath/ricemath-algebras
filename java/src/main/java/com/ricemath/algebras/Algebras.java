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
}
