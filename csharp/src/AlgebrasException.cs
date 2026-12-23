namespace RiceMath.Algebras;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but the result does not exist.</summary>
    NoValue = 2,

    /// <summary>A pointer argument is null.</summary>
    NullPointer = 3,

    /// <summary>The library had an internal error.</summary>
    Panic = 4,

    /// <summary>An error kind that this version does not know.</summary>
    UnknownError = 5,
}

/// <summary>The sign and the index of the product of two basis elements.</summary>
/// <param name="Sign">The sign, -1 or 1.</param>
/// <param name="Index">The index of the basis element of the product.</param>
public readonly record struct BasisProduct(sbyte Sign, ulong Index);

/// <summary>A call that the C library rejects. It holds the error kind and the fields of the error detail.</summary>
public sealed class AlgebrasException : Exception
{
    /// <summary>Initializes a new instance of the <see cref="AlgebrasException"/> class.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="argumentPosition">The position of the argument at fault, or -1.</param>
    /// <param name="field">The name of the argument at fault.</param>
    /// <param name="reason">The reason.</param>
    public AlgebrasException(ErrorKind kind, int argumentPosition, string field, string reason)
        : base(Format(kind, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the position of the argument at fault, or -1 when the library names none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>Gets the name of the argument at fault; empty when the library names none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected number, when the library gives one.</summary>
    public ulong? Expected { get; init; }

    /// <summary>Gets the number that was found, when the library gives one.</summary>
    public ulong? Found { get; init; }

    /// <summary>Gets the index, when the library gives one.</summary>
    public ulong? Index { get; init; }

    /// <summary>Gets the expected value, when the library gives one.</summary>
    public double? ExpectedValue { get; init; }

    /// <summary>Gets the value that was found, when the library gives one.</summary>
    public double? FoundValue { get; init; }

    private static string Format(ErrorKind kind, string field, string reason)
    {
        var name = kind switch
        {
            ErrorKind.InvalidInput => "INVALID_INPUT",
            ErrorKind.NoValue => "NO_VALUE",
            ErrorKind.NullPointer => "NULL_POINTER",
            ErrorKind.Panic => "PANIC",
            _ => "UNKNOWN_ERROR",
        };
        return field.Length == 0 ? $"{name}: {reason}" : $"{name}: {reason} ({field})";
    }
}
