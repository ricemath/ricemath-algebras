# Specification note: algebraic number coefficients

Row `ALGEBRAS-ALGEBRAIC-NUMBER-COEFFICIENTS-RS`. This crate's `spec/*.yaml` checks cover only public function modules, so this note holds the row's citations (the type module `big` is private and has no yaml spec).

Citations (each with `read:` and the way the row got it):

- Task text of the row, equations for the field polynomial `x^4 - 2 (a + b) x^2 + (a - b)^2` and for `sqrt(a) = (t^2 + a - b) / (2 t)`, `sqrt(b) = (t^2 - a + b) / (2 t)`: read: via; via: the task text of this row. Mark: derived (the task text says "derived for this text"); tested by their squares in `tests/algebraic.rs`.
- Sturm sequence (count of real roots in an interval), Euclid and extended Euclid methods for polynomials over `Q`, interval halving: read: none; locator: missing. Written from the definitions; no library code was read.
- Reference values: Python `fractions` in `tools/oracle/gen_algebraic.py` (route S); sympy and mpmath were not available and are not used.
- The octonion norm identity `N(ab) = N(a) N(b)` (route P: `tests/algebraic.rs`): read: none; locator: missing.
