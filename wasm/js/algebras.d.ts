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

export interface Functions {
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
}

export interface Precision extends Functions {
  call(name: string, args: Numbers): number[];
}

export interface Algebras {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: string[];
  readonly f64: Precision;
}

/** With no argument, loads algebras.wasm packaged next to algebras.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Algebras>;
