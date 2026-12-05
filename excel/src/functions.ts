import { AlgebrasError, STATUS } from "../../wasm/js/algebras.js";
import { call, engine } from "./engine.ts";

function index(value: number, name: string, dimension: number): number {
  if (!Number.isSafeInteger(value) || value < 0 || value >= dimension) {
    throw new AlgebrasError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "must be an integer in 0..dimension",
    );
  }
  return value;
}

/**
 * Multiply two basis elements.
 * @customfunction BASIS_PRODUCT
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param i Dimensionless integer basis index, 0 through dimension minus one.
 * @param j Dimensionless integer basis index, 0 through dimension minus one.
 * @returns Dimensionless row: sign (-1, 0 or 1), index.
 */
export function basis_product(sig: number[][], i: number, j: number): number[][] {
  return call((): number[][] => {
    const gammas = sig.flat();
    const result = engine().f64.basisProduct(
      gammas,
      index(i, "i", 2 ** gammas.length),
      index(j, "j", 2 ** gammas.length),
    );
    return [[result.sign, result.index]];
  });
}

/**
 * Multiply two algebra elements.
 * @customfunction MUL
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param a Finite algebra coordinates, exactly dimension entries, read row by row.
 * @param b Finite algebra coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients, in the product of the input units.
 */
export function mul(sig: number[][], a: number[][], b: number[][]): number[][] {
  return call((): number[][] =>
    engine()
      .f64.cdMul(sig.flat(), a.flat(), b.flat())
      .map((x: number): number[] => [x]),
  );
}

/**
 * Conjugate an algebra element.
 * @customfunction CONJ
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param a Finite algebra coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients, in the input coefficient units.
 */
export function conj(sig: number[][], a: number[][]): number[][] {
  return call((): number[][] =>
    engine()
      .f64.cdConj(sig.flat(), a.flat())
      .map((x: number): number[] => [x]),
  );
}

/**
 * Compute the scalar quadratic norm.
 * @customfunction NORM
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param a Finite algebra coordinates, exactly dimension entries, read row by row.
 * @returns Scalar norm, in squared coefficient units; may be negative or zero.
 */
export function norm(sig: number[][], a: number[][]): number {
  return call((): number => engine().f64.cdNorm(sig.flat(), a.flat()));
}

function column(values: readonly number[]): number[][] {
  return values.map((value): number[] => [value]);
}

function dualRow(value: { readonly value: number; readonly derivative: number }): number[][] {
  return [[value.value, value.derivative]];
}

/** Compute the two-sided inverse.
 * @customfunction INVERSE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Reciprocal input units.
 */
export function inverse(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.divisionInverse(sig.flat(), a.flat())));
}

/** Compute a times the inverse of b.
 * @customfunction DIV_RIGHT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Input a units divided by input b units.
 */
export function div_right(sig: number[][], a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.divisionDivRight(sig.flat(), a.flat(), b.flat())));
}

/** Compute the inverse of b times a.
 * @customfunction DIV_LEFT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Input a units divided by input b units.
 */
export function div_left(sig: number[][], a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.divisionDivLeft(sig.flat(), a.flat(), b.flat())));
}

/** Compute a b minus b a.
 * @customfunction COMMUTATOR
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Product of input units.
 */
export function commutator(sig: number[][], a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.divisionCommutator(sig.flat(), a.flat(), b.flat())));
}

/** Compute (a b) c minus a (b c).
 * @customfunction ASSOCIATOR
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @param c Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Product of input units.
 */
export function associator(
  sig: number[][],
  a: number[][],
  b: number[][],
  c: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.divisionAssociator(sig.flat(), a.flat(), b.flat(), c.flat())),
  );
}

/** Compute the left Moufang defect.
 * @customfunction MOUFANG_LEFT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param x Finite coordinates, exactly dimension entries, read row by row.
 * @param y Finite coordinates, exactly dimension entries, read row by row.
 * @param z Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Input x units times y units times squared z units.
 */
export function moufang_left(
  sig: number[][],
  x: number[][],
  y: number[][],
  z: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.divisionMoufangLeft(sig.flat(), x.flat(), y.flat(), z.flat())),
  );
}

/** Compute the right Moufang defect.
 * @customfunction MOUFANG_RIGHT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param x Finite coordinates, exactly dimension entries, read row by row.
 * @param y Finite coordinates, exactly dimension entries, read row by row.
 * @param z Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Input x units times y units times squared z units.
 */
export function moufang_right(
  sig: number[][],
  x: number[][],
  y: number[][],
  z: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.divisionMoufangRight(sig.flat(), x.flat(), y.flat(), z.flat())),
  );
}

/** Compute the middle Moufang defect.
 * @customfunction MOUFANG_MIDDLE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param x Finite coordinates, exactly dimension entries, read row by row.
 * @param y Finite coordinates, exactly dimension entries, read row by row.
 * @param z Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Input x units times y units times squared z units.
 */
export function moufang_middle(
  sig: number[][],
  x: number[][],
  y: number[][],
  z: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.divisionMoufangMiddle(sig.flat(), x.flat(), y.flat(), z.flat())),
  );
}

/** Compute the algebra exponential.
 * @customfunction EXP
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Dimensionless finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Dimensionless coefficients.
 */
export function exp(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.exp(sig.flat(), a.flat())));
}

/** Compute the principal algebra logarithm.
 * @customfunction LN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Dimensionless finite coordinates, exactly dimension entries, read row by row.
 * @returns Column of dimension coefficients. Dimensionless coefficients.
 */
export function ln(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.ln(sig.flat(), a.flat())));
}

/** Sine with a forward derivative.
 * @customfunction DUAL_SIN
 * @param x Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_sin(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualSin(x.flat())));
}

/** Cosine with a forward derivative.
 * @customfunction DUAL_COS
 * @param x Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_cos(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualCos(x.flat())));
}

/** Tangent with a forward derivative.
 * @customfunction DUAL_TAN
 * @param x Finite [a,b], a in radians, away from poles; b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_tan(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualTan(x.flat())));
}

/** Hyperbolic sine with a forward derivative.
 * @customfunction DUAL_SINH
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_sinh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualSinh(x.flat())));
}

/** Hyperbolic cosine with a forward derivative.
 * @customfunction DUAL_COSH
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_cosh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualCosh(x.flat())));
}

/** Hyperbolic tangent with a forward derivative.
 * @customfunction DUAL_TANH
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_tanh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualTanh(x.flat())));
}

/** Inverse tangent with a forward derivative.
 * @customfunction DUAL_ATAN
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Value in radians and scaled tangent.
 */
export function dual_atan(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAtan(x.flat())));
}

/** Square root with a forward derivative.
 * @customfunction DUAL_SQRT
 * @param x Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Square-root input units and scaled tangent.
 */
export function dual_sqrt(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualSqrt(x.flat())));
}

/** Real power with a forward derivative.
 * @customfunction DUAL_POWF
 * @param x Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row.
 * @param p Finite dimensionless real exponent.
 * @returns Row [value, derivative]. Input units raised to p and scaled tangent.
 */
export function dual_powf(x: number[][], p: number): number[][] {
  return call(() => dualRow(engine().f64.dualPowf(x.flat(), p)));
}

/** Inverse sine with a forward derivative.
 * @customfunction DUAL_ASIN
 * @param x Finite dimensionless [a,b], |a| < 1, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Value in radians and scaled tangent.
 */
export function dual_asin(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAsin(x.flat())));
}

/** Inverse cosine with a forward derivative.
 * @customfunction DUAL_ACOS
 * @param x Finite dimensionless [a,b], |a| < 1, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Value in radians and scaled tangent.
 */
export function dual_acos(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAcos(x.flat())));
}

/** Inverse hyperbolic sine with a forward derivative.
 * @customfunction DUAL_ASINH
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_asinh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAsinh(x.flat())));
}

/** Inverse hyperbolic cosine with a forward derivative.
 * @customfunction DUAL_ACOSH
 * @param x Finite dimensionless [a,b], a > 1, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_acosh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAcosh(x.flat())));
}

/** Inverse hyperbolic tangent with a forward derivative.
 * @customfunction DUAL_ATANH
 * @param x Finite dimensionless [a,b], |a| < 1, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_atanh(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualAtanh(x.flat())));
}

/** Exponential minus one with a forward derivative.
 * @customfunction DUAL_EXP_M1
 * @param x Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_exp_m1(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualExpM1(x.flat())));
}

/** Logarithm of one plus input with a forward derivative.
 * @customfunction DUAL_LN_1P
 * @param x Finite dimensionless [a,b], a > -1, b the tangent seed. Two entries, read row by row.
 * @returns Row [value, derivative]. Dimensionless value and tangent.
 */
export function dual_ln_1p(x: number[][]): number[][] {
  return call(() => dualRow(engine().f64.dualLn1p(x.flat())));
}
