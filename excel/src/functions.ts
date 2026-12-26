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

/** Test whether four doubled coordinates are a Hurwitz quaternion.
 * @customfunction IS_HURWITZ
 * @param x Four whole numbers, the doubled coordinates, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_hurwitz(x: number[][]): boolean {
  return call(() => engine().f64.isHurwitz(x.flat()));
}
/** Test whether eight doubled coordinates are an integral octonion of an order.
 * @customfunction IS_INTEGRAL_OCTONION
 * @param order Dimensionless integer order, 1 through 7.
 * @param x Eight whole numbers, the doubled coordinates, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_integral_octonion(order: number, x: number[][]): boolean {
  return call(() => engine().f64.isIntegralOctonion(order, x.flat()));
}
/** Multiply two Hurwitz quaternions.
 * @customfunction HURWITZ_MUL
 * @param a Four whole numbers, the doubled coordinates, read row by row.
 * @param b Four whole numbers, the doubled coordinates, read row by row.
 * @returns Column of four doubled coordinates, in the product of the input units.
 */
export function hurwitz_mul(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.hurwitzMul(a.flat(), b.flat())));
}
/** Compute the norm of a Hurwitz quaternion.
 * @customfunction HURWITZ_NORM
 * @param a Four whole numbers, the doubled coordinates, read row by row.
 * @returns Scalar whole number norm, in squared input units.
 */
export function hurwitz_norm(a: number[][]): number {
  return call(() => engine().f64.hurwitzNorm(a.flat()));
}
/** Multiply two integral octonions of an order.
 * @customfunction INTEGRAL_OCTONION_MUL
 * @param order Dimensionless integer order, 1 through 7.
 * @param a Eight whole numbers, the doubled coordinates, read row by row.
 * @param b Eight whole numbers, the doubled coordinates, read row by row.
 * @returns Column of eight doubled coordinates, in the product of the input units.
 */
export function integral_octonion_mul(order: number, a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.integralOctonionMul(order, a.flat(), b.flat())));
}
/** Compute the norm of an integral octonion of an order.
 * @customfunction OCTONION_NORM
 * @param order Dimensionless integer order, 1 through 7.
 * @param a Eight whole numbers, the doubled coordinates, read row by row.
 * @returns Scalar whole number norm, in squared input units.
 */
export function octonion_norm(order: number, a: number[][]): number {
  return call(() => engine().f64.octonionNorm(order, a.flat()));
}
/** Count the Hurwitz quaternions of a norm.
 * @customfunction HURWITZ_COUNT
 * @param n Dimensionless non-negative whole number norm.
 * @returns Dimensionless count.
 */
export function hurwitz_count(n: number): number {
  return call(() => engine().f64.hurwitzCount(n));
}
/** Count the integral octonions of a norm.
 * @customfunction OCTONION_COUNT
 * @param n Dimensionless non-negative whole number norm.
 * @returns Dimensionless count.
 */
export function octonion_count(n: number): number {
  return call(() => engine().f64.octonionCount(n));
}
/** List the Hurwitz quaternions of a norm.
 * @customfunction HURWITZ_FOR_EACH
 * @param n Dimensionless non-negative whole number norm.
 * @returns Column of all elements, four doubled coordinates each, in order.
 */
export function hurwitz_for_each(n: number): number[][] {
  return call(() => column(engine().f64.hurwitzForEach(n)));
}
/** List the integral octonions of an order and a norm.
 * @customfunction OCTONION_FOR_EACH
 * @param order Dimensionless integer order, 1 through 7.
 * @param n Dimensionless non-negative whole number norm.
 * @returns Column of all elements, eight doubled coordinates each, in order.
 */
export function octonion_for_each(order: number, n: number): number[][] {
  return call(() => column(engine().f64.octonionForEach(order, n)));
}
/** Return a unit of the Hurwitz order.
 * @customfunction HURWITZ_UNIT
 * @param index Dimensionless integer index, 0 through 23.
 * @returns Column of four doubled coordinates, dimensionless.
 */
export function hurwitz_unit(index: number): number[][] {
  return call(() => column(engine().f64.hurwitzUnit(index)));
}
/** Return a unit of the integral octonions of an order.
 * @customfunction OCTONION_UNIT
 * @param order Dimensionless integer order, 1 through 7.
 * @param index Dimensionless integer index, 0 through 239.
 * @returns Column of eight doubled coordinates, dimensionless.
 */
export function octonion_unit(order: number, index: number): number[][] {
  return call(() => column(engine().f64.octonionUnit(order, index)));
}
/** Find the Hurwitz quaternion nearest to a point.
 * @customfunction HURWITZ_NEAREST
 * @param p Four finite coordinates, read row by row.
 * @returns Column of four doubled coordinates, in input units.
 */
export function hurwitz_nearest(p: number[][]): number[][] {
  return call(() => column(engine().f64.hurwitzNearest(p.flat())));
}
/** Find the Hurwitz quaternion nearest to a rational point.
 * @customfunction HURWITZ_NEAREST_EXACT
 * @param num Four whole numerators, read row by row.
 * @param den Four positive whole denominators, read row by row.
 * @returns Column of four doubled coordinates, in the units of num over den.
 */
export function hurwitz_nearest_exact(num: number[][], den: number[][]): number[][] {
  return call(() => column(engine().f64.hurwitzNearestExact(num.flat(), den.flat())));
}
/** Find the integral octonion of an order nearest to a point.
 * @customfunction OCTONION_NEAREST
 * @param order Dimensionless integer order, 1 through 7.
 * @param p Eight finite coordinates, read row by row.
 * @returns Column of eight doubled coordinates, in input units.
 */
export function octonion_nearest(order: number, p: number[][]): number[][] {
  return call(() => column(engine().f64.octonionNearest(order, p.flat())));
}
/** Find the integral octonion of an order nearest to a rational point.
 * @customfunction OCTONION_NEAREST_EXACT
 * @param order Dimensionless integer order, 1 through 7.
 * @param num Eight whole numerators, read row by row.
 * @param den Eight positive whole denominators, read row by row.
 * @returns Column of eight doubled coordinates, in the units of num over den.
 */
export function octonion_nearest_exact(
  order: number,
  num: number[][],
  den: number[][],
): number[][] {
  return call(() => column(engine().f64.octonionNearestExact(order, num.flat(), den.flat())));
}
/** Divide Hurwitz quaternions with remainder, a = q b + r.
 * @customfunction HURWITZ_DIV_REM_RIGHT
 * @param a Four whole numbers, the doubled coordinates, read row by row.
 * @param b Four whole numbers, the doubled coordinates, read row by row.
 * @returns Column of eight doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
 */
export function hurwitz_div_rem_right(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.hurwitzDivRemRight(a.flat(), b.flat())));
}
/** Divide Hurwitz quaternions with remainder, a = b q + r.
 * @customfunction HURWITZ_DIV_REM_LEFT
 * @param a Four whole numbers, the doubled coordinates, read row by row.
 * @param b Four whole numbers, the doubled coordinates, read row by row.
 * @returns Column of eight doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
 */
export function hurwitz_div_rem_left(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.hurwitzDivRemLeft(a.flat(), b.flat())));
}
/** Divide integral octonions of an order with remainder, a = q b + r.
 * @customfunction OCTONION_DIV_REM_RIGHT
 * @param order Dimensionless integer order, 1 through 7.
 * @param a Eight whole numbers, the doubled coordinates, read row by row.
 * @param b Eight whole numbers, the doubled coordinates, read row by row.
 * @returns Column of sixteen doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
 */
export function octonion_div_rem_right(order: number, a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.octonionDivRemRight(order, a.flat(), b.flat())));
}
/** Divide integral octonions of an order with remainder, a = b q + r.
 * @customfunction OCTONION_DIV_REM_LEFT
 * @param order Dimensionless integer order, 1 through 7.
 * @param a Eight whole numbers, the doubled coordinates, read row by row.
 * @param b Eight whole numbers, the doubled coordinates, read row by row.
 * @returns Column of sixteen doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
 */
export function octonion_div_rem_left(order: number, a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.octonionDivRemLeft(order, a.flat(), b.flat())));
}
/** Return the length of the work array of the zero-divisor routines.
 * @customfunction ZERO_DIVISOR_WORK_LEN
 * @param levels Dimensionless integer number of doublings. 0 through 6.
 * @returns Dimensionless scalar, 4 to the power levels.
 */
export function zero_divisor_work_len(levels: number): number {
  return call(() => engine().f64.zeroDivisorWorkLen(levels));
}
/** Test whether a whole-number element is a zero divisor.
 * @customfunction IS_ZERO_DIVISOR_IN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param side Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).
 * @param v Whole coordinates, exactly dimension entries, read row by row.
 * @returns Dimensionless TRUE or FALSE; the zero element gives FALSE.
 */
export function is_zero_divisor_in(sig: number[][], side: number, v: number[][]): boolean {
  return call(() => engine().f64.isZeroDivisorIn(sig.flat(), side, v.flat()));
}
/** Test whether a finite element is a zero divisor.
 * @customfunction IS_ZERO_DIVISOR_FLOAT_IN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param side Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).
 * @param v Finite coordinates, exactly dimension entries, read row by row.
 * @returns Dimensionless scalar: 1 zero divisor, 0 not, 2 undecided.
 */
export function is_zero_divisor_float_in(sig: number[][], side: number, v: number[][]): number {
  return call(() => engine().f64.isZeroDivisorFloatIn(sig.flat(), side, v.flat()));
}
/** Compute the annihilator basis of a whole-number element.
 * @customfunction ANNIHILATOR_IN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param side Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).
 * @param v Whole coordinates, exactly dimension entries, read row by row.
 * @returns Column: the count k of basis vectors (dimensionless), then the k vectors one after the other, dimension entries each, in reciprocal input units.
 */
export function annihilator_in(sig: number[][], side: number, v: number[][]): number[][] {
  return call(() => column(engine().f64.annihilatorIn(sig.flat(), side, v.flat())));
}
/** Compute the orthonormal annihilator basis of a finite element.
 * @customfunction ANNIHILATOR_FLOAT_IN
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param side Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).
 * @param v Finite coordinates, exactly dimension entries, read row by row.
 * @returns Column: the count k of basis vectors, then the k vectors one after the other, dimension entries each, dimensionless.
 */
export function annihilator_float_in(sig: number[][], side: number, v: number[][]): number[][] {
  return call(() => column(engine().f64.annihilatorFloatIn(sig.flat(), side, v.flat())));
}
/** Count the two-term zero divisors of an algebra.
 * @customfunction TWO_TERM_ZERO_DIVISOR_COUNT
 * @param levels Dimensionless integer number of doublings. 1 through 6.
 * @returns Column [elements, planes], dimensionless.
 */
export function two_term_zero_divisor_count(levels: number): number[][] {
  return call(() => column(engine().f64.twoTermZeroDivisorCount(levels)));
}
/** List the planes of two-term zero divisors of an algebra.
 * @customfunction TWO_TERM_ZERO_DIVISOR_PLANES
 * @param levels Dimensionless integer number of doublings. 1 through 6.
 * @returns Column: the count k of planes, then two indices per plane, counted from 0, dimensionless.
 */
export function two_term_zero_divisor_planes(levels: number): number[][] {
  return call(() => column(engine().f64.twoTermZeroDivisorPlanes(levels)));
}
/** Compute the annihilator angles of two sedenion zero divisors.
 * @customfunction ANNIHILATOR_ANGLES
 * @param v Sixteen finite coordinates of a sedenion zero divisor, read row by row.
 * @param u Sixteen finite coordinates of a sedenion zero divisor, read row by row.
 * @returns Column of four angles from smallest to largest, in radians.
 */
export function annihilator_angles(v: number[][], u: number[][]): number[][] {
  return call(() => column(engine().f64.annihilatorAngles(v.flat(), u.flat())));
}
/** Build a sedenion zero divisor from two octonions.
 * @customfunction ZERO_DIVISOR_FROM_OCTONIONS
 * @param a Seven coefficients e1 to e7 of unit length, read row by row.
 * @param b Seven coefficients e1 to e7 of unit length, orthogonal to a, read row by row.
 * @returns Column of sixteen dimensionless sedenion coefficients.
 */
export function zero_divisor_from_octonions(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.zeroDivisorFromOctonions(a.flat(), b.flat())));
}
/** Compute the derivation matrix of two octonions.
 * @customfunction DERIVATION_MATRIX
 * @param a Eight finite coefficients e0 to e7, read row by row.
 * @param b Eight finite coefficients e0 to e7, read row by row.
 * @returns Column of 64 entries of an 8 by 8 matrix, row by row, in the product of the input units.
 */
export function derivation_matrix(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.derivationMatrix(a.flat(), b.flat())));
}
/** Test whether a matrix is a derivation of the octonions.
 * @customfunction IS_DERIVATION
 * @param m Sixty-four finite entries of an 8 by 8 matrix, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_derivation(m: number[][]): boolean {
  return call(() => engine().f64.isDerivation(m.flat()));
}
/** Test whether a matrix is an automorphism of the octonions.
 * @customfunction IS_AUTOMORPHISM
 * @param m Sixty-four finite entries of an 8 by 8 matrix, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_automorphism(m: number[][]): boolean {
  return call(() => engine().f64.isAutomorphism(m.flat()));
}
/** Return the basis of the derivations of the octonions.
 * @customfunction DERIVATION_BASIS
 * @returns Column of 14 matrices of 64 entries, row by row, dimensionless.
 */
export function derivation_basis(): number[][] {
  return call(() => column(engine().f64.derivationBasis()));
}
/** Build an automorphism from a triple of octonions.
 * @customfunction AUTOMORPHISM_FROM_TRIPLE
 * @param u Twenty-four finite coefficients: three octonions of eight, read row by row.
 * @returns Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
 */
export function automorphism_from_triple(u: number[][]): number[][] {
  return call(() => column(engine().f64.automorphismFromTriple(u.flat())));
}
/** Compute the three triality matrices of an octonion.
 * @customfunction TRIALITY_MATRICES
 * @param u Eight finite coefficients e0 to e7, read row by row.
 * @returns Column of 3 matrices of 64 entries, row by row, in input units.
 */
export function triality_matrices(u: number[][]): number[][] {
  return call(() => column(engine().f64.trialityMatrices(u.flat())));
}
/** Test the triality identity for three octonions.
 * @customfunction TRIALITY_IDENTITY_HOLDS
 * @param u Eight finite coefficients e0 to e7, read row by row.
 * @param x Eight finite coefficients e0 to e7, read row by row.
 * @param y Eight finite coefficients e0 to e7, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function triality_identity_holds(u: number[][], x: number[][], y: number[][]): boolean {
  return call(() => engine().f64.trialityIdentityHolds(u.flat(), x.flat(), y.flat()));
}
/** Compute the derivation matrix of two whole-number octonions.
 * @customfunction DERIVATION_MATRIX_I64
 * @param a Eight whole numbers e0 to e7, read row by row.
 * @param b Eight whole numbers e0 to e7, read row by row.
 * @returns Column of 64 entries of an 8 by 8 matrix, row by row, in the product of the input units.
 */
export function derivation_matrix_i64(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.derivationMatrixI64(a.flat(), b.flat())));
}
/** Test whether a whole-number matrix is a derivation.
 * @customfunction IS_DERIVATION_I64
 * @param m Sixty-four whole numbers of an 8 by 8 matrix, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_derivation_i64(m: number[][]): boolean {
  return call(() => engine().f64.isDerivationI64(m.flat()));
}
/** Test whether a whole-number matrix is an automorphism.
 * @customfunction IS_AUTOMORPHISM_I64
 * @param m Sixty-four whole numbers of an 8 by 8 matrix, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_automorphism_i64(m: number[][]): boolean {
  return call(() => engine().f64.isAutomorphismI64(m.flat()));
}
/** Return the whole-number basis of the derivations of the octonions.
 * @customfunction DERIVATION_BASIS_I64
 * @returns Column of 14 matrices of 64 entries, row by row, dimensionless.
 */
export function derivation_basis_i64(): number[][] {
  return call(() => column(engine().f64.derivationBasisI64()));
}
/** Build an automorphism from a triple of whole-number octonions.
 * @customfunction AUTOMORPHISM_FROM_TRIPLE_I64
 * @param u Twenty-four whole numbers: three octonions of eight, read row by row.
 * @returns Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
 */
export function automorphism_from_triple_i64(u: number[][]): number[][] {
  return call(() => column(engine().f64.automorphismFromTripleI64(u.flat())));
}
/** Compute the triality matrices of a whole-number octonion.
 * @customfunction TRIALITY_MATRICES_I64
 * @param u Eight whole numbers e0 to e7, read row by row.
 * @returns Column of 3 matrices of 64 entries, row by row, in input units.
 */
export function triality_matrices_i64(u: number[][]): number[][] {
  return call(() => column(engine().f64.trialityMatricesI64(u.flat())));
}
/** Test the triality identity for three whole-number octonions.
 * @customfunction TRIALITY_IDENTITY_HOLDS_I64
 * @param u Eight whole numbers e0 to e7, read row by row.
 * @param x Eight whole numbers e0 to e7, read row by row.
 * @param y Eight whole numbers e0 to e7, read row by row.
 * @returns Dimensionless TRUE or FALSE.
 */
export function triality_identity_holds_i64(u: number[][], x: number[][], y: number[][]): boolean {
  return call(() => engine().f64.trialityIdentityHoldsI64(u.flat(), x.flat(), y.flat()));
}
/** Measure how far a matrix is from a derivation.
 * @customfunction DERIVATION_DEFECT
 * @param m Sixty-four finite entries of an 8 by 8 matrix, read row by row.
 * @returns Scalar, 0 for a derivation, in input units.
 */
export function derivation_defect(m: number[][]): number {
  return call(() => engine().f64.derivationDefect(m.flat()));
}
/** Measure how far a matrix is from an automorphism.
 * @customfunction AUTOMORPHISM_DEFECT
 * @param m Sixty-four finite entries of an 8 by 8 matrix, read row by row.
 * @returns Scalar, 0 for an automorphism, in input units.
 */
export function automorphism_defect(m: number[][]): number {
  return call(() => engine().f64.automorphismDefect(m.flat()));
}
/** Build an automorphism from a triple of finite octonions with a tolerance.
 * @customfunction AUTOMORPHISM_FROM_TRIPLE_FLOAT
 * @param u Twenty-four finite coefficients: three octonions of eight, read row by row.
 * @param tol Finite non-negative tolerance of the checks, in input units.
 * @returns Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
 */
export function automorphism_from_triple_float(u: number[][], tol: number): number[][] {
  return call(() => column(engine().f64.automorphismFromTripleFloat(u.flat(), tol)));
}
/** Exponentiate a derivation of the octonions.
 * @customfunction EXP_DERIVATION
 * @param d Sixty-four finite entries of an 8 by 8 matrix, read row by row.
 * @returns Column of 64 entries of the automorphism, then the scalar defect, in input units.
 */
export function exp_derivation(d: number[][]): number[][] {
  return call(() => column(engine().f64.expDerivation(d.flat())));
}
/** Check an expression and give the stack size that it needs.
 * @customfunction CHECK_EXPRESSION
 * @param inputCount Dimensionless whole number of inputs of the expression.
 * @param steps Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse.
 * @returns Scalar whole number of elements of stack that evaluation needs.
 */
export function check_expression(inputCount: number, steps: number[][]): number {
  return call(() => engine().bracket.checkExpression(inputCount, steps.flat()));
}
/** Write the steps of the product of n factors, bracketed from the left.
 * @customfunction LEFT_BRACKETING
 * @param n Dimensionless whole number of factors, 1 or more.
 * @returns Column of 2n-1 step numbers (see CHECK_EXPRESSION).
 */
export function left_bracketing(n: number): number[][] {
  return call(() => column(engine().bracket.leftBracketing(n)));
}
/** Write the steps of the product of n factors, bracketed from the right.
 * @customfunction RIGHT_BRACKETING
 * @param n Dimensionless whole number of factors, 1 or more.
 * @returns Column of 2n-1 step numbers (see CHECK_EXPRESSION).
 */
export function right_bracketing(n: number): number[][] {
  return call(() => column(engine().bracket.rightBracketing(n)));
}
/** Write the steps of the product of n factors, bracketed in halves.
 * @customfunction BALANCED_BRACKETING
 * @param n Dimensionless whole number of factors, 1 or more.
 * @returns Column of 2n-1 step numbers (see CHECK_EXPRESSION).
 */
export function balanced_bracketing(n: number): number[][] {
  return call(() => column(engine().bracket.balancedBracketing(n)));
}
/** Count the ways to put brackets on n factors.
 * @customfunction BRACKETING_COUNT
 * @param n Dimensionless whole number of factors, 1 or more.
 * @returns Scalar whole number, the Catalan number C(n-1), at most 2^53.
 */
export function bracketing_count(n: number): number {
  return call(() => engine().bracket.bracketingCount(n));
}
/** Give the bracketing that follows a bracketing in the documented order.
 * @customfunction NEXT_BRACKETING
 * @param word Whole numbers of a bracketing, one per step, read row by row: k from 0 is input k, -1 is multiply.
 * @returns Column: 1 and then the next word, or 0 and then the same word for the last bracketing.
 */
export function next_bracketing(word: number[][]): number[][] {
  return call(() => {
    const next = engine().bracket.nextBracketing(word.flat());
    return column([next.changed ? 1 : 0, ...next.word]);
  });
}
/** Conjugate an element with interval coefficients.
 * @customfunction CONJ_INTERVAL
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param a Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.
 * @returns Column of lower and upper ends, in input units.
 */
export function conj_interval(sig: number[][], a: number[][]): number[][] {
  return call(() => column(engine().bracket.conjInterval(sig.flat(), a.flat())));
}
/** Bound the associator of three elements with interval coefficients.
 * @customfunction ASSOCIATOR_INTERVAL
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param a Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.
 * @param b Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.
 * @param c Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.
 * @returns Column of lower and upper ends, in the product of the input units.
 */
export function associator_interval(
  sig: number[][],
  a: number[][],
  b: number[][],
  c: number[][],
): number[][] {
  return call(() =>
    column(engine().bracket.associatorInterval(sig.flat(), a.flat(), b.flat(), c.flat())),
  );
}
/** Evaluate an expression on elements with interval coefficients.
 * @customfunction EVALUATE_INTERVAL
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param steps Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse.
 * @param inputCount Dimensionless whole number of inputs of the expression.
 * @param inputs Lower and upper end of each coefficient of each input, one input after the other, read row by row, in input units.
 * @returns Column of lower and upper ends, in the units of the expression.
 */
export function evaluate_interval(
  sig: number[][],
  steps: number[][],
  inputCount: number,
  inputs: number[][],
): number[][] {
  return call(() =>
    column(engine().bracket.evaluateInterval(sig.flat(), steps.flat(), inputCount, inputs.flat())),
  );
}
/** Bound the product of factors in every bracketing.
 * @customfunction PRODUCT_ALL_ORDERS_INTERVAL
 * @param sig Dimensionless gammas, -1, 0 or 1, at most six, read row by row.
 * @param count Dimensionless whole number of factors, 1 or more.
 * @param factors Lower and upper end of each coefficient of each factor, one factor after the other, read row by row, in input units.
 * @returns Column of lower and upper ends, in the product of the factor units.
 */
export function product_all_orders_interval(
  sig: number[][],
  count: number,
  factors: number[][],
): number[][] {
  return call(() =>
    column(engine().bracket.productAllOrdersInterval(sig.flat(), count, factors.flat())),
  );
}

/** Compute (a b) c minus a (b c) exactly, for fractions.
 * @customfunction ASSOCIATOR_EXACT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a_num Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param a_den Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_num Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_den Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param c_num Numerators of the c fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param c_den Denominators (not zero) of the c fractions. Whole numbers, exactly dimension entries, read row by row.
 * @returns Column of 2 times dimension whole numbers: the numerators, then the denominators. Product of the input units.
 */
export function associator_exact(
  sig: Range,
  a_num: Range,
  a_den: Range,
  b_num: Range,
  b_den: Range,
  c_num: Range,
  c_den: Range,
): number[][] {
  return call(() => {
    const r = engine().division.associatorExact(
      sig.flat(),
      a_num.flat(),
      a_den.flat(),
      b_num.flat(),
      b_den.flat(),
      c_num.flat(),
      c_den.flat(),
    );
    return column([...r.num, ...r.den]);
  });
}
/** Compute the exact inverse of a fraction element.
 * @customfunction INVERSE_EXACT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a_num Numerators of the fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param a_den Denominators (not zero) of the fractions. Whole numbers, exactly dimension entries, read row by row.
 * @returns Column of 2 times dimension whole numbers: the numerators, then the denominators. Reciprocal of the input units.
 */
export function inverse_exact(sig: Range, a_num: Range, a_den: Range): number[][] {
  return call(() => {
    const r = engine().division.inverseExact(sig.flat(), a_num.flat(), a_den.flat());
    return column([...r.num, ...r.den]);
  });
}
/** Compute the exact right quotient a times the inverse of b.
 * @customfunction DIV_RIGHT_EXACT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a_num Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param a_den Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_num Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_den Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @returns Column of 2 times dimension whole numbers: the numerators, then the denominators. Unit of a over the unit of b.
 */
export function div_right_exact(
  sig: Range,
  a_num: Range,
  a_den: Range,
  b_num: Range,
  b_den: Range,
): number[][] {
  return call(() => {
    const r = engine().division.divRightExact(
      sig.flat(),
      a_num.flat(),
      a_den.flat(),
      b_num.flat(),
      b_den.flat(),
    );
    return column([...r.num, ...r.den]);
  });
}
/** Compute the exact left quotient of the inverse of b times a.
 * @customfunction DIV_LEFT_EXACT
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a_num Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param a_den Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_num Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @param b_den Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row.
 * @returns Column of 2 times dimension whole numbers: the numerators, then the denominators. Unit of a over the unit of b.
 */
export function div_left_exact(
  sig: Range,
  a_num: Range,
  a_den: Range,
  b_num: Range,
  b_den: Range,
): number[][] {
  return call(() => {
    const r = engine().division.divLeftExact(
      sig.flat(),
      a_num.flat(),
      a_den.flat(),
      b_num.flat(),
      b_den.flat(),
    );
    return column([...r.num, ...r.den]);
  });
}
/** Compute the quartic of a sedenion with whole coordinates.
 * @customfunction ZERO_DIVISOR_QUARTIC
 * @param v Sixteen whole numbers, read row by row.
 * @returns Scalar whole number, at most 2^53 in size.
 */
export function zero_divisor_quartic(v: Range): number {
  return call(() => engine().division.zeroDivisorQuartic(v.flat()));
}
/** Compute the determinant of the left multiplication matrix of a sedenion with whole coordinates.
 * @customfunction LEFT_DETERMINANT
 * @param v Sixteen whole numbers, read row by row.
 * @returns Scalar whole number, at most 2^53 in size.
 */
export function left_determinant(v: Range): number {
  return call(() => engine().division.leftDeterminant(v.flat()));
}
/** Compute the right quotient with its covariance.
 * @customfunction DIV_RIGHT_U
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @param cov_a Finite covariance of a, dimension squared entries, read row by row.
 * @param cov_b Finite covariance of b, dimension squared entries, read row by row.
 * @returns Column of dimension coefficients, then dimension squared covariance entries.
 */
export function div_right_u(
  sig: Range,
  a: Range,
  b: Range,
  cov_a: Range,
  cov_b: Range,
): number[][] {
  return call(() => {
    const r = engine().division.divRightU(
      sig.flat(),
      a.flat(),
      b.flat(),
      cov_a.flat(),
      cov_b.flat(),
    );
    return column([...r.value, ...r.cov]);
  });
}
/** Compute the left quotient with its covariance.
 * @customfunction DIV_LEFT_U
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param a Finite coordinates, exactly dimension entries, read row by row.
 * @param b Finite coordinates, exactly dimension entries, read row by row.
 * @param cov_a Finite covariance of a, dimension squared entries, read row by row.
 * @param cov_b Finite covariance of b, dimension squared entries, read row by row.
 * @returns Column of dimension coefficients, then dimension squared covariance entries.
 */
export function div_left_u(sig: Range, a: Range, b: Range, cov_a: Range, cov_b: Range): number[][] {
  return call(() => {
    const r = engine().division.divLeftU(
      sig.flat(),
      a.flat(),
      b.flat(),
      cov_a.flat(),
      cov_b.flat(),
    );
    return column([...r.value, ...r.cov]);
  });
}
/** Evaluate an expression with the covariance of its inputs.
 * @customfunction EVALUATE_U
 * @param sig Dimensionless gammas in {-1,0,1}, at most six, read row by row.
 * @param steps Step codes, read row by row: an input number from 0, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 invert.
 * @param count Dimensionless whole number of inputs.
 * @param inputs Finite coordinates, count times dimension entries, read row by row.
 * @param covs Finite covariances, count times dimension squared entries, read row by row.
 * @returns Column of dimension coefficients, then dimension squared covariance entries.
 */
export function evaluate_u(
  sig: Range,
  steps: Range,
  count: number,
  inputs: Range,
  covs: Range,
): number[][] {
  return call(() => {
    const r = engine().division.evaluateU(
      sig.flat(),
      steps.flat(),
      count,
      inputs.flat(),
      covs.flat(),
    );
    return column([...r.value, ...r.cov]);
  });
}

// Read the gammas of a large product: a list of -1 and 1, or the text standard (all -1), in one cell.
function largeGammas(sig: Range, parts: number): number[] {
  const cells: unknown[] = sig.flat();
  const text = cells[0];
  if (typeof text !== "string") return sig.flat();
  if (cells.length !== 1 || text.trim().toLowerCase() !== "standard") {
    throw new AlgebrasError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "sig",
      "must be standard or a list of -1 and 1",
    );
  }
  const levels = Math.log2(parts);
  if (!Number.isInteger(levels) || levels < 1 || levels > 12) {
    throw new AlgebrasError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "a",
      "length must be a power of 2 from 2 to 4096",
    );
  }
  return Array.from({ length: levels }, (): number => -1);
}
/** Compute the product of two elements with 2 to 4096 parts (direct sum for 4 parts or fewer, else fast).
 * @customfunction LARGE_MUL
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.
 * @param a Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.
 * @param b Finite coordinates, same length as a, read row by row.
 * @returns Column of coefficients, in the product of the input units.
 */
export function large_mul(sig: Range, a: Range, b: Range): number[][] {
  return call(() =>
    column(engine().large.mulLarge(largeGammas(sig, a.flat().length), a.flat(), b.flat())),
  );
}
/** Compute the product of two elements with 2 to 4096 parts, always by the fast method.
 * @customfunction LARGE_MUL_FAST
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.
 * @param a Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.
 * @param b Finite coordinates, same length as a, read row by row.
 * @returns Column of coefficients, in the product of the input units.
 */
export function large_mul_fast(sig: Range, a: Range, b: Range): number[][] {
  return call(() =>
    column(engine().large.mulLargeFast(largeGammas(sig, a.flat().length), a.flat(), b.flat())),
  );
}
/** Compute the product of two elements with 2 to 4096 parts by the direct sum.
 * @customfunction LARGE_MUL_DIRECT
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.
 * @param a Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.
 * @param b Finite coordinates, same length as a, read row by row.
 * @returns Column of coefficients, in the product of the input units.
 */
export function large_mul_direct(sig: Range, a: Range, b: Range): number[][] {
  return call(() =>
    column(engine().large.mulLargeDirect(largeGammas(sig, a.flat().length), a.flat(), b.flat())),
  );
}
/** Conjugate an element with 2 to 4096 parts.
 * @customfunction LARGE_CONJ
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.
 * @param a Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.
 * @returns Column of coefficients, in the input units.
 */
export function large_conj(sig: Range, a: Range): number[][] {
  return call(() => column(engine().large.conjLarge(largeGammas(sig, a.flat().length), a.flat())));
}
/** Compute the quadratic norm of an element with 2 to 4096 parts.
 * @customfunction LARGE_NORM
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.
 * @param a Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.
 * @returns Scalar norm, in squared input units; may be negative or zero.
 */
export function large_norm(sig: Range, a: Range): number {
  return call(() => engine().large.normLarge(largeGammas(sig, a.flat().length), a.flat()));
}
/** Give the length of the work space of a large product.
 * @customfunction LARGE_WORK_LEN
 * @param n Dimensionless number of parts, a power of 2 from 2 to 4096.
 * @returns Scalar count of values; 0 when n is not valid.
 */
export function large_work_len(n: number): number {
  return call(() => engine().large.largeWorkLen(n));
}
/** Count the real multiplications of the fast large product.
 * @customfunction LARGE_FAST_MULT_COUNT
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row.
 * @returns Scalar count of multiplications.
 */
export function large_fast_mult_count(sig: Range): number {
  return call(() => engine().large.largeFastMultiplicationCount(sig.flat()));
}
/** Count the real multiplications of the large product that mul_large uses.
 * @customfunction LARGE_MULT_COUNT
 * @param sig Dimensionless gammas, -1 or 1, level 1 first, read row by row.
 * @returns Scalar count of multiplications.
 */
export function large_mult_count(sig: Range): number {
  return call(() => engine().large.largeMultiplicationCount(sig.flat()));
}
/** Convert a 3 by 3 rotation matrix to a unit quaternion.
 * @customfunction ROTATION_FROM_MATRIX
 * @param matrix Nine finite entries of a proper rotation matrix, read row by row; dimensionless.
 * @returns Column [w,x,y,z] of the unit quaternion, dimensionless.
 */
export function rotation_from_matrix(matrix: number[][]): number[][] {
  return call(() => column(engine().f64.rotationFromMatrix(matrix.flat())));
}
/** Give the axis and the angle of a rotation quaternion.
 * @customfunction TO_AXIS_ANGLE
 * @param q Four finite coefficients [w,x,y,z], not all zero; dimensionless.
 * @returns Column [x,y,z,angle]: the unit axis, then the angle in radians.
 */
export function to_axis_angle(q: number[][]): number[][] {
  return call(() => column(engine().f64.toAxisAngle(q.flat())));
}
/** Convert a rotation vector to a unit quaternion.
 * @customfunction FROM_ROTATION_VECTOR
 * @param vector Three finite entries: the direction is the axis, the length is the angle in radians.
 * @returns Column [w,x,y,z] of the unit quaternion, dimensionless.
 */
export function from_rotation_vector(vector: number[][]): number[][] {
  return call(() => column(engine().f64.fromRotationVector(vector.flat())));
}
/** Convert a rotation quaternion to its rotation vector.
 * @customfunction TO_ROTATION_VECTOR
 * @param q Four finite coefficients [w,x,y,z], not all zero; dimensionless.
 * @returns Column of three entries in radians; the length is at most pi.
 */
export function to_rotation_vector(q: number[][]): number[][] {
  return call(() => column(engine().f64.toRotationVector(q.flat())));
}
/** Convert three fixed-axis Euler angles to a unit quaternion.
 * @customfunction FROM_EULER
 * @param angles Three finite angles in radians, applied in the order of the letters.
 * @param order Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz.
 * @returns Column [w,x,y,z] of the unit quaternion, dimensionless.
 */
export function from_euler(angles: number[][], order: number): number[][] {
  return call(() => column(engine().f64.fromEuler(angles.flat(), order)));
}
/** Give the fixed-axis Euler angles of a rotation quaternion.
 * @customfunction TO_EULER
 * @param q Four finite coefficients [w,x,y,z], not all zero; dimensionless.
 * @param order Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz.
 * @returns Column [a,b,c,lock]: three angles in radians, then 1 at gimbal lock (c is 0) or else 0.
 */
export function to_euler(q: number[][], order: number): number[][] {
  return call(() => column(engine().f64.toEuler(q.flat(), order)));
}
/** Find the weighted mean of some rotations.
 * @customfunction MEAN_ROTATION
 * @param quaternions Finite quaternions [w,x,y,z], one per row, not all zero; dimensionless.
 * @param weights Finite non-negative weights, one per quaternion, with a positive sum.
 * @returns Column [w,x,y,z] of the unit quaternion of the mean rotation.
 */
export function mean_rotation(quaternions: number[][], weights: number[][]): number[][] {
  return call(() => column(engine().f64.meanRotation(quaternions.flat(), weights.flat())));
}
