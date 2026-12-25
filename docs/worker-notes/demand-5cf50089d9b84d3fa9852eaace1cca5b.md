Start: read state, continue task from head 10e01bdc; check what's done per language.
Java: added methods in Algebras.java, RotationTest, CoverageTest exact list; next: csharp, xll, cobol, docs
csharp: AlgebrasExact.cs + Program.cs tests written; building/testing
csharp tests pass; next xll, cobol, docs
xll: added 9 UDFs in udf_exact.h + checks; syntax check; XLL _U forms and ratio_inverse not offered (doc on page)
cobol: README names ratio_inverse (128-bit not alignable); tests/language_coverage.rs written
docs done; running xll harness under wine
final: java/csharp/xll tests pass, wine harness 110 regs 0 failures; open: XLL _U forms, XLL cd_mul etc., COBOL extra exact fns
