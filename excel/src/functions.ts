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

type Range = number[][];

function column(values: readonly number[]): number[][] {
  return values.map((value): number[] => [value]);
}

function dualRow(value: { readonly value: number; readonly derivative: number }): number[][] {
  return [[value.value, value.derivative]];
}
/** Compute the two-sided inverse of an element with nonzero norm.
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
export function associator(sig: Range, a: Range, b: Range, c: Range): number[][] {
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
export function moufang_left(sig: Range, x: Range, y: Range, z: Range): number[][] {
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
export function moufang_right(sig: Range, x: Range, y: Range, z: Range): number[][] {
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
export function moufang_middle(sig: Range, x: Range, y: Range, z: Range): number[][] {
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

/** Compute a principal real power.
 * @customfunction POWF
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite dimensionless coefficients, exactly dimension entries, read row by row. Domain of ln, including for p = 0.
 * @param p Finite dimensionless exponent.
 * @returns Dimensionless coefficient column.
 */
export function powf(sig: number[][], a: number[][], p: number): number[][] {
  return call(() => column(engine().f64.powf(sig.flat(), a.flat(), p)));
}
/** Compute the algebra sin.
 * @customfunction SIN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite dimensionless coefficients, exactly dimension entries, read row by row.
 * @returns Dimensionless coefficient column.
 */
export function sin(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.sin(sig.flat(), a.flat())));
}
/** Compute the algebra cos.
 * @customfunction COS
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite dimensionless coefficients, exactly dimension entries, read row by row.
 * @returns Dimensionless coefficient column.
 */
export function cos(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.cos(sig.flat(), a.flat())));
}
/** Compute the algebra sinh.
 * @customfunction SINH
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite dimensionless coefficients, exactly dimension entries, read row by row.
 * @returns Dimensionless coefficient column.
 */
export function sinh(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.sinh(sig.flat(), a.flat())));
}
/** Compute the algebra cosh.
 * @customfunction COSH
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite dimensionless coefficients, exactly dimension entries, read row by row.
 * @returns Dimensionless coefficient column.
 */
export function cosh(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.cosh(sig.flat(), a.flat())));
}
/** Form the matrix of left multiplication.
 * @customfunction LEFT_MUL_MATRIX
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coefficients in input units, exactly dimension entries, read row by row.
 * @returns Column of row-major matrix entries, in the units of a.
 */
export function left_mul_matrix(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.leftMulMatrix(sig.flat(), a.flat())));
}
/** Form the matrix of right multiplication.
 * @customfunction RIGHT_MUL_MATRIX
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coefficients in input units, exactly dimension entries, read row by row.
 * @returns Column of row-major matrix entries, in the units of a.
 */
export function right_mul_matrix(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().f64.rightMulMatrix(sig.flat(), a.flat())));
}
/** Compute the seven-dimensional cross product.
 * @customfunction CROSS7
 * @param u Seven finite coordinates in input units and octonion basis order, read row by row.
 * @param v Seven finite coordinates in input units and octonion basis order, read row by row.
 * @returns Coefficient column, in the product of input units.
 */
export function cross7(u: number[][], v: number[][]): number[][] {
  return call(() => column(engine().f64.cross7(u.flat(), v.flat())));
}
/** Enumerate two-term zero-divisor pairs.
 * @customfunction TWO_TERM_ZERO_DIVISORS
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param capacity Dimensionless integer from 0 through 2796202; zero counts only.
 * @returns Dimensionless row [total, ...pairs], each pair ordered i,j,s,k,l,t.
 */
export function two_term_zero_divisors(sig: number[][], capacity: number): number[][] {
  return call(() => {
    const result = engine().f64.twoTermZeroDivisors(
      sig.flat(),
      index(capacity, "capacity", 2796203),
    );
    return [[result.total, ...result.pairs.flatMap(({ i, j, s, k, l, t }) => [i, j, s, k, l, t])]];
  });
}
/** Test whether nonzero elements multiply to zero.
 * @customfunction IS_ZERO_DIVISOR_PAIR
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coefficients in input units, exactly dimension entries, read row by row.
 * @param b Finite coefficients in input units, exactly dimension entries, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_zero_divisor_pair(sig: number[][], a: number[][], b: number[][]): boolean {
  return call(() => engine().f64.isZeroDivisorPair(sig.flat(), a.flat(), b.flat()));
}
/** Test the commutative algebra identity.
 * @customfunction IS_COMMUTATIVE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_commutative(sig: number[][]): boolean {
  return call(() => engine().f64.isCommutative(sig.flat()));
}
/** Test the associative algebra identity.
 * @customfunction IS_ASSOCIATIVE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_associative(sig: number[][]): boolean {
  return call(() => engine().f64.isAssociative(sig.flat()));
}
/** Test the alternative algebra identity.
 * @customfunction IS_ALTERNATIVE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_alternative(sig: number[][]): boolean {
  return call(() => engine().f64.isAlternative(sig.flat()));
}
/** Test the flexible algebra identity.
 * @customfunction IS_FLEXIBLE
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_flexible(sig: number[][]): boolean {
  return call(() => engine().f64.isFlexible(sig.flat()));
}
/** Test the composition algebra identity.
 * @customfunction IS_COMPOSITION
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_composition(sig: number[][]): boolean {
  return call(() => engine().f64.isComposition(sig.flat()));
}
/** Convert to hyperbolic polar coordinates.
 * @customfunction SPLIT_POLAR
 * @param z Finite [z0,z1], z0 > |z1|, same units. Read row by row.
 * @returns Column [rho,phi]; rho has input units, phi is dimensionless.
 */
export function split_polar(z: number[][]): number[][] {
  return call(() => column(engine().f64.splitPolar(z.flat())));
}
/** Convert to the null basis.
 * @customfunction TO_NULL_BASIS
 * @param z Two finite coefficients with the same units. Read row by row.
 * @returns Coefficient column, in input units.
 */
export function to_null_basis(z: number[][]): number[][] {
  return call(() => column(engine().f64.toNullBasis(z.flat())));
}
/** Convert from the null basis.
 * @customfunction FROM_NULL_BASIS
 * @param p Two finite null-basis coefficients with the same units. Read row by row.
 * @returns Coefficient column, in input units.
 */
export function from_null_basis(p: number[][]): number[][] {
  return call(() => column(engine().f64.fromNullBasis(p.flat())));
}
/** Compute the principal split-complex square root.
 * @customfunction SPLIT_SQRT
 * @param z Finite [z0,z1], z0 >= |z1|. Read row by row.
 * @returns Coefficient column, in square-root input units.
 */
export function split_sqrt(z: number[][]): number[][] {
  return call(() => column(engine().f64.splitSqrt(z.flat())));
}
/** Compute the split-complex sine.
 * @customfunction SPLIT_SIN
 * @param z Two finite angles in radians. Read row by row.
 * @returns Dimensionless coefficient column.
 */
export function split_sin(z: number[][]): number[][] {
  return call(() => column(engine().f64.splitSin(z.flat())));
}
/** Compute the split-complex cosine.
 * @customfunction SPLIT_COS
 * @param z Two finite angles in radians. Read row by row.
 * @returns Dimensionless coefficient column.
 */
export function split_cos(z: number[][]): number[][] {
  return call(() => column(engine().f64.splitCos(z.flat())));
}
/** Convert a split-quaternion to a matrix.
 * @customfunction SPLIT_QUATERNION_TO_MATRIX
 * @param q Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row.
 * @returns Column of row-major 2 by 2 matrix entries, in input units.
 */
export function split_quaternion_to_matrix(q: number[][]): number[][] {
  return call(() => column(engine().f64.splitQuaternionToMatrix(q.flat())));
}
/** Convert a matrix to a split-quaternion.
 * @customfunction SPLIT_QUATERNION_FROM_MATRIX
 * @param m Four finite row-major 2 by 2 matrix entries; no prescribed units. Read row by row.
 * @returns Column [q0,q1,q2,q3], in input units.
 */
export function split_quaternion_from_matrix(m: number[][]): number[][] {
  return call(() => column(engine().f64.splitQuaternionFromMatrix(m.flat())));
}
/** Classify the vector part of a split-quaternion.
 * @customfunction SPLIT_QUATERNION_KIND
 * @param q Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row.
 * @returns Dimensionless kind: 1 elliptic, 0 parabolic, -1 hyperbolic.
 */
export function split_quaternion_kind(q: number[][]): number {
  return call(() => engine().f64.splitQuaternionKind(q.flat()));
}
/** Reconstruct split-complex coefficients.
 * @customfunction SPLIT_FROM_POLAR
 * @param rho Finite radius >= 0, in output units.
 * @param phi Finite dimensionless rapidity.
 * @returns Coefficient column, in units of rho.
 */
export function split_from_polar(rho: number, phi: number): number[][] {
  return call(() => column(engine().f64.splitFromPolar(rho, phi)));
}
