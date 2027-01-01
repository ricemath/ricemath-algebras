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
var numberForms = File.ReadAllText(Path.Combine(repo, "capi", "include", "number_forms.inc"));
var exactHeader = File.ReadAllText(Path.Combine(repo, "capi", "include", "ricemath_algebras_exact.h"));
// Functions of ricemath_algebras_exact.h that the package must have; the test names a missing one.
var exactRequired = new[]
{
    "ratio_inverse", "big_ratio_quotient", "interval_mul", "interval_norm", "rotate", "rotation_to_matrix",
    "from_axis_angle", "angle_between", "slerp", "split_octonion_mul", "octonion_table_product", "rotate_u",
    "compose_u", "inverse_rotation_u", "mul_u",
};
foreach (var c in exactRequired)
{
    Check(exactHeader.Contains($"rm_algebras_{c}(", StringComparison.Ordinal), $"the exact header declares {c}");
    var method = string.Concat(c.Replace("octonion_table", "table").Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    Check(typeof(Algebras).GetMethod(method) != null, $"rm_algebras_{c} has the method {method}");
}

var readme = File.ReadAllText(Path.Combine(repo, "csharp", "README.md"));
var cNames = Regex.Matches(header, @"\b(rm_algebras_\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
Check(cNames.Count > 100, "the headers list the functions");
foreach (var c in cNames)
{
    // The forms of this language come with its own task; preserve all existing name checks.
    if (numberForms.Contains(c + "(", StringComparison.Ordinal))
    {
        continue;
    }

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

// Integral octonions: a division with remainder, and exact products.
{
    long[] da = [10, 4, 2, 6, 0, 0, 0, 0];
    long[] db = [4, 2, 0, 0, 0, 0, 0, 0];
    var ex = Algebras.OctonionDivRemRight(1, da, db);
    Check(ex.Quotient.SequenceEqual(new long[] { 5, -1, -1, 3, 0, 0, 0, 0 }), "the README example: quotient");
    Check(ex.Remainder.SequenceEqual(new long[] { -1, 1, 1, -1, 0, 0, 0, 0 }), "the README example: remainder");
    foreach (var right in new[] { true, false })
    {
        var d = right ? Algebras.OctonionDivRemRight(1, da, db) : Algebras.OctonionDivRemLeft(1, da, db);
        Check(Algebras.OctonionNorm(1, d.Remainder) < Algebras.OctonionNorm(1, db), "the remainder is smaller than the divisor");
        var back = right ? Algebras.IntegralOctonionMul(1, d.Quotient, db) : Algebras.IntegralOctonionMul(1, db, d.Quotient);
        Check(Algebras.IsIntegralOctonion(1, back), "the product is integral");
    }

    Check(Algebras.IsHurwitz([1, 1, 1, 1]) && !Algebras.IsHurwitz([1, 1, 1, 0]), "hurwitz test");
    Check(Algebras.HurwitzNorm([1, 1, 1, 1]) == 1, "hurwitz norm");
    Check(Algebras.HurwitzCount(1) == 24 && Algebras.HurwitzForEach(1).Length == 24, "hurwitz count and list");
    Check(Algebras.HurwitzUnit(0).Length == 4 && Algebras.OctonionUnit(1, 0).Length == 8, "units");
    Check(Algebras.HurwitzMul([2, 0, 0, 0], [0, 2, 0, 0]).SequenceEqual(new long[] { 0, 2, 0, 0 }), "hurwitz product");
    Check(Algebras.OctonionCount(1) == (ulong)Algebras.OctonionForEach(1, 1).Length, "octonion count and list");
    Check(Algebras.HurwitzNearest([1.0, 0, 0, 0]).Length == 4, "hurwitz nearest");
    Check(Algebras.HurwitzNearestExact([1, 0, 0, 0], [1, 1, 1, 1]).Length == 4, "hurwitz nearest exact");
    Check(Algebras.OctonionNearest(1, [1.0, 0, 0, 0, 0, 0, 0, 0]).Length == 8, "octonion nearest");
    Check(Algebras.OctonionNearestExact(1, [1, 0, 0, 0, 0, 0, 0, 0], [1, 1, 1, 1, 1, 1, 1, 1]).Length == 8, "octonion nearest exact");
    Check(Algebras.HurwitzDivRemRight([6, 2, 0, 0], [2, 2, 0, 0]).Quotient.Length == 4, "hurwitz right division");
    Check(Algebras.HurwitzDivRemLeft([6, 2, 0, 0], [2, 2, 0, 0]).Remainder.Length == 4, "hurwitz left division");
    try
    {
        Algebras.HurwitzMul([1, 2, 3], [2, 0, 0, 0]);
        Check(false, "length error");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput && e.Field == "a", "length error " + e);
    }

    try
    {
        Algebras.HurwitzMul([0, 0, 0, 1], [2, 0, 0, 0]);
        Check(false, "not integral");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput, "not integral " + e);
    }

    // Zero divisors of dimension 32.
    sbyte[] sig5 = [-1, -1, -1, -1, -1];
    var cnt = Algebras.TwoTermZeroDivisorCount(5);
    Check(cnt.Elements == 588 && cnt.Planes == 294, "two-term count of dimension 32");
    Check(Algebras.TwoTermZeroDivisorPlanes(5).Length == 294, "planes");
    Check(Algebras.ZeroDivisorWorkLen(5) == 1024, "work length");
    var v = new long[32];
    v[1] = 1;
    v[10] = 1;
    Check(Algebras.IsZeroDivisorIn(sig5, "left", v), "zero divisor of dimension 32");
    var ann = Algebras.AnnihilatorIn(sig5, "left", v);
    Check(ann.Length == 8, "the README example: 8 annihilator rows");
    Check(ann.Length > 0 && ann[0].Length == 32, "annihilator rows");
    var vf = new double[32];
    vf[1] = 1;
    vf[10] = 1;
    Check(Algebras.IsZeroDivisorFloatIn(sig5, "left", vf) ?? true, "float zero divisor");
    Check(Algebras.AnnihilatorFloatIn(sig5, "left", vf).Length == ann.Length, "float annihilator");
    Check(Algebras.ZeroDivisorFromOctonions([1.0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0]).Length == 16, "from octonions");
    try
    {
        Algebras.IsZeroDivisorIn(sig5, "up", v);
        Check(false, "side error");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput && e.Field == "side", "side error " + e);
    }

    // Octonion symmetries.
    var basis = Algebras.DerivationBasis();
    Check(basis.Length == 14 && basis.All(m => Algebras.IsDerivation(m)), "derivation basis");
    Check(Algebras.DerivationDefect(basis[0]) < 1e-12 && Algebras.AutomorphismDefect(new double[64]) >= 0, "defects");
    var ibasis = Algebras.DerivationBasisI64();
    Check(ibasis.Length == 14 && Algebras.IsDerivationI64(ibasis[0]) && !Algebras.IsAutomorphismI64(ibasis[0]), "exact derivation basis");
    Check(!Algebras.IsAutomorphism(basis[0]), "a derivation is no automorphism");
    var e0 = Algebras.ExpDerivation(new double[64]);
    Check(e0.Defect < 1e-12 && Math.Abs(e0.Matrix[0] - 1) < 1e-12, "exp of zero");
    var dm = Algebras.DerivationMatrix([1.0, 0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0, 0]);
    Check(dm.Length == 64 && Algebras.DerivationMatrixI64([1, 0, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0, 0]).Length == 64, "derivation matrix");
    var triple = new double[24];
    triple[1] = triple[10] = triple[20] = 1;
    Check(Algebras.IsAutomorphism(Algebras.AutomorphismFromTriple(triple)), "automorphism from triple");
    Check(Algebras.AutomorphismFromTripleFloat(triple, 1e-9).Length == 64, "automorphism from float triple");
    Check(Algebras.TrialityMatrices(triple).Length == 3, "triality matrices");
    Check(Algebras.TrialityIdentityHolds(triple, [1.0, 0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0, 0]), "triality identity");
    var itriple = new long[24];
    itriple[1] = itriple[10] = itriple[20] = 1;
    Check(Algebras.IsAutomorphismI64(Algebras.AutomorphismFromTripleI64(itriple)), "exact automorphism from triple");
    Check(Algebras.TrialityMatricesI64(itriple).Length == 3, "exact triality matrices");
    Check(Algebras.TrialityIdentityHoldsI64(itriple, [1, 0, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0, 0]), "exact triality identity");
    try
    {
        Algebras.IsDerivation(new double[10]);
        Check(false, "matrix length");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput, "matrix length " + e);
    }

    // Replay of annihilator_angles.tsv.
    var angleRows = 0;
    foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "annihilator_angles.tsv")).Where(l => l.Length > 0 && l[0] != '#').Skip(1))
    {
        var f = line.Split('\t');
        var got = Algebras.AnnihilatorAngles(Elem(f[1]), Elem(f[2]));
        var want = Elem(f[3]);
        Check(got.Length == 4 && want.Length == 4, "angles length " + f[0]);
        for (var i = 0; i < 4; i++)
        {
            Check(Math.Abs(got[i] - want[i]) <= 1e-9, $"angle {f[0]}[{i}]");
        }

        angleRows++;
    }

    Check(angleRows > 100, "annihilator angle replay rotRows");
}

// New functions: rotation fixture replay, one result of each other function, one invalid input of each.
{
    var rotRows = 0;
    foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "rotation.tsv")).Where(l => l.Length > 0 && l[0] != '#').Skip(1))
    {
        var f = line.Split('\t');
        var given = f[1].Split('|');
        double[] got;
        switch (f[0])
        {
            case "rotate": got = Algebras.Rotate(Elem(given[0]), Elem(given[1])); break;
            case "rotation_to_matrix": got = Algebras.RotationToMatrix(Elem(given[0])); break;
            case "from_axis_angle": got = Algebras.FromAxisAngle(Elem(given[0]), double.Parse(given[1], CultureInfo.InvariantCulture)); break;
            default: continue;
        }

        rotRows++;
        var want = Elem(f[2]);
        var scale = Elem(f[4]);
        var k = double.Parse(f[5], CultureInfo.InvariantCulture);
        Check(got.Length == want.Length, "rotation length " + f[0]);
        for (var i = 0; i < Math.Min(got.Length, want.Length); i++)
        {
            Check(Math.Abs(got[i] - want[i]) <= k * 2.220446049250313e-16 * scale[i], $"{f[0]}[{i}] {got[i]} {want[i]}");
        }
    }

    Check(rotRows >= 15, "rotation replay rotRows");
    double[] id = [1, 0, 0, 0];
    var q = Algebras.FromAxisAngle([0, 0, 1], Math.PI / 2);
    double[] c9 = new double[9];
    Check(Algebras.AngleBetween(id, id) == 0 && Math.Abs(Algebras.AngleBetween(id, q) - Math.PI / 2) < 1e-12, "angle between");
    Check(Math.Abs(Algebras.Slerp(id, q, 0)[0] - 1) < 1e-15, "slerp at 0");
    Check(Algebras.SplitOctonionMul([1, 0, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0, 0])[1] == 1, "split octonion product");
    Check(Math.Abs(Algebras.ComposeU(id, c9, q, c9).Value[3] - q[3]) < 1e-15, "compose_u");
    Check(Math.Abs(Algebras.InverseRotationU(q, c9).Value[3] + q[3]) < 1e-15, "inverse_rotation_u");
    Check(Math.Abs(Algebras.RotateU(id, c9, [1, 2, 3], c9).Value[1] - 2) < 1e-15, "rotate_u");
    var mu = Algebras.MulU([-1], [1, 2], new double[4], [3, 4], new double[4]);
    Check(Math.Abs(mu.Value[0] + 5) < 1e-15 && Math.Abs(mu.Value[1] - 10) < 1e-15 && mu.Covariance.Length == 4, "mul_u");
    var im = Algebras.IntervalMul([-1], [new(1, 1), new(2, 2)], [new(3, 3), new(4, 4)]);
    Check(im[0].Lo <= -5 && im[0].Hi >= -5 && im[1].Lo <= 10 && im[1].Hi >= 10, "interval_mul");
    var inorm = Algebras.IntervalNorm([-1], [new(3, 3), new(4, 4)]);
    Check(inorm.Lo <= 25 && inorm.Hi >= 25, "interval_norm");
    Check(Algebras.BigRatioQuotient("1/2", "3/4") == "2/3", "big_ratio_quotient");
    var ri = Algebras.RatioInverse(-2, 6);
    Check(ri.Num == -3 && ri.Den == 1, "ratio_inverse");
    var tp = Algebras.TableProduct(0, 1, 2);
    Check(Math.Abs(tp.Sign) == 1 && tp.Index < 8, "table_product");

    void Fails(Action act, ErrorKind? kind, string what)
    {
        try
        {
            act();
            Check(false, what + " did not throw");
        }
        catch (AlgebrasException e)
        {
            Check(kind == null || e.Kind == kind, what + " " + e.Kind);
        }
    }

    Fails(() => Algebras.Rotate(new double[3], new double[3]), ErrorKind.InvalidInput, "rotate");
    Fails(() => Algebras.RotationToMatrix(new double[3]), ErrorKind.InvalidInput, "rotation_to_matrix");
    Fails(() => Algebras.FromAxisAngle(new double[2], 1), ErrorKind.InvalidInput, "from_axis_angle");
    Fails(() => Algebras.AngleBetween(new double[3], id), ErrorKind.InvalidInput, "angle_between");
    Fails(() => Algebras.Slerp(id, new double[3], 0.5), ErrorKind.InvalidInput, "slerp");
    Fails(() => Algebras.ComposeU(id, new double[3], id, c9), ErrorKind.InvalidInput, "compose_u");
    Fails(() => Algebras.InverseRotationU(id, new double[3]), ErrorKind.InvalidInput, "inverse_rotation_u");
    Fails(() => Algebras.RotateU(id, c9, new double[2], c9), ErrorKind.InvalidInput, "rotate_u");
    Fails(() => Algebras.SplitOctonionMul(new double[7], new double[8]), null, "split_octonion_mul");
    Fails(() => Algebras.MulU([-1], new double[3], new double[4], new double[2], new double[4]), ErrorKind.InvalidInput, "mul_u");
    Fails(() => Algebras.IntervalMul([-1], [new(2, 1), new(0, 0)], [new(1, 1), new(1, 1)]), null, "interval_mul");
    Fails(() => Algebras.IntervalNorm([-1], [new(1, 1)]), null, "interval_norm");
    Fails(() => Algebras.BigRatioQuotient("1", "0"), ErrorKind.NoValue, "big_ratio_quotient");
    Fails(() => Algebras.RatioInverse(0, 1), ErrorKind.NoValue, "ratio_inverse");
    Fails(() => Algebras.TableProduct(0, 8, 0), ErrorKind.InvalidInput, "table_product");

    // Large-dimension fixture replay (f64 and f32) and invalid input check.
    var largeRows = 0;
    foreach (var raw in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "large.tsv")))
    {
        if (raw.Length == 0 || raw[0] == '#' || raw.StartsWith("function\t", StringComparison.Ordinal))
        {
            continue;
        }

        var f = raw.Split('\t');
        var fn = f[0];
        if (fn == "large_work_len")
        {
            var n = 1 << int.Parse(f[1], CultureInfo.InvariantCulture);
            var want = int.Parse(f[6], CultureInfo.InvariantCulture);
            Check(Algebras.LargeWorkLen(n) == want, "large_work_len " + f[1]);
        }
        else
        {
            var g = f[3].Split(' ').Select(x => sbyte.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            if (fn == "large_fast_multiplication_count")
            {
                Check(Algebras.LargeFastMultiplicationCount(g) == ulong.Parse(f[6], CultureInfo.InvariantCulture), fn);
            }
            else if (fn == "large_multiplication_count")
            {
                Check(Algebras.LargeMultiplicationCount(g) == ulong.Parse(f[6], CultureInfo.InvariantCulture), fn);
            }
            else if (fn == "norm_large")
            {
                var a = f[4].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                var a32 = a.Select(x => (float)x).ToArray();
                var want = double.Parse(f[6], CultureInfo.InvariantCulture);
                Check(Math.Abs(Algebras.NormLarge(g, a) - want) <= 1e-9, "norm_large");
                Check(Math.Abs(Algebras.NormLarge(g, a32) - want) <= 1e-3, "norm_large f32");
            }
            else if (fn == "conj_large")
            {
                var a = f[4].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                var a32 = a.Select(x => (float)x).ToArray();
                var want = f[6].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                var got = Algebras.ConjLarge(g, a);
                var got32 = Algebras.ConjLarge(g, a32);
                for (var i = 0; i < want.Length; i++)
                {
                    Check(Math.Abs(got[i] - want[i]) <= 1e-9, "conj_large");
                    Check(Math.Abs(got32[i] - want[i]) <= 1e-3, "conj_large f32");
                }
            }
            else
            {
                var a = f[4].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                var b = f[5].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                var a32 = a.Select(x => (float)x).ToArray();
                var b32 = b.Select(x => (float)x).ToArray();
                var want = f[6].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                double[] got = fn == "mul_large" ? Algebras.MulLarge(g, a, b) : fn == "mul_large_fast" ? Algebras.MulLargeFast(g, a, b) : Algebras.MulLargeDirect(g, a, b);
                float[] got32 = fn == "mul_large" ? Algebras.MulLarge(g, a32, b32) : fn == "mul_large_fast" ? Algebras.MulLargeFast(g, a32, b32) : Algebras.MulLargeDirect(g, a32, b32);
                for (var i = 0; i < want.Length; i++)
                {
                    Check(Math.Abs(got[i] - want[i]) <= 1e-9, fn);
                    Check(Math.Abs(got32[i] - want[i]) <= 1e-3, fn + " f32");
                }
            }
        }

        largeRows++;
    }

    Check(largeRows == 162, "large replay rows");
    Fails(() => Algebras.MulLarge([0], [1, 2], [3, 4]), ErrorKind.InvalidInput, "mul_large bad gamma");
    Fails(() => Algebras.LargeMultiplicationCount([]), ErrorKind.InvalidInput, "large_multiplication_count empty");
}

// Replay of the exact division and determinant rows, and the uncertain quotient.
{
    static Ratio R(string text)
    {
        var p = text.Split('/');
        return new Ratio(Int128.Parse(p[0], CultureInfo.InvariantCulture), Int128.Parse(p[1], CultureInfo.InvariantCulture));
    }

    static Ratio[] V(string text) => text.Split(';').Select(x => R(x.Split(',')[0])).ToArray();

    var exactRows = 0;
    foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "coefficients.tsv")).Where(l => l.Length > 0 && l[0] != '#').Skip(1))
    {
        var f = line.Split('\t');
        if (f[1] != "0" || f[0] == "mul")
        {
            continue;
        }

        sbyte[] sig = f[2] == "-" ? [] : f[2].Split(',').Select(sbyte.Parse).ToArray();
        var a = V(f[3]);
        var b = V(f[4]);
        try
        {
            var got = f[0] switch
            {
                "inverse_exact" => Algebras.InverseExact(sig, b),
                "div_right_exact" => Algebras.DivRightExact(sig, a, b),
                _ => Algebras.DivLeftExact(sig, a, b),
            };
            Check(f[5] != "NoValue" && got.SequenceEqual(V(f[5])), "exact " + line);
        }
        catch (AlgebrasException e)
        {
            Check(f[5] == "NoValue" && e.Kind == ErrorKind.NoValue, "exact error " + line);
        }

        exactRows++;
    }

    Check(exactRows > 20, "exact rows");
    var sedenionRows = 0;
    foreach (var line in File.ReadLines(Path.Combine(repo, "tests", "fixtures", "sedenion.tsv")).Where(l => l.Length > 0 && l[0] != '#').Skip(1))
    {
        var f = line.Split('\t');
        if (f[0] is not ("zero_divisor_quartic" or "left_determinant"))
        {
            continue;
        }

        var v = f[3].Split(';').Select(x => new Ratio(Int128.Parse(x, CultureInfo.InvariantCulture), 1)).ToArray();
        var got = f[0] == "left_determinant" ? Algebras.LeftDeterminant(v) : Algebras.ZeroDivisorQuartic(v);
        Check(got == new Ratio(Int128.Parse(f[5], CultureInfo.InvariantCulture), 1), "sedenion " + line);
        sedenionRows++;
    }

    Check(sedenionRows > 10, "sedenion rows");
    var two = new Ratio[] { new(1, 2), new(3, 1) };
    Check(Algebras.AssociatorExact(new sbyte[] { -1 }, two, two, two)[0].Num == 0, "associator_exact");
    try
    {
        Algebras.LeftDeterminant(new Ratio[3]);
        Check(false, "short sedenion");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput, "short sedenion kind");
    }

    try
    {
        Algebras.InverseExact(new sbyte[] { -1 }, new Ratio[] { new(0, 1), new(0, 1) });
        Check(false, "zero inverse");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.NoValue, "zero inverse kind");
    }

    sbyte[] q = [-1, -1];
    double[] qa = [1, 2, 3, 4];
    double[] qb = [0.5, -1, 2, 0.25];
    var zero = new double[16];
    foreach (var r in new[] { Algebras.DivRightU(q, qa, zero, qb, zero), Algebras.DivLeftU(q, qa, zero, qb, zero) })
    {
        Check(r.Covariance.All(c => BitConverter.DoubleToInt64Bits(c) == 0), "zero covariance");
    }

    var ev = Algebras.EvaluateU([], [0, 0, -1], [[2.0]], [[0.25]]);
    Check(Math.Abs(ev.Value[0] - 4.0) < 1e-12 && Math.Abs(ev.Covariance[0] - 4.0) < 1e-9, "evaluate_u");
    try
    {
        Algebras.EvaluateU([], [-1], [[2.0]], [[0.25]]);
        Check(false, "bad steps");
    }
    catch (AlgebrasException e)
    {
        Check(e.Kind == ErrorKind.InvalidInput, "bad steps kind");
    }
}

LanguageGaps.Run(repo, Check);

foreach (var failure in failures.Take(20))
{
    Console.Error.WriteLine("FAIL: " + failure);
}

Console.WriteLine(failures.Count == 0 ? "csharp tests: ok" : $"csharp tests: {failures.Count} failures");
return failures.Count == 0 ? 0 : 1;

internal static class LanguageGaps
{
    // Given the requested C entry points, when reflected, then each has a public C# method.
    internal static void Run(string repo, Action<bool, string> check)
    {
        string[] names = ["AssociatorInterval", "BalancedBracketing", "BigRatioNormalize", "BracketingCount", "BracketingLength", "CheckExpression", "ConjInterval", "EvaluateInterval", "FromEuler", "FromRotationVector", "IntervalInverse", "LeftBracketing", "MeanRotation", "NextBracketing", "ProductAllOrdersInterval", "QuaternionMul", "RatioNew", "RightBracketing", "RotationFromMatrix", "ToAxisAngle", "ToEuler", "ToRotationVector"];
        foreach (var name in names)
        {
            check(typeof(Algebras).GetMethod(name) != null, "language gap method " + name);
        }

        Replay(repo, check);
        ExpressionsAndIntervals(repo, check);
        Errors(check);
    }

    // Given generated plain API rows, when the C# conversions run, then their values agree.
    private static void Replay(string repo, Action<bool, string> check)
    {
        double[] q = [0.18257418584, 0.36514837167, 0.54772255751, 0.73029674334];
        double[] angles = [0.31, -0.27, 0.19];
        var axis = Algebras.ToAxisAngle(q);
        var euler = Algebras.ToEuler(q, 0);
        var calls = new Dictionary<string, double[]>
        {
            ["rotation_from_matrix"] = Algebras.RotationFromMatrix(Algebras.RotationToMatrix(q)),
            ["to_axis_angle"] = [.. axis.Axis, axis.Angle],
            ["from_rotation_vector"] = Algebras.FromRotationVector(angles),
            ["to_rotation_vector"] = Algebras.ToRotationVector(q),
            ["from_euler"] = Algebras.FromEuler(angles, 0),
            ["to_euler"] = euler.Angles,
            ["mean_rotation"] = Algebras.MeanRotation([0.5, 0.5, 0.5, 0.5, .. q], [0.3, 0.7]),
            ["quaternion_mul"] = Algebras.QuaternionMul([0.7310585786, -1.2345678901, 0.3183008862, 2.2360679775], [-0.4142135624, 0.5772156649, 1.6180339887, -0.6931481806]),
        };
        var rows = 0;
        foreach (var line in File.ReadLines(Path.Combine(repo, "tests/data/plain_api.tsv")))
        {
            var fields = line.Split('\t');
            var name = fields[0].Split(' ')[0];
            if (!calls.TryGetValue(name, out var got))
            {
                continue;
            }

            var text = fields[1].Replace("Ok", "", StringComparison.Ordinal);
            var want = Regex.Matches(text, @"[-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?").Select(m => double.Parse(m.Value, CultureInfo.InvariantCulture)).ToArray();
            check(got.Length == want.Length && got.Zip(want).All(p => Math.Abs(p.First - p.Second) < 1e-13), "plain replay " + name);
            rows++;
        }

        check(rows == calls.Count, "all gap plain replay rows found");
        check(!euler.Gimbal, "plain replay to_euler flag");
    }
    // Given generated interval inputs, when replayed and combined, then all expression bounds agree.
    private static void ExpressionsAndIntervals(string repo, Action<bool, string> check)
    {
        Interval[] a = [new(0.31, 0.37), new(-0.77, -0.71), new(1.13, 1.19), new(0.29, 0.31)];
        Interval[] b = [new(-0.53, -0.5), new(0.19, 0.23), new(0.83, 0.89), new(-1.07, -1.01)];
        sbyte[] sig = [-1, -1];
        var inverse = Algebras.IntervalInverse(sig, a);
        var row = File.ReadLines(Path.Combine(repo, "tests/data/plain_api.tsv")).Single(l => l.StartsWith("inverse_interval ", StringComparison.Ordinal)).Split('\t')[1];
        var bounds = Regex.Matches(row, @"(?:lo|hi): ([-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)").Select(m => double.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture)).ToArray();
        check(bounds.Length == inverse.Length * 2, "interval replay bounds found");
        for (var i = 0; i < inverse.Length && bounds.Length == inverse.Length * 2; i++)
        {
            check(Math.Abs(inverse[i].Lo - bounds[2 * i]) < 1e-14 && Math.Abs(inverse[i].Hi - bounds[(2 * i) + 1]) < 1e-14, "interval inverse replay");
        }

        var conj = Algebras.ConjInterval(sig, a);
        check(conj[0] == a[0] && conj[1] == new Interval(-a[1].Hi, -a[1].Lo), "conjugate bounds");
        var product = Algebras.IntervalMul(sig, a, b);
        var evaluated = Algebras.EvaluateInterval(sig, [0, 1, -1], [.. a, .. b], 2);
        check(product.SequenceEqual(evaluated), "evaluate multiplication bounds");
        check(Algebras.ProductAllOrdersInterval(sig, [.. a, .. b], 2).SequenceEqual(product), "all orders two factors");
        var assoc = Algebras.AssociatorInterval(sig, a, b, a);
        var residual = Algebras.EvaluateInterval(sig, [0, 1, -1, 0, -1, 0, 1, 0, -1, -1, -3], [.. a, .. b], 2);
        check(assoc.SequenceEqual(residual), "associator expression bounds");
        check(Algebras.EvaluateInterval(sig, [0, -5], a, 1).SequenceEqual(conj), "evaluate conjugate");
        check(Algebras.EvaluateInterval(sig, [0, -6], a, 1).SequenceEqual(inverse), "evaluate inverse");
        for (nuint n = 1; n <= 8; n++)
        {
            var word = Algebras.RightBracketing(n);
            var length = Algebras.BracketingLength(n);
            check((nuint)word.Length == length && length == (2 * n) - 1, "bracketing length");
            check(Algebras.CheckExpression(Algebras.BalancedBracketing(n), n) > 0, "balanced expression");
            ulong count = 1;
            while (Algebras.NextBracketing(word))
            {
                check(Algebras.CheckExpression(word, n) > 0, "next expression");
                count++;
            }

            check(count == Algebras.BracketingCount(n), "Catalan walk");
            check(word.SequenceEqual(Algebras.LeftBracketing(n)), "last bracketing is left");
            var last = word.ToArray();
            check(!Algebras.NextBracketing(word) && last.SequenceEqual(word), "last bracketing unchanged");
        }

        // Replay the generated rows for every remaining entry point, including postfix step codes.
        int[] next = [0, 1, 2, -1, -1];
        check(Algebras.NextBracketing(next), "next bracketing replay advances");
        var ratio = Algebras.RatioNew(6, -4);
        var replay = new Dictionary<string, double[]>
        {
            ["bracketing_length"] = [(double)Algebras.BracketingLength(4)],
            ["bracketing_count"] = [Algebras.BracketingCount(4)],
            ["check_expression"] = [(double)Algebras.CheckExpression([0, 1, -1], 2)],
            ["left_bracketing"] = Algebras.LeftBracketing(4).Select(x => (double)x).ToArray(),
            ["right_bracketing"] = Algebras.RightBracketing(4).Select(x => (double)x).ToArray(),
            ["balanced_bracketing"] = Algebras.BalancedBracketing(4).Select(x => (double)x).ToArray(),
            ["next_bracketing"] = next.Select(x => (double)x).ToArray(),
            ["conj_interval"] = conj.SelectMany(x => new[] { x.Lo, x.Hi }).ToArray(),
            ["inverse_interval"] = inverse.SelectMany(x => new[] { x.Lo, x.Hi }).ToArray(),
            ["associator_interval"] = assoc.SelectMany(x => new[] { x.Lo, x.Hi }).ToArray(),
            ["evaluate_interval"] = evaluated.SelectMany(x => new[] { x.Lo, x.Hi }).ToArray(),
            ["product_all_orders_interval"] = Algebras.ProductAllOrdersInterval(sig, [.. a, .. b], 2).SelectMany(x => new[] { x.Lo, x.Hi }).ToArray(),
            ["ratio_new"] = [(double)ratio.Num, (double)ratio.Den],
        };
        var replayed = 0;
        foreach (var line in File.ReadLines(Path.Combine(repo, "tests/data/plain_api.tsv")))
        {
            var fields = line.Split('\t');
            var name = fields[0].Split(' ')[0];
            if (name == "big_ratio_normalize")
            {
                check(fields[1] == "Ok(\"" + Algebras.BigRatioNormalize("-6/4") + "\")", "big ratio normalize replay");
                replayed++;
                continue;
            }

            if (!replay.TryGetValue(name, out var got))
            {
                continue;
            }

            double[] want;
            if (name is "left_bracketing" or "right_bracketing" or "balanced_bracketing" or "next_bracketing")
            {
                want = Regex.Matches(fields[1], @"Input\((\d+)\)|Mul").Select(m => m.Value == "Mul" ? -1.0 : double.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture)).ToArray();
            }
            else
            {
                want = Regex.Matches(fields[1], @"[-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?").Select(m => double.Parse(m.Value, CultureInfo.InvariantCulture)).ToArray();
            }

            check(got.Length == want.Length && got.Zip(want).All(p => Math.Abs(p.First - p.Second) < 1e-13), "gap plain replay " + name);
            replayed++;
        }

        check(replayed == replay.Count + 1, "all expression and ratio replay rows found");
        var normalized = Algebras.RatioNew(6, -4);
        check(normalized == new Ratio(-3, 2), "ratio sign and reduction");
        check(Algebras.BigRatioNormalize("-6/4") == "-3/2", "big ratio sign and reduction");
        check(Algebras.BigRatioNormalize("0/7") == "0/1", "big ratio zero");
        var large = "12345678901234567890123456789012345678901234567890";
        check(Algebras.BigRatioNormalize(large + "/" + large) == "1/1", "big ratio exceeds Int128");
    }

    // Given invalid inputs at every new entry point, when called, then they raise the binding error.
    private static void Errors(Action<bool, string> check)
    {
        Action[] calls = [
            () => Algebras.RatioNew(1, 0),
            () => Algebras.BigRatioNormalize("1/0"),
            () => Algebras.BigRatioNormalize("1\0junk"),
            () => Algebras.BracketingLength(0),
            () => Algebras.BracketingLength(nuint.MaxValue),
            () => Algebras.BracketingCount(0),
            () => Algebras.BracketingCount(1000),
            () => Algebras.LeftBracketing(0),
            () => Algebras.RightBracketing(0),
            () => Algebras.BalancedBracketing(0),
            () => Algebras.CheckExpression([0, -1], 1),
            () => Algebras.CheckExpression([], 0),
            () => Algebras.NextBracketing(new int[] { 0, -1 }),
            () => Algebras.NextBracketing([]),
            () => Algebras.ConjInterval([-1], []),
            () => Algebras.IntervalInverse([], [new(0, 0)]),
            () => Algebras.AssociatorInterval([], [new(2, 1)], [new(1, 1)], [new(1, 1)]),
            () => Algebras.EvaluateInterval([], [0], [], 1),
            () => Algebras.ProductAllOrdersInterval([], [], 0),
            () => Algebras.QuaternionMul([], []),
            () => Algebras.RotationFromMatrix(new double[8]),
            () => Algebras.ToAxisAngle([]),
            () => Algebras.FromRotationVector([]),
            () => Algebras.ToRotationVector([]),
            () => Algebras.FromEuler([0, 0, 0], 12),
            () => Algebras.ToEuler([1, 0, 0, 0], -1),
            () => Algebras.MeanRotation([], []),
            () => Algebras.MeanRotation([1, 0, 0], [1]),
        ];
        foreach (var call in calls)
        {
            try
            {
                call();
                check(false, "gap invalid input rejected: " + call.Method.Name);
            }
            catch (AlgebrasException e)
            {
                check(e.Kind is ErrorKind.InvalidInput or ErrorKind.NoValue, "gap error kind");
                check(e.Reason.Length > 0, "gap error reason");
            }
        }
    }

}
