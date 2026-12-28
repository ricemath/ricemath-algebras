Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Algebras

' A plain test program. It returns a non-zero exit code when a check fails.
' It calls the C# assembly from Visual Basic: one call of each form, with the data
' that the C# tests replay.
Module Program
    Private ReadOnly Failures As New List(Of String)
    Private Const Eps As Double = 2.220446049250313E-16

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then Failures.Add(what)
    End Sub

    Private Function Elem(s As String) As Double()
        Return s.Split(";"c).Select(Function(v) Double.Parse(v, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Spaced(s As String) As Double()
        Return s.Split(" "c).Select(Function(v) Double.Parse(v, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function RepoRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_algebras.h"))
            Dim parent As String = Path.GetDirectoryName(dir)
            If parent Is Nothing Then Throw New InvalidOperationException("repository root not found")
            dir = parent
        End While
        Return dir
    End Function

    Private Function Lines(path As String) As IEnumerable(Of String())
        Return File.ReadLines(path).
            Where(Function(l) l.Length > 0 AndAlso l(0) <> "#"c AndAlso Not l.StartsWith("function" & vbTab, StringComparison.Ordinal)).
            Select(Function(l) l.Split(vbTab(0)))
    End Function

    ' Form: numbers only (arrays of Double), replay of values.tsv.
    Private Sub ReplayValues(repo As String)
        Dim rows As Integer = 0
        For Each f As String() In Lines(Path.Combine(repo, "tests", "fixtures", "values.tsv"))
            If f(4) <> "-" Then Continue For
            Dim sig As SByte() = {}
            If f(2) <> "-" AndAlso Not f(2).EndsWith(":"c, StringComparison.Ordinal) Then
                sig = f(2).Substring(f(2).IndexOf(":"c) + 1).Split(","c).Select(Function(x) SByte.Parse(x, CultureInfo.InvariantCulture)).ToArray()
            End If
            Dim a As Double()() = f(3).Split("|"c).Select(AddressOf Elem).ToArray()
            Dim got As Double()
            Select Case f(0)
                Case "mul" : got = Algebras.Mul(sig, a(0), a(1))
                Case "conj" : got = Algebras.Conj(sig, a(0))
                Case "norm" : got = {Algebras.Norm(sig, a(0))}
                Case "inverse" : got = Algebras.Inverse(sig, a(0))
                Case "div_right" : got = Algebras.DivRight(sig, a(0), a(1))
                Case "exp" : got = Algebras.Exp(sig, a(0))
                Case "dual_sin" : got = Algebras.DualSin(a(0))
                Case Else : Continue For
            End Select
            Dim want As Double() = Elem(f(5))
            Dim scale As Double() = Elem(f(6))
            Dim k As Double = Double.Parse(f(7), CultureInfo.InvariantCulture)
            Dim ok As Boolean = got.Length = want.Length
            For i As Integer = 0 To want.Length - 1
                If Not ok Then Exit For
                ok = Math.Abs(got(i) - want(i)) <= k * Eps * scale(i)
            Next
            Check(ok, "replay " & f(0) & " " & f(1))
            rows += 1
        Next
        Check(rows > 50, "replayed rows: " & rows.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: Single arrays, replay of large.tsv at the tolerance of the C# test (1e-3).
    Private Sub ReplaySingle(repo As String)
        Dim rows As Integer = 0
        For Each f As String() In Lines(Path.Combine(repo, "tests", "fixtures", "large.tsv"))
            If f(0) <> "mul_large" Then Continue For
            Dim g As SByte() = f(3).Split(" "c).Select(Function(x) SByte.Parse(x, CultureInfo.InvariantCulture)).ToArray()
            Dim a32 As Single() = Spaced(f(4)).Select(Function(x) CSng(x)).ToArray()
            Dim b32 As Single() = Spaced(f(5)).Select(Function(x) CSng(x)).ToArray()
            Dim want As Double() = Spaced(f(6))
            Dim got32 As Single() = Algebras.MulLarge(g, a32, b32)
            Check(got32.Length = want.Length, "mul_large f32 length")
            For i As Integer = 0 To Math.Min(got32.Length, want.Length) - 1
                Check(Math.Abs(got32(i) - want(i)) <= 0.001, "mul_large f32")
            Next
            rows += 1
        Next
        Check(rows > 0, "single rows replayed")
    End Sub

    ' Form: structure or record. Rotation rows give arrays; BasisProduct is a structure.
    Private Sub ReplayRotation(repo As String)
        Dim rows As Integer = 0
        For Each f As String() In Lines(Path.Combine(repo, "tests", "fixtures", "rotation.tsv"))
            Dim given As String() = f(1).Split("|"c)
            Dim got As Double()
            Select Case f(0)
                Case "rotate" : got = Algebras.Rotate(Elem(given(0)), Elem(given(1)))
                Case "rotation_to_matrix" : got = Algebras.RotationToMatrix(Elem(given(0)))
                Case "from_axis_angle" : got = Algebras.FromAxisAngle(Elem(given(0)), Double.Parse(given(1), CultureInfo.InvariantCulture))
                Case Else : Continue For
            End Select
            Dim want As Double() = Elem(f(2))
            Dim scale As Double() = Elem(f(4))
            Dim k As Double = Double.Parse(f(5), CultureInfo.InvariantCulture)
            Check(got.Length = want.Length, "rotation length " & f(0))
            For i As Integer = 0 To Math.Min(got.Length, want.Length) - 1
                Check(Math.Abs(got(i) - want(i)) <= k * Eps * scale(i), "rotation " & f(0))
            Next
            rows += 1
        Next
        Check(rows >= 15, "rotation rows")
        Check(Algebras.BasisProduct({CSByte(-1)}, New UIntPtr(1UL), New UIntPtr(1UL)) = New BasisProduct(CSByte(-1), 0UL), "basis product i*i = -1")
    End Sub

    ' Form: measured number with a covariance.
    Private Sub MeasuredNumber()
        Dim zero As Double() = New Double(3) {}
        Dim mu As UncertainResult = Algebras.MulU({CSByte(-1)}, {1.0, 2.0}, zero, {3.0, 4.0}, zero)
        Check(Math.Abs(mu.Value(0) + 5) < 0.000000000000001 AndAlso Math.Abs(mu.Value(1) - 10) < 0.000000000000001 AndAlso mu.Covariance.Length = 4, "mul_u")
    End Sub

    ' Form: rejected input; the exception has the kind and the field.
    Private Sub Rejected()
        Dim complex As SByte() = {CSByte(-1)}
        Dim thrown As Boolean = False
        Try
            Algebras.Mul(complex, {1.0}, {1.0, 2.0})
        Catch e As AlgebrasException
            thrown = True
            Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = "a" AndAlso e.ArgumentPosition >= 0 AndAlso e.Message.Length > 0, "wrong length: " & e.ToString())
        End Try
        Check(thrown, "a wrong length is rejected")
        thrown = False
        Try
            Algebras.Cross7({1.0}, {2.0})
        Catch e As AlgebrasException
            thrown = True
            Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Expected.GetValueOrDefault() = 7 AndAlso e.Found.GetValueOrDefault() = 1, "cross7: " & e.ToString())
        End Try
        Check(thrown, "cross7 length is rejected")
        thrown = False
        Try
            Algebras.Inverse(complex, {0.0, 0.0})
        Catch e As AlgebrasException
            thrown = True
            Check(e.Kind = ErrorKind.NoValue, "inverse of zero: " & e.ToString())
        End Try
        Check(thrown, "the inverse of zero is rejected")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames(repo As String)
        Dim page As String = File.ReadAllText(Path.Combine(repo, "vb", "README.md"))
        Dim names As List(Of String) = Regex.Matches(page, "^### (\w+)\s*$", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Check(names.Count > 100, "the page names the functions: " & names.Count.ToString(CultureInfo.InvariantCulture))
        Dim have As New HashSet(Of String)(GetType(Algebras).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        For Each n As String In names
            Check(have.Contains(n), "the page names " & n & ", the assembly has no such method")
        Next
    End Sub

    Function Main() As Integer
        Dim repo As String = RepoRoot()
        ReplayValues(repo)
        ReplaySingle(repo)
        ReplayRotation(repo)
        MeasuredNumber()
        Rejected()
        PageNames(repo)
        If Failures.Count > 0 Then
            For Each f As String In Failures.Take(40)
                Console.Error.WriteLine("FAIL: " & f)
            Next
            Return 1
        End If
        Console.WriteLine("Visual Basic tests passed")
        Return 0
    End Function
End Module
