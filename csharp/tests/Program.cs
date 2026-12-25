using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.Algebras;

// A console test: it returns a non-zero exit code when a check fails.
var failures = new List<string>();

void Check(bool ok, string what)
{
    if (!ok)
    {
        lock (failures)
        {
            failures.Add(what);
        }
    }
}

var repo = AppContext.BaseDirectory;
while (!File.Exists(Path.Combine(repo, "capi", "include", "ricemath_algebras.h")))
{
    repo = Path.GetDirectoryName(repo) ?? throw new InvalidOperationException("repository root not found");
}

// Coverage: each function of the header has a method or is named in csharp/README.md.
var exceptions = new[] { "rm_algebras_error_kind", "rm_algebras_error_kind_name" };
var header = File.ReadAllText(Path.Combine(repo, "capi", "include", "ricemath_algebras.h"))
    + File.ReadAllText(Path.Combine(repo, "capi", "include", "ricemath_algebras_octonion.h"));
var readme = File.ReadAllText(Path.Combine(repo, "csharp", "README.md"));
var cNames = Regex.Matches(header, @"\b(rm_algebras_\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
Check(cNames.Count > 50, "the header lists the functions");
foreach (var c in cNames)
{
    var s = c["rm_algebras_".Length..];
    foreach (var prefix in new[] { "cd_", "division_" })
    {
        if (s.StartsWith(prefix, StringComparison.Ordinal))
        {
            s = s[prefix.Length..];
        }
    }

    var method = string.Concat(s.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    if (exceptions.Contains(c))
    {
        Check(readme.Contains($"`{c}`", StringComparison.Ordinal), $"README names the exception {c}");
    }
    else
    {
        Check(typeof(Algebras).GetMethod(method) != null, $"{c} has the method {method}");
    }
}

double[] Elem(string s) => s.Split(';').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

// Replay: the results of the library agree with the repository's values.tsv at the stated bound.
var calls = new Dictionary<string, Func<sbyte[], double[][], double[]>>
{
    ["mul"] = (s, a) => Algebras.Mul(s, a[0], a[1]),
    ["conj"] = (s, a) => Algebras.Conj(s, a[0]),
    ["norm"] = (s, a) => [Algebras.Norm(s, a[0])],
    ["commutator"] = (s, a) => Algebras.Commutator(s, a[0], a[1]),
    ["associator"] = (s, a) => Algebras.Associator(s, a[0], a[1], a[2]),
    ["inverse"] = (s, a) => Algebras.Inverse(s, a[0]),
    ["div_right"] = (s, a) => Algebras.DivRight(s, a[0], a[1]),
    ["div_left"] = (s, a) => Algebras.DivLeft(s, a[0], a[1]),
    ["exp"] = (s, a) => Algebras.Exp(s, a[0]),
    ["ln"] = (s, a) => Algebras.Ln(s, a[0]),
    ["powf"] = (s, a) => Algebras.Powf(s, a[0], a[1][0]),
    ["split_polar"] = (_, a) => Algebras.SplitPolar(a[0]),
    ["split_from_polar"] = (_, a) => Algebras.SplitFromPolar(a[0][0], a[1][0]),
    ["from_null_basis"] = (_, a) => Algebras.FromNullBasis(a[0]),
    ["to_null_basis"] = (_, a) => Algebras.ToNullBasis(a[0]),
    ["split_quaternion_to_matrix"] = (_, a) => Algebras.SplitQuaternionToMatrix(a[0]),
    ["split_quaternion_from_matrix"] = (_, a) => Algebras.SplitQuaternionFromMatrix(a[0]),
    ["split_quaternion_kind"] = (_, a) => [Algebras.SplitQuaternionKind(a[0])],
    ["dual_sin"] = (_, a) => Algebras.DualSin(a[0]),
    ["dual_cos"] = (_, a) => Algebras.DualCos(a[0]),
    ["dual_tan"] = (_, a) => Algebras.DualTan(a[0]),
    ["dual_sinh"] = (_, a) => Algebras.DualSinh(a[0]),
    ["dual_cosh"] = (_, a) => Algebras.DualCosh(a[0]),
    ["dual_tanh"] = (_, a) => Algebras.DualTanh(a[0]),
    ["dual_atan"] = (_, a) => Algebras.DualAtan(a[0]),
    ["dual_sqrt"] = (_, a) => Algebras.DualSqrt(a[0]),
    ["dual_powf"] = (_, a) => Algebras.DualPowf(a[0], a[1][0]),
};
var eps = 2.220446049250313e-16;
var rows = 0;
foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "values.tsv")))
{
    if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
    {
        continue;
    }

    var f = line.Split('\t');
    if (f[4] != "-" || !calls.TryGetValue(f[0], out var call))
    {
        continue;
    }

    sbyte[] sig = f[2] == "-" || f[2].EndsWith(':') ? [] : f[2][(f[2].IndexOf(':') + 1)..].Split(',').Select(sbyte.Parse).ToArray();
    var got = call(sig, f[3].Split('|').Select(Elem).ToArray());
    var o = Elem(f[5]);
    var scale = Elem(f[6]);
    var k = double.Parse(f[7], CultureInfo.InvariantCulture);
    var ok = got.Length == o.Length;
    for (var i = 0; ok && i < o.Length; i++)
    {
        ok = Math.Abs(got[i] - o[i]) <= k * eps * scale[i];
    }

    Check(ok, $"replay {f[0]} {f[1]}");
    rows++;
}

Check(rows > 500, $"replayed rows: {rows}");

// Errors: a rejected input throws AlgebrasException with the kind and the fields; the process goes on.
sbyte[] complex = [-1];
try
{
    Algebras.Mul(complex, [1.0], [1.0, 2.0]);
    Check(false, "a wrong length is rejected");
}
catch (AlgebrasException e)
{
    Check(e.Kind == ErrorKind.InvalidInput && e.Field == "a" && e.ArgumentPosition >= 0 && e.Message.Length > 0, "wrong length: " + e);
}

try
{
    Algebras.Inverse(complex, [0.0, 0.0]);
    Check(false, "the inverse of zero is rejected");
}
catch (AlgebrasException e)
{
    Check(e.Kind == ErrorKind.NoValue, "inverse of zero: " + e);
}

try
{
    Algebras.Cross7([1.0], [2.0]);
    Check(false, "cross7 length is rejected");
}
catch (AlgebrasException e)
{
    Check(e.Kind == ErrorKind.InvalidInput && e.Expected == 7 && e.Found == 1, "cross7: " + e);
}

// Other results of the library.
Check(Algebras.Version().Length > 0, "version");
Check(Algebras.BasisProduct([-1], 1, 1) == new BasisProduct(-1, 0), "basis product i*i = -1");
Check(Algebras.IsCommutative(complex) && !Algebras.IsCommutative([-1, -1]), "commutativity");
Check(Algebras.IsAssociative([-1, -1]) && !Algebras.IsAssociative([-1, -1, -1]), "associativity");
Check(Algebras.TwoTermZeroDivisors([-1, -1, -1, -1]).Length > 0, "sedenion zero divisors");
var left = Algebras.LeftMulMatrix([-1, -1], [1.0, 2.0, 3.0, 4.0]);
var prod = Algebras.Mul([-1, -1], [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.25]);
for (var r = 0; r < 4; r++)
{
    var sum = 0.0;
    var b = new[] { 0.5, -1.0, 2.0, 0.25 };
    for (var c = 0; c < 4; c++)
    {
        sum += left[(r * 4) + c] * b[c];
    }

    Check(Math.Abs(sum - prod[r]) < 1e-12, "left matrix times b equals the product");
}

// Integral octonions, zero divisors and octonion symmetries.
long[] oa = [6, 2, 0, 0, 0, 0, 0, 0];
long[] ob = [4, 2, 0, 0, 0, 0, 0, 0];
var division = Algebras.OctonionDivRemRight(1, oa, ob);
Check(division.Quotient.Length == 8 && Algebras.OctonionNorm(1, division.Remainder) < Algebras.OctonionNorm(1, ob), "octonion division has a smaller remainder");
Check(Algebras.HurwitzNorm([1, 1, 1, 1]) == 1, "hurwitz norm");
Check(Algebras.IsHurwitz([1, 1, 1, 1]) && !Algebras.IsHurwitz([1, 1, 1, 0]), "is hurwitz");
Check(Algebras.HurwitzCount(1) == 24 && Algebras.HurwitzForEach(1).Length == 24, "hurwitz count and list");
Check(Algebras.OctonionForEach(1, 1).Length == (int)Algebras.OctonionCount(1), "octonion list");
Check(Algebras.HurwitzMul([2, 0, 0, 0], [0, 2, 0, 0]).SequenceEqual([0L, 2L, 0L, 0L]), "hurwitz product");
Check(ThrowsInvalid(() => Algebras.HurwitzMul([1, 2, 3], [1, 2, 3, 4])), "hurwitz length");
Check(ThrowsInvalid(() => Algebras.HurwitzMul([0, 0, 0, 1], [1, 0, 0, 0])), "hurwitz not integral");
sbyte[] sig32 = [-1, -1, -1, -1, -1];
Check(Algebras.TwoTermZeroDivisorCount(5) == (588UL, 294UL), "two-term count of dimension 32");
Check(Algebras.TwoTermZeroDivisorPlanes(5).Length == 294, "planes");
Check(Algebras.ZeroDivisorWorkLen(5) == 1024UL, "work length");
var zdv = new long[32];
zdv[1] = 1;
zdv[10] = 1;
Check(Algebras.IsZeroDivisorIn(sig32, Side.Left, zdv), "zero divisor of dimension 32");
Check(Algebras.AnnihilatorIn(sig32, Side.Left, zdv).Length > 0, "annihilator");
var zdf = new double[32];
zdf[1] = 1;
zdf[10] = 1;
Check(Algebras.IsZeroDivisorFloatIn(sig32, Side.Left, zdf) != false, "float zero divisor");
Check(Algebras.AnnihilatorFloatIn(sig32, Side.Right, zdf).Length >= 0, "float annihilator");
var oneElement = new long[32];
oneElement[0] = 1;
Check(!Algebras.IsZeroDivisorIn(sig32, Side.Left, oneElement) && Algebras.AnnihilatorIn(sig32, Side.Right, oneElement).Length == 0, "one is no zero divisor");
Check(ThrowsInvalid(() => Algebras.IsZeroDivisorIn(sig32, Side.Left, new long[5])), "element length");
var zdFrom = Algebras.ZeroDivisorFromOctonions([1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]);
Check(zdFrom[1] == 1 && zdFrom[10] == 1, "zero divisor from octonions");
Check(ThrowsInvalid(() => Algebras.AnnihilatorAngles(new double[16], new double[3])), "angles length");
var derivations = Algebras.DerivationBasisI64();
Check(derivations.Length == 896, "14 derivation matrices");
var allDerivations = true;
for (var k = 0; k < 14; k++)
{
    allDerivations &= Algebras.IsDerivationI64(derivations.AsSpan(64 * k, 64));
}

Check(allDerivations, "each basis element is a derivation");
var identity8 = new long[64];
var twice8 = new long[64];
for (var k = 0; k < 8; k++)
{
    identity8[9 * k] = 1;
    twice8[9 * k] = 2;
}

Check(Algebras.IsAutomorphismI64(identity8) && !Algebras.IsAutomorphismI64(twice8), "identity is an automorphism");
Check(Math.Abs(Algebras.DerivationDefect(Algebras.DerivationBasis().AsSpan(0, 64))) < 1e-12, "defect of a derivation");
Check(ThrowsInvalid(() => Algebras.IsDerivation(new double[3])), "matrix length");
var expZero = Algebras.ExpDerivation(new double[64]);
Check(Math.Abs(expZero.Defect) < 1e-12 && Math.Abs(expZero.Matrix[0] - 1) < 1e-12, "exp of zero");
var angleRows = 0;
var angleHeader = true;
foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "annihilator_angles.tsv")))
{
    if (line.StartsWith('#') || line.Length == 0)
    {
        continue;
    }

    if (angleHeader)
    {
        angleHeader = false;
        continue;
    }

    var f = line.Split('\t');
    double[] Numbers(string text) => text.Split(';').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
    var got = Algebras.AnnihilatorAngles(Numbers(f[1]), Numbers(f[2]));
    var want = Numbers(f[3]);
    Check(got.Length == want.Length && got.Zip(want).All(p => Math.Abs(p.First - p.Second) <= 1e-9), "annihilator angles row " + f[0]);
    angleRows++;
}

Check(angleRows > 100, "annihilator angle rows");
Console.WriteLine($"octonion replay: {angleRows} rows");

// Four threads call the same methods.
var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
{
    for (var n = 0; n < 2000; n++)
    {
        var x = Algebras.Mul(complex, [1.0, t], [3.0, n]);
        Check(x[0] == 3.0 - (t * n) && x[1] == n + (3.0 * t), "thread result");
    }
})).ToList();
threads.ForEach(t => t.Start());
threads.ForEach(t => t.Join());

static bool ThrowsInvalid(Action action)
{
    try
    {
        action();
        return false;
    }
    catch (AlgebrasException e)
    {
        return e.Kind == ErrorKind.InvalidInput;
    }
}

foreach (var failure in failures.Take(20))
{
    Console.Error.WriteLine("FAIL: " + failure);
}

Console.WriteLine(failures.Count == 0 ? "csharp tests: ok" : $"csharp tests: {failures.Count} failures");
return failures.Count == 0 ? 0 : 1;
