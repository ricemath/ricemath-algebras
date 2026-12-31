using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.Algebras;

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

        var normalized = Algebras.RatioNew(6, -4);
        check(normalized == new Ratio(-3, 2), "ratio sign and reduction");
        check(Algebras.BigRatioNormalize("6/-4") == "-3/2", "big ratio sign and reduction");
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
