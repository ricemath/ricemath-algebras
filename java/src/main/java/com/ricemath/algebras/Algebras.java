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
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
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

    // ---- integral elements, zero divisors and octonion symmetries ----

    /** An output array of {@link #run}: the C library writes into it. */
    private record Out(Object array) {}

    private static void need(String name, int position, int found, int expected) {
        if (found != expected) {
            throw invalid(name, position, "the length must be " + expected, expected, found);
        }
    }

    /** Calls a function with arrays, numbers and output arrays in the order of the C parameters. */
    private static void run(String fn, Object... items) {
        try (Arena arena = Arena.ofConfined()) {
            Object[] args = new Object[items.length];
            for (int i = 0; i < items.length; i++) {
                Object o = items[i];
                if (o instanceof Out out) {
                    args[i] = switch (out.array()) {
                        case long[] l -> arena.allocate(Math.max(1L, l.length) * 8L, 8);
                        case double[] d -> arena.allocate(Math.max(1L, d.length) * 8L, 8);
                        case int[] n -> arena.allocate(Math.max(1L, n.length) * 4L, 4);
                        case byte[] b -> arena.allocate(Math.max(1L, b.length), 1);
                        default -> throw new IllegalArgumentException("unknown output type");
                    };
                } else if (o instanceof long[] l) {
                    MemorySegment s = arena.allocate(Math.max(1L, l.length) * 8L, 8);
                    MemorySegment.copy(l, 0, s, ValueLayout.JAVA_LONG, 0, l.length);
                    args[i] = s;
                } else if (o instanceof double[] d) {
                    args[i] = vec(arena, d);
                } else if (o instanceof byte[] b) {
                    args[i] = gammas(arena, b);
                } else {
                    args[i] = o;
                }
            }
            call(fn, arena, args);
            for (int i = 0; i < items.length; i++) {
                if (items[i] instanceof Out out) {
                    MemorySegment s = (MemorySegment) args[i];
                    switch (out.array()) {
                        case long[] l -> MemorySegment.copy(s, ValueLayout.JAVA_LONG, 0, l, 0, l.length);
                        case double[] d -> MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, d, 0, d.length);
                        case int[] n -> MemorySegment.copy(s, ValueLayout.JAVA_INT, 0, n, 0, n.length);
                        case byte[] b -> MemorySegment.copy(s, ValueLayout.JAVA_BYTE, 0, b, 0, b.length);
                        default -> throw new IllegalArgumentException("unknown output type");
                    }
                }
            }
        }
    }

    private static void collect(List<long[]> rows, int dim, MemorySegment element, MemorySegment ctx) {
        rows.add(element.reinterpret(dim * 8L).toArray(ValueLayout.JAVA_LONG));
    }

    private static long[][] list(long order, long n, int dim, boolean hurwitz) {
        long[] count = new long[1];
        run(hurwitz ? "hurwitz_count" : "octonion_count", n, new Out(count));
        if (count[0] > 5_000_000L) {
            throw new AlgebrasException(ErrorKind.NO_VALUE, 0, "n", "too many elements to list", OptionalLong.empty(),
                    OptionalLong.empty(), OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.empty());
        }
        List<long[]> rows = new ArrayList<>();
        try (Arena arena = Arena.ofConfined()) {
            MethodHandle target = MethodHandles.insertArguments(
                    MethodHandles.lookup().findStatic(Algebras.class, "collect", MethodType.methodType(void.class,
                            List.class, int.class, MemorySegment.class, MemorySegment.class)), 0, rows, dim);
            MemorySegment stub = Linker.nativeLinker().upcallStub(target,
                    FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.ADDRESS), arena);
            if (hurwitz) {
                call("hurwitz_for_each", arena, n, stub, arena.allocate(8, 8));
            } else {
                call("octonion_for_each", arena, order, n, stub, arena.allocate(8, 8));
            }
        } catch (NoSuchMethodException | IllegalAccessException e) {
            throw new IllegalStateException(e);
        }
        return rows.toArray(new long[0][]);
    }

    /**
     * Tests whether x is a Hurwitz quaternion.
     *
     * @param x a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return true when x is one
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isHurwitz(long[] x) {
        need("x", 0, x.length, 4);
        int[] f = new int[1];
        run("is_hurwitz", x, new Out(f));
        return f[0] != 0;
    }

    /**
     * Multiplies two Hurwitz quaternions.
     *
     * @param a a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the product, 4 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzMul(long[] a, long[] b) {
        need("a", 0, a.length, 4);
        need("b", 1, b.length, 4);
        long[] o = new long[4];
        run("hurwitz_mul", a, b, new Out(o));
        return o;
    }

    /**
     * Gives the norm of a Hurwitz quaternion.
     *
     * @param a a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the norm, a whole number (no unit)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long hurwitzNorm(long[] a) {
        need("a", 0, a.length, 4);
        long[] o = new long[1];
        run("hurwitz_norm", a, new Out(o));
        return o[0];
    }

    /**
     * Counts the Hurwitz quaternions of norm n or less.
     *
     * @param n the largest norm
     * @return how many Hurwitz quaternions have norm n or less
     * @throws AlgebrasException when the library rejects an input
     */
    public static long hurwitzCount(long n) {
        long[] o = new long[1];
        run("hurwitz_count", n, new Out(o));
        return o[0];
    }

    /**
     * Lists the Hurwitz quaternions of norm n or less. At most 5 000 000 are listed.
     *
     * @param n the largest norm
     * @return all the Hurwitz quaternions of norm n or less, each 4 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] hurwitzForEach(long n) {
        return list(0L, n, 4, true);
    }

    /**
     * Gives a unit of the Hurwitz quaternions by index.
     *
     * @param index the index of the unit, 0 or more
     * @return the unit, 4 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzUnit(long index) {
        long[] o = new long[4];
        run("hurwitz_unit", index, new Out(o));
        return o;
    }

    /**
     * Gives the Hurwitz quaternion that is nearest to p.
     *
     * @param p a point of 4 numbers (true coordinates)
     * @return the nearest Hurwitz quaternion, 4 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzNearest(double[] p) {
        need("p", 0, p.length, 4);
        long[] o = new long[4];
        run("hurwitz_nearest", p, new Out(o));
        return o;
    }

    /**
     * Gives the Hurwitz quaternion that is nearest to num/den.
     *
     * @param num the numerators, 4 numbers
     * @param den the denominators, 4 numbers
     * @return the nearest Hurwitz quaternion, 4 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] hurwitzNearestExact(long[] num, long[] den) {
        need("num", 0, num.length, 4);
        need("den", 1, den.length, 4);
        long[] o = new long[4];
        run("hurwitz_nearest_exact", num, den, new Out(o));
        return o;
    }

    /**
     * Divides with remainder on the right: a = q b + r.
     *
     * @param a a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the quotient and the remainder; the remainder has a smaller norm than b
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem hurwitzDivRemRight(long[] a, long[] b) {
        need("a", 0, a.length, 4);
        need("b", 1, b.length, 4);
        long[] q = new long[4];
        long[] r = new long[4];
        run("hurwitz_div_rem_right", a, b, new Out(q), new Out(r));
        return new DivRem(q, r);
    }

    /**
     * Divides with remainder on the left: a = b q + r.
     *
     * @param a a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the quotient and the remainder; the remainder has a smaller norm than b
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem hurwitzDivRemLeft(long[] a, long[] b) {
        need("a", 0, a.length, 4);
        need("b", 1, b.length, 4);
        long[] q = new long[4];
        long[] r = new long[4];
        run("hurwitz_div_rem_left", a, b, new Out(q), new Out(r));
        return new DivRem(q, r);
    }

    /**
     * Tests whether x is a integral octonion.
     *
     * @param order the order of the integral octonions
     * @param x a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return true when x is one
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isIntegralOctonion(long order, long[] x) {
        need("x", 2, x.length, 8);
        int[] f = new int[1];
        run("is_integral_octonion", order, x, new Out(f));
        return f[0] != 0;
    }

    /**
     * Multiplies two integral octonions.
     *
     * @param order the order of the integral octonions
     * @param a a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the product, 8 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] integralOctonionMul(long order, long[] a, long[] b) {
        need("a", 2, a.length, 8);
        need("b", 3, b.length, 8);
        long[] o = new long[8];
        run("integral_octonion_mul", order, a, b, new Out(o));
        return o;
    }

    /**
     * Gives the norm of a integral octonion.
     *
     * @param order the order of the integral octonions
     * @param a a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the norm, a whole number (no unit)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long octonionNorm(long order, long[] a) {
        need("a", 2, a.length, 8);
        long[] o = new long[1];
        run("octonion_norm", order, a, new Out(o));
        return o[0];
    }

    /**
     * Counts the integral octonions of norm n or less.
     *
     * @param n the largest norm
     * @return how many integral octonions have norm n or less
     * @throws AlgebrasException when the library rejects an input
     */
    public static long octonionCount(long n) {
        long[] o = new long[1];
        run("octonion_count", n, new Out(o));
        return o[0];
    }

    /**
     * Lists the integral octonions of norm n or less. At most 5 000 000 are listed.
     *
     * @param order the order of the integral octonions
     * @param n the largest norm
     * @return all the integral octonions of norm n or less, each 8 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] octonionForEach(long order, long n) {
        return list(order, n, 8, false);
    }

    /**
     * Gives a unit of the integral octonions by index.
     *
     * @param order the order of the integral octonions
     * @param index the index of the unit, 0 or more
     * @return the unit, 8 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionUnit(long order, long index) {
        long[] o = new long[8];
        run("octonion_unit", order, index, new Out(o));
        return o;
    }

    /**
     * Gives the integral octonion that is nearest to p.
     *
     * @param order the order of the integral octonions
     * @param p a point of 8 numbers (true coordinates)
     * @return the nearest integral octonion, 8 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionNearest(long order, double[] p) {
        need("p", 2, p.length, 8);
        long[] o = new long[8];
        run("octonion_nearest", order, p, new Out(o));
        return o;
    }

    /**
     * Gives the integral octonion that is nearest to num/den.
     *
     * @param order the order of the integral octonions
     * @param num the numerators, 8 numbers
     * @param den the denominators, 8 numbers
     * @return the nearest integral octonion, 8 numbers (doubled coordinates)
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] octonionNearestExact(long order, long[] num, long[] den) {
        need("num", 2, num.length, 8);
        need("den", 3, den.length, 8);
        long[] o = new long[8];
        run("octonion_nearest_exact", order, num, den, new Out(o));
        return o;
    }

    /**
     * Divides with remainder on the right: a = q b + r.
     *
     * @param order the order of the integral octonions
     * @param a a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the quotient and the remainder; the remainder has a smaller norm than b
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem octonionDivRemRight(long order, long[] a, long[] b) {
        need("a", 2, a.length, 8);
        need("b", 3, b.length, 8);
        long[] q = new long[8];
        long[] r = new long[8];
        run("octonion_div_rem_right", order, a, b, new Out(q), new Out(r));
        return new DivRem(q, r);
    }

    /**
     * Divides with remainder on the left: a = b q + r.
     *
     * @param order the order of the integral octonions
     * @param a a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @param b a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
     * @return the quotient and the remainder; the remainder has a smaller norm than b
     * @throws AlgebrasException when the library rejects an input
     */
    public static DivRem octonionDivRemLeft(long order, long[] a, long[] b) {
        need("a", 2, a.length, 8);
        need("b", 3, b.length, 8);
        long[] q = new long[8];
        long[] r = new long[8];
        run("octonion_div_rem_left", order, a, b, new Out(q), new Out(r));
        return new DivRem(q, r);
    }

    /**
     * Gives the length of the work array of the zero divisor functions.
     *
     * @param levels the number of gamma values
     * @return the length of the work array
     * @throws AlgebrasException when the library rejects an input
     */
    public static long zeroDivisorWorkLen(long levels) {
        long[] o = new long[1];
        run("zero_divisor_work_len", levels, new Out(o));
        return o[0];
    }

    /**
     * Tests whether v is a zero divisor on the given side.
     *
     * @param sig the gamma values: at most 6 entries, each -1, 0 or 1
     * @param side left or right
     * @param v an element of 2^n whole numbers
     * @return true when v is a zero divisor
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isZeroDivisorIn(byte[] sig, Side side, long[] v) {
        int levels = sig.length;
        long dim = 1L << Math.min(levels, 7);
        need("v", 2, v.length, (int) dim);
        long wl = zeroDivisorWorkLen(levels);
        long[] w = new long[(int) wl];
        int[] f = new int[1];
        run("is_zero_divisor_in", sig, (long) sig.length, side.code(), v, (long) v.length, new Out(w), wl, new Out(f));
        return f[0] != 0;
    }

    /**
     * Tests a float element for a zero divisor.
     *
     * @param sig the gamma values: at most 6 entries, each -1, 0 or 1
     * @param side left or right
     * @param v an element of 2^n numbers
     * @return true or false, or empty when the float test cannot decide
     * @throws AlgebrasException when the library rejects an input
     */
    public static java.util.Optional<Boolean> isZeroDivisorFloatIn(byte[] sig, Side side, double[] v) {
        int levels = sig.length;
        long dim = 1L << Math.min(levels, 7);
        need("v", 2, v.length, (int) dim);
        long wl = zeroDivisorWorkLen(levels);
        double[] w = new double[(int) wl];
        int[] f = new int[1];
        run("is_zero_divisor_float_in", sig, (long) sig.length, side.code(), v, (long) v.length, new Out(w), wl, new Out(f));
        return f[0] == 2 ? java.util.Optional.empty() : java.util.Optional.of(f[0] != 0);
    }

    /**
     * Gives the basis of the annihilator of v.
     *
     * @param sig the gamma values: at most 6 entries, each -1, 0 or 1
     * @param side left or right
     * @param v an element of 2^n whole numbers
     * @return the basis of the annihilator, one vector in each row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] annihilatorIn(byte[] sig, Side side, long[] v) {
        int levels = sig.length;
        int dim = 1 << Math.min(levels, 7);
        need("v", 2, v.length, dim);
        long wl = zeroDivisorWorkLen(levels);
        long[] w = new long[(int) wl];
        long[] o = new long[dim * dim];
        long[] n = new long[1];
        run("annihilator_in", sig, (long) sig.length, side.code(), v, (long) v.length, new Out(w), wl, new Out(o), (long) o.length, new Out(n));
        long[][] rows = new long[(int) n[0]][];
        for (int i = 0; i < rows.length; i++) {
            rows[i] = java.util.Arrays.copyOfRange(o, i * dim, (i + 1) * dim);
        }
        return rows;
    }

    /**
     * Gives the basis of the annihilator of a float v.
     *
     * @param sig the gamma values: at most 6 entries, each -1, 0 or 1
     * @param side left or right
     * @param v an element of 2^n numbers
     * @return the basis of the annihilator, one vector in each row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] annihilatorFloatIn(byte[] sig, Side side, double[] v) {
        int levels = sig.length;
        int dim = 1 << Math.min(levels, 7);
        need("v", 2, v.length, dim);
        long wl = zeroDivisorWorkLen(levels);
        double[] w = new double[(int) wl];
        double[] o = new double[dim * dim];
        long[] n = new long[1];
        run("annihilator_float_in", sig, (long) sig.length, side.code(), v, (long) v.length, new Out(w), wl, new Out(o), (long) o.length, new Out(n));
        double[][] rows = new double[(int) n[0]][];
        for (int i = 0; i < rows.length; i++) {
            rows[i] = java.util.Arrays.copyOfRange(o, i * dim, (i + 1) * dim);
        }
        return rows;
    }

    /**
     * Counts the two-term zero divisors of the dimension 2^levels.
     *
     * @param levels the number of gamma values
     * @return the number of elements and the number of planes
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] twoTermZeroDivisorCount(long levels) {
        long[] e = new long[1];
        long[] p = new long[1];
        run("two_term_zero_divisor_count", levels, new Out(e), new Out(p));
        return new long[] {e[0], p[0]};
    }

    /**
     * Lists the planes of the two-term zero divisors of the dimension 2^levels.
     *
     * @param levels the number of gamma values
     * @return the planes, each a pair of indices
     * @throws AlgebrasException when the library rejects an input
     */
    public static int[][] twoTermZeroDivisorPlanes(long levels) {
        long p = twoTermZeroDivisorCount(levels)[1];
        byte[] o = new byte[(int) (2 * p + 2)];
        long[] n = new long[1];
        run("two_term_zero_divisor_planes", levels, new Out(o), p, new Out(n));
        int[][] r = new int[(int) p][2];
        for (int i = 0; i < p; i++) {
            r[i][0] = o[2 * i] & 255;
            r[i][1] = o[2 * i + 1] & 255;
        }
        return r;
    }

    /**
     * Gives the four angles between the annihilators of two zero divisors of dimension 16.
     *
     * @param v a zero divisor of dimension 16: 16 numbers
     * @param u a zero divisor of dimension 16: 16 numbers
     * @return four angles, in radians
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] annihilatorAngles(double[] v, double[] u) {
        double[] o = new double[4];
        run("annihilator_angles", v, (long) v.length, u, (long) u.length, new Out(o), 4L);
        return o;
    }

    /**
     * Builds a zero divisor of dimension 16 from two orthonormal imaginary octonions.
     *
     * @param a 7 numbers, a unit vector
     * @param b 7 numbers, a unit vector orthogonal to a
     * @return the zero divisor of dimension 16, 16 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] zeroDivisorFromOctonions(double[] a, double[] b) {
        double[] o = new double[16];
        run("zero_divisor_from_octonions", a, (long) a.length, b, (long) b.length, new Out(o), 16L);
        return o;
    }

    /**
     * Gives the derivation of the octonions that is made by a and b.
     *
     * @param a 8 numbers
     * @param b 8 numbers
     * @return the derivation matrix, 64 numbers, row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] derivationMatrix(double[] a, double[] b) {
        need("a", 0, a.length, 8);
        need("b", 1, b.length, 8);
        double[] o = new double[64];
        run("derivation_matrix", a, b, new Out(o));
        return o;
    }

    /**
     * Tests whether a matrix is a derivation of the octonions.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return true when m is a derivation
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isDerivation(double[] m) {
        need("m", 0, m.length, 64);
        int[] f = new int[1];
        run("is_derivation", m, new Out(f));
        return f[0] != 0;
    }

    /**
     * Tests whether a matrix is an automorphism of the octonions.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return true when m is an automorphism
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAutomorphism(double[] m) {
        need("m", 0, m.length, 64);
        int[] f = new int[1];
        run("is_automorphism", m, new Out(f));
        return f[0] != 0;
    }

    /**
     * Gives a basis of the derivations of the octonions.
     *
     * @return the 14 derivation matrices, 64 numbers each
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] derivationBasis() {
        double[] o = new double[896];
        run("derivation_basis", new Out(o));
        double[][] r = new double[14][];
        for (int i = 0; i < r.length; i++) {
            r[i] = java.util.Arrays.copyOfRange(o, i * 64, (i + 1) * 64);
        }
        return r;
    }

    /**
     * Gives the automorphism of a triple.
     *
     * @param u 8 numbers
     * @return the automorphism matrix, 64 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] automorphismFromTriple(double[] u) {
        need("u", 0, u.length, 8);
        double[] o = new double[64];
        run("automorphism_from_triple", u, new Out(o));
        return o;
    }

    /**
     * Gives the three matrices of the triality of u.
     *
     * @param u 8 numbers
     * @return the three triality matrices, 64 numbers each
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[][] trialityMatrices(double[] u) {
        need("u", 0, u.length, 8);
        double[] o = new double[192];
        run("triality_matrices", u, new Out(o));
        double[][] r = new double[3][];
        for (int i = 0; i < r.length; i++) {
            r[i] = java.util.Arrays.copyOfRange(o, i * 64, (i + 1) * 64);
        }
        return r;
    }

    /**
     * Tests the triality identity for u, x and y.
     *
     * @param u 8 numbers
     * @param x 8 numbers
     * @param y 8 numbers
     * @return true when the identity holds
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean trialityIdentityHolds(double[] u, double[] x, double[] y) {
        need("u", 0, u.length, 8);
        need("x", 1, x.length, 8);
        need("y", 2, y.length, 8);
        int[] f = new int[1];
        run("triality_identity_holds", u, x, y, new Out(f));
        return f[0] != 0;
    }

    /**
     * Gives the derivation of the octonions that is made by a and b.
     *
     * @param a 8 numbers
     * @param b 8 numbers
     * @return the derivation matrix, 64 numbers, row by row
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] derivationMatrixI64(long[] a, long[] b) {
        need("a", 0, a.length, 8);
        need("b", 1, b.length, 8);
        long[] o = new long[64];
        run("derivation_matrix_i64", a, b, new Out(o));
        return o;
    }

    /**
     * Tests whether a matrix is a derivation of the octonions.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return true when m is a derivation
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isDerivationI64(long[] m) {
        need("m", 0, m.length, 64);
        int[] f = new int[1];
        run("is_derivation_i64", m, new Out(f));
        return f[0] != 0;
    }

    /**
     * Tests whether a matrix is an automorphism of the octonions.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return true when m is an automorphism
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean isAutomorphismI64(long[] m) {
        need("m", 0, m.length, 64);
        int[] f = new int[1];
        run("is_automorphism_i64", m, new Out(f));
        return f[0] != 0;
    }

    /**
     * Gives a basis of the derivations of the octonions.
     *
     * @return the 14 derivation matrices, 64 numbers each
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] derivationBasisI64() {
        long[] o = new long[896];
        run("derivation_basis_i64", new Out(o));
        long[][] r = new long[14][];
        for (int i = 0; i < r.length; i++) {
            r[i] = java.util.Arrays.copyOfRange(o, i * 64, (i + 1) * 64);
        }
        return r;
    }

    /**
     * Gives the automorphism of a triple.
     *
     * @param u 8 numbers
     * @return the automorphism matrix, 64 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[] automorphismFromTripleI64(long[] u) {
        need("u", 0, u.length, 8);
        long[] o = new long[64];
        run("automorphism_from_triple_i64", u, new Out(o));
        return o;
    }

    /**
     * Gives the three matrices of the triality of u.
     *
     * @param u 8 numbers
     * @return the three triality matrices, 64 numbers each
     * @throws AlgebrasException when the library rejects an input
     */
    public static long[][] trialityMatricesI64(long[] u) {
        need("u", 0, u.length, 8);
        long[] o = new long[192];
        run("triality_matrices_i64", u, new Out(o));
        long[][] r = new long[3][];
        for (int i = 0; i < r.length; i++) {
            r[i] = java.util.Arrays.copyOfRange(o, i * 64, (i + 1) * 64);
        }
        return r;
    }

    /**
     * Tests the triality identity for u, x and y.
     *
     * @param u 8 numbers
     * @param x 8 numbers
     * @param y 8 numbers
     * @return true when the identity holds
     * @throws AlgebrasException when the library rejects an input
     */
    public static boolean trialityIdentityHoldsI64(long[] u, long[] x, long[] y) {
        need("u", 0, u.length, 8);
        need("x", 1, x.length, 8);
        need("y", 2, y.length, 8);
        int[] f = new int[1];
        run("triality_identity_holds_i64", u, x, y, new Out(f));
        return f[0] != 0;
    }

    /**
     * Gives the size of the failure of the derivation rule.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return the defect (no unit)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double derivationDefect(double[] m) {
        need("m", 0, m.length, 64);
        double[] o = new double[1];
        run("derivation_defect", m, new Out(o));
        return o[0];
    }

    /**
     * Gives the size of the failure of the automorphism rule.
     *
     * @param m a matrix of 8 by 8, row by row: 64 numbers
     * @return the defect (no unit)
     * @throws AlgebrasException when the library rejects an input
     */
    public static double automorphismDefect(double[] m) {
        need("m", 0, m.length, 64);
        double[] o = new double[1];
        run("automorphism_defect", m, new Out(o));
        return o[0];
    }

    /**
     * Gives the automorphism of a float triple.
     *
     * @param u 8 numbers
     * @param tol the tolerance
     * @return the automorphism matrix, 64 numbers
     * @throws AlgebrasException when the library rejects an input
     */
    public static double[] automorphismFromTripleFloat(double[] u, double tol) {
        need("u", 0, u.length, 8);
        double[] o = new double[64];
        run("automorphism_from_triple_float", u, tol, new Out(o));
        return o;
    }

    /**
     * Gives the exponential of a derivation.
     *
     * @param d a derivation matrix, 64 numbers
     * @return the exponential matrix and its defect
     * @throws AlgebrasException when the library rejects an input
     */
    public static ExpDerivation expDerivation(double[] d) {
        need("d", 0, d.length, 64);
        double[] m = new double[64];
        double[] e = new double[1];
        run("exp_derivation", d, new Out(m), new Out(e));
        return new ExpDerivation(m, e[0]);
    }
}
