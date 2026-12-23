using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

/// <summary>The functions of the library, as static methods over the C library ricemath_algebras_capi.</summary>
public static unsafe partial class Algebras
{
    internal const string VariableName = "RICEMATH_ALGEBRAS_LIB";

    private static readonly nint Spare = (nint)NativeMemory.AllocZeroed(16);

    static Algebras()
    {
        NativeLibrary.SetDllImportResolver(typeof(Algebras).Assembly, Resolve);
    }

    /// <summary>Gives the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
    }

    /// <summary>Gives the sign and the index of the basis product e_i e_j.</summary>
    /// <param name="gammas">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="i">The index of the first basis element.</param>
    /// <param name="j">The index of the second basis element.</param>
    /// <returns>The sign and the index of the product.</returns>
    public static BasisProduct BasisProduct(ReadOnlySpan<sbyte> gammas, nuint i, nuint j)
    {
        sbyte sign = 0;
        nuint index = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* gp = gammas)
        {
            code = Native.BasisProduct(Nz(gp), (nuint)gammas.Length, i, j, &sign, &index, &d);
        }

        Check(code, in d);
        return new BasisProduct(sign, index);
    }

    /// <summary>Lists the two-term zero-divisor pairs of the algebra.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <returns>The pairs, each an array of 6 numbers [i, j, s, k, l, t].</returns>
    public static sbyte[][] TwoTermZeroDivisors(ReadOnlySpan<sbyte> sig)
    {
        nuint count = 0;
        var d = default(Detail);
        sbyte probe = 0;
        int code;
        fixed (sbyte* sp = sig)
        {
            code = Native.TwoTermZeroDivisors(Nz(sp), (nuint)sig.Length, &probe, 0, &count, &d);
        }

        Check(code, in d);
        var n = (int)count;
        var flat = new sbyte[Math.Max(1, n) * 6];
        fixed (sbyte* sp = sig)
        fixed (sbyte* op = flat)
        {
            code = Native.TwoTermZeroDivisors(Nz(sp), (nuint)sig.Length, op, count, &count, &d);
        }

        Check(code, in d);
        var pairs = new sbyte[n][];
        for (var r = 0; r < n; r++)
        {
            pairs[r] = flat.AsSpan(r * 6, 6).ToArray();
        }

        return pairs;
    }

    private static int Dim(ReadOnlySpan<sbyte> sig) => 1 << Math.Min(sig.Length, 7);

    private static T* Nz<T>(T* p)
        where T : unmanaged
    {
        return p == null ? (T*)Spare : p;
    }

    private static void CheckLength(string name, int position, int found, int expected)
    {
        if (found != expected)
        {
            throw new AlgebrasException(ErrorKind.InvalidInput, position, name, $"the length must be {expected}")
            {
                Expected = (ulong)expected,
                Found = (ulong)found,
            };
        }
    }

    private static void Check(int code, in Detail detail)
    {
        if (code == 0)
        {
            return;
        }

        var d = detail;
        var kind = (code & 255) switch
        {
            1 => ErrorKind.InvalidInput,
            2 => ErrorKind.NoValue,
            3 => ErrorKind.NullPointer,
            4 => ErrorKind.Panic,
            _ => ErrorKind.UnknownError,
        };
        var set = d.Set;
        var field = Marshal.PtrToStringUTF8((nint)d.Field) ?? string.Empty;
        var reason = Marshal.PtrToStringUTF8((nint)d.Reason) ?? string.Empty;
        throw new AlgebrasException(kind, (code >> 8) - 1, field, reason)
        {
            Expected = (set & 1) != 0 ? d.Expected : null,
            Found = (set & 2) != 0 ? d.Found : null,
            Index = (set & 4) != 0 ? d.Index : null,
            ExpectedValue = (set & 8) != 0 ? d.ExpectedValue : null,
            FoundValue = (set & 16) != 0 ? d.FoundValue : null,
        };
    }

    private static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_algebras_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_algebras_capi.dylib" : "libricemath_algebras_capi.so";
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        var file = FileName();
        var given = Environment.GetEnvironmentVariable(VariableName);
        if (!string.IsNullOrEmpty(given) && NativeLibrary.TryLoad(given, out var handle))
        {
            return handle;
        }

        string[] folders =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
            AppContext.BaseDirectory,
        ];
        foreach (var folder in folders)
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, file), out handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            $"The C library was not found. Set the environment variable {VariableName} to the path of the file {file}.");
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
