Imports RiceMath.Algebras

Module Example
    Sub Main()
        Dim complex As SByte() = {CSByte(-1)}
        Dim product As Double() = Algebras.Mul(complex, {1.0, 2.0}, {3.0, 4.0})
        Console.WriteLine("(1 + 2i)(3 + 4i) = [" & String.Join(", ", product) & "]")
        Try
            Algebras.Inverse(complex, {0.0, 0.0})
        Catch e As AlgebrasException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("message: " & e.Message)
        End Try
    End Sub
End Module
