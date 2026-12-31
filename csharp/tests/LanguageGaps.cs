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
            ["quaternion_mul"] = Algebras.QuaternionMul([0.7310585786, -1.2345678901, 0.3183008862, 2.2360679775], [-0.2718281828, 0.5772156649, -1.6180339887, 0.1414213562]),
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
}
