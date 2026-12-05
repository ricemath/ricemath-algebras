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
