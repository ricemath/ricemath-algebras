import type { NumberFunctions, NumberOctonionFunctions, NumberDivisionFunctions, NumberBracketFunctions, NumberLargeFunctions } from './number-forms.js';
export type { RatioInput, RatioInputs } from './number-forms.js';
// Hand-written declarations of wasm/js/algebras.js.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

export class AlgebrasError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export type Numbers = ReadonlyArray<number> | ArrayLike<number>;
export type Element = ReadonlyArray<number>;
export type Dual = Readonly<{ value: number; derivative: number }>;
export type BasisProduct = Readonly<{ sign: number; index: number }>;
export type ZeroDivisorPair = Readonly<{ i: number; j: number; s: number; k: number; l: number; t: number }>;
export type ZeroDivisors = Readonly<{ total: number; pairs: ReadonlyArray<ZeroDivisorPair> }>;

export interface Functions extends NumberFunctions {
  basisProduct(sig: Numbers, i: number, j: number): BasisProduct;
  cdMul(sig: Numbers, a: Numbers, b: Numbers): Element;
  cdConj(sig: Numbers, a: Numbers): Element;
  divisionInverse(sig: Numbers, a: Numbers): Element;
  divisionDivRight(sig: Numbers, a: Numbers, b: Numbers): Element;
  divisionDivLeft(sig: Numbers, a: Numbers, b: Numbers): Element;
  divisionCommutator(sig: Numbers, a: Numbers, b: Numbers): Element;
  divisionAssociator(sig: Numbers, a: Numbers, b: Numbers, c: Numbers): Element;
  divisionMoufangLeft(sig: Numbers, a: Numbers, b: Numbers, c: Numbers): Element;
  divisionMoufangRight(sig: Numbers, a: Numbers, b: Numbers, c: Numbers): Element;
  divisionMoufangMiddle(sig: Numbers, a: Numbers, b: Numbers, c: Numbers): Element;
  cdNorm(sig: Numbers, a: Numbers): number;
  dualSin(x: Numbers): Dual;
  dualCos(x: Numbers): Dual;
  dualTan(x: Numbers): Dual;
  dualSinh(x: Numbers): Dual;
  dualCosh(x: Numbers): Dual;
  dualTanh(x: Numbers): Dual;
  dualAtan(x: Numbers): Dual;
  dualSqrt(x: Numbers): Dual;
  dualPowf(x: Numbers, p: number): Dual;
  dualAsin(x: Numbers): Dual;
  dualAcos(x: Numbers): Dual;
  dualAsinh(x: Numbers): Dual;
  dualAcosh(x: Numbers): Dual;
  dualAtanh(x: Numbers): Dual;
  dualExpM1(x: Numbers): Dual;
  dualLn1p(x: Numbers): Dual;
  exp(sig: Numbers, a: Numbers): Element;
  ln(sig: Numbers, a: Numbers): Element;
  powf(sig: Numbers, a: Numbers, p: number): Element;
  sin(sig: Numbers, a: Numbers): Element;
  cos(sig: Numbers, a: Numbers): Element;
  sinh(sig: Numbers, a: Numbers): Element;
  cosh(sig: Numbers, a: Numbers): Element;
  leftMulMatrix(sig: Numbers, a: Numbers): Element;
  rightMulMatrix(sig: Numbers, a: Numbers): Element;
  cross7(u: Numbers, v: Numbers): Element;
  twoTermZeroDivisors(sig: Numbers, capacity: number): ZeroDivisors;
  isZeroDivisorPair(sig: Numbers, a: Numbers, b: Numbers): boolean;
  isCommutative(sig: Numbers): boolean;
  isAssociative(sig: Numbers): boolean;
  isAlternative(sig: Numbers): boolean;
  isFlexible(sig: Numbers): boolean;
  isComposition(sig: Numbers): boolean;
  splitPolar(z: Numbers): Element;
  toNullBasis(z: Numbers): Element;
  fromNullBasis(p: Numbers): Element;
  splitSqrt(z: Numbers): Element;
  splitSin(z: Numbers): Element;
  splitCos(z: Numbers): Element;
  splitQuaternionToMatrix(q: Numbers): Element;
  splitQuaternionFromMatrix(m: Numbers): Element;
  splitFromPolar(rho: number, phi: number): Element;
  splitQuaternionKind(q: Numbers): number;
  isHurwitz(x: Numbers): boolean;
  isIntegralOctonion(order: number, x: Numbers): boolean;
  hurwitzMul(a: Numbers, b: Numbers): Element;
  hurwitzNorm(a: Numbers): number;
  integralOctonionMul(order: number, a: Numbers, b: Numbers): Element;
  octonionNorm(order: number, a: Numbers): number;
  hurwitzCount(n: number): number;
  octonionCount(n: number): number;
  hurwitzForEach(n: number): Element;
  octonionForEach(order: number, n: number): Element;
  hurwitzUnit(index: number): Element;
  octonionUnit(order: number, index: number): Element;
  hurwitzNearest(p: Numbers): Element;
  hurwitzNearestExact(num: Numbers, den: Numbers): Element;
  octonionNearest(order: number, p: Numbers): Element;
  octonionNearestExact(order: number, num: Numbers, den: Numbers): Element;
  hurwitzDivRemRight(a: Numbers, b: Numbers): Element;
  hurwitzDivRemLeft(a: Numbers, b: Numbers): Element;
  octonionDivRemRight(order: number, a: Numbers, b: Numbers): Element;
  octonionDivRemLeft(order: number, a: Numbers, b: Numbers): Element;
  zeroDivisorWorkLen(levels: number): number;
  isZeroDivisorIn(sig: Numbers, side: number, v: Numbers): boolean;
  isZeroDivisorFloatIn(sig: Numbers, side: number, v: Numbers): number;
  annihilatorIn(sig: Numbers, side: number, v: Numbers): Element;
  annihilatorFloatIn(sig: Numbers, side: number, v: Numbers): Element;
  twoTermZeroDivisorCount(levels: number): Element;
  twoTermZeroDivisorPlanes(levels: number): Element;
  annihilatorAngles(v: Numbers, u: Numbers): Element;
  zeroDivisorFromOctonions(a: Numbers, b: Numbers): Element;
  derivationMatrix(a: Numbers, b: Numbers): Element;
  isDerivation(m: Numbers): boolean;
  isAutomorphism(m: Numbers): boolean;
  derivationBasis(): Element;
  automorphismFromTriple(u: Numbers): Element;
  trialityMatrices(u: Numbers): Element;
  trialityIdentityHolds(u: Numbers, x: Numbers, y: Numbers): boolean;
  derivationMatrixI64(a: Numbers, b: Numbers): Element;
  isDerivationI64(m: Numbers): boolean;
  isAutomorphismI64(m: Numbers): boolean;
  derivationBasisI64(): Element;
  automorphismFromTripleI64(u: Numbers): Element;
  trialityMatricesI64(u: Numbers): Element;
  trialityIdentityHoldsI64(u: Numbers, x: Numbers, y: Numbers): boolean;
  derivationDefect(m: Numbers): number;
  automorphismDefect(m: Numbers): number;
  automorphismFromTripleFloat(u: Numbers, tol: number): Element;
  expDerivation(d: Numbers): Element;
  rotationFromMatrix(matrix: Numbers): Element;
  toAxisAngle(q: Numbers): Element;
  fromRotationVector(vector: Numbers): Element;
  toRotationVector(q: Numbers): Element;
  fromEuler(angles: Numbers, order: number): Element;
  toEuler(q: Numbers, order: number): Element;
  meanRotation(quaternions: Numbers, weights: Numbers): Element;
}

export interface Precision extends Functions {
  call(name: string, args: Numbers): number[];
}

export type DivRem = Readonly<{ quotient: Element; remainder: Element }>;
export type TwoTermCounts = Readonly<{ elements: number; planes: number }>;
export type DerivationExp = Readonly<{ matrix: Element; defect: number }>;

/**
 * Integral quaternions and octonions (integers in doubled coordinates, exact up to 2^53), zero
 * divisors to dimension 64 and octonion symmetries. A matrix of 8 by 8 is 64 numbers, row by row.
 */
export interface OctonionFunctions extends NumberOctonionFunctions {
  isHurwitz(x: Numbers): boolean;
  isIntegralOctonion(order: number, x: Numbers): boolean;
  hurwitzMul(a: Numbers, b: Numbers): Element;
  hurwitzNorm(a: Numbers): number;
  integralOctonionMul(order: number, a: Numbers, b: Numbers): Element;
  octonionNorm(order: number, a: Numbers): number;
  hurwitzCount(n: number): number;
  octonionCount(n: number): number;
  hurwitzForEach(n: number): ReadonlyArray<Element>;
  octonionForEach(order: number, n: number): ReadonlyArray<Element>;
  hurwitzUnit(index: number): Element;
  octonionUnit(order: number, index: number): Element;
  hurwitzNearest(p: Numbers): Element;
  hurwitzNearestExact(num: Numbers, den: Numbers): Element;
  octonionNearest(order: number, p: Numbers): Element;
  octonionNearestExact(order: number, num: Numbers, den: Numbers): Element;
  hurwitzDivRemRight(a: Numbers, b: Numbers): DivRem;
  hurwitzDivRemLeft(a: Numbers, b: Numbers): DivRem;
  octonionDivRemRight(order: number, a: Numbers, b: Numbers): DivRem;
  octonionDivRemLeft(order: number, a: Numbers, b: Numbers): DivRem;
  zeroDivisorWorkLen(levels: number): number;
  isZeroDivisorIn(sig: Numbers, side: number, v: Numbers): boolean;
  isZeroDivisorFloatIn(sig: Numbers, side: number, v: Numbers): number;
  annihilatorIn(sig: Numbers, side: number, v: Numbers): ReadonlyArray<Element>;
  annihilatorFloatIn(sig: Numbers, side: number, v: Numbers): ReadonlyArray<Element>;
  twoTermZeroDivisorCount(levels: number): TwoTermCounts;
  twoTermZeroDivisorPlanes(levels: number): ReadonlyArray<Element>;
  annihilatorAngles(v: Numbers, u: Numbers): Element;
  zeroDivisorFromOctonions(a: Numbers, b: Numbers): Element;
  derivationMatrix(a: Numbers, b: Numbers): Element;
  isDerivation(m: Numbers): boolean;
  isAutomorphism(m: Numbers): boolean;
  derivationBasis(): Element;
  automorphismFromTriple(u: Numbers): Element;
  trialityMatrices(u: Numbers): Element;
  trialityIdentityHolds(u: Numbers, x: Numbers, y: Numbers): boolean;
  derivationMatrixI64(a: Numbers, b: Numbers): Element;
  isDerivationI64(m: Numbers): boolean;
  isAutomorphismI64(m: Numbers): boolean;
  derivationBasisI64(): Element;
  automorphismFromTripleI64(u: Numbers): Element;
  trialityMatricesI64(u: Numbers): Element;
  trialityIdentityHoldsI64(u: Numbers, x: Numbers, y: Numbers): boolean;
  derivationDefect(m: Numbers): number;
  automorphismDefect(m: Numbers): number;
  automorphismFromTripleFloat(u: Numbers, tol: number): Element;
  expDerivation(d: Numbers): DerivationExp;
}

export type Fractions = Readonly<{ num: Element; den: Element }>;
export type Uncertain = Readonly<{ value: Element; cov: Element }>;

/**
 * Exact division, determinants and the uncertain quotient. Fractions are a numerator list and a
 * denominator list (integers, exact up to 2^53). A covariance is dim by dim numbers, row by row.
 * Steps of `evaluateU`: input number k from 0, then -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv.
 */
export interface DivisionFunctions extends NumberDivisionFunctions {
  associatorExact(sig: Numbers, aNum: Numbers, aDen: Numbers, bNum: Numbers, bDen: Numbers, cNum: Numbers, cDen: Numbers): Fractions;
  inverseExact(sig: Numbers, aNum: Numbers, aDen: Numbers): Fractions;
  divRightExact(sig: Numbers, aNum: Numbers, aDen: Numbers, bNum: Numbers, bDen: Numbers): Fractions;
  divLeftExact(sig: Numbers, aNum: Numbers, aDen: Numbers, bNum: Numbers, bDen: Numbers): Fractions;
  zeroDivisorQuartic(v: Numbers): number;
  leftDeterminant(v: Numbers): number;
  divRightU(sig: Numbers, a: Numbers, b: Numbers, covA: Numbers, covB: Numbers): Uncertain;
  divLeftU(sig: Numbers, a: Numbers, b: Numbers, covA: Numbers, covB: Numbers): Uncertain;
  evaluateU(sig: Numbers, steps: Numbers, count: number, inputs: Numbers, covs: Numbers): Uncertain;
}

export interface DivisionCalls extends DivisionFunctions {
  call(name: string, args: Numbers): number[];
}

export type NextBracketing = Readonly<{ changed: boolean; word: Element }>;

/**
 * The bracketed products and the guaranteed bounds. A step is one number: k >= 0 is Input(k), and
 * -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv. An interval element is lo and hi of each
 * coefficient (2 * dim numbers); a list of elements is one flat list.
 */
export interface BracketFunctions extends NumberBracketFunctions {
  checkExpression(inputCount: number, steps: Numbers): number;
  leftBracketing(n: number): Element;
  rightBracketing(n: number): Element;
  balancedBracketing(n: number): Element;
  bracketingCount(n: number): number;
  nextBracketing(word: Numbers): NextBracketing;
  conjInterval(sig: Numbers, a: Numbers): Element;
  associatorInterval(sig: Numbers, a: Numbers, b: Numbers, c: Numbers): Element;
  evaluateInterval(sig: Numbers, steps: Numbers, inputCount: number, inputs: Numbers): Element;
  productAllOrdersInterval(sig: Numbers, count: number, factors: Numbers): Element;
}

export interface BracketCalls extends BracketFunctions {
  call(name: string, args: Numbers): number[];
}

export interface OctonionCalls extends OctonionFunctions {
  call(name: string, args: Numbers): number[];
}

/**
 * Products of elements with N = 2^k parts, k from 1 to 12 (`gammas` has k values, each -1 or +1,
 * level 1 first). All numbers are f64. Counts are exact up to 2^53.
 */
export interface LargeFunctions extends NumberLargeFunctions {
  largeWorkLen(n: number): number;
  mulLarge(gammas: Numbers, a: Numbers, b: Numbers): Element;
  mulLargeFast(gammas: Numbers, a: Numbers, b: Numbers): Element;
  mulLargeDirect(gammas: Numbers, a: Numbers, b: Numbers): Element;
  conjLarge(gammas: Numbers, a: Numbers): Element;
  normLarge(gammas: Numbers, a: Numbers): number;
  largeFastMultiplicationCount(gammas: Numbers): number;
  largeMultiplicationCount(gammas: Numbers): number;
}

export interface LargeCalls extends LargeFunctions {
  call(name: string, args: Numbers): number[];
}

export interface Algebras {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: string[];
  readonly f64: Precision;
  readonly octonion: OctonionCalls;
  readonly octonionNames: string[];
  readonly division: DivisionCalls;
  readonly divisionNames: string[];
  readonly bracket: BracketCalls;
  readonly bracketNames: string[];
  readonly large: LargeCalls;
  readonly largeNames: string[];
}

/** With no argument, loads algebras.wasm packaged next to algebras.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Algebras>;
