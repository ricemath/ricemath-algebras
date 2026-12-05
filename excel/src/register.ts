import { load } from "../../wasm/js/algebras.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof functions)[keyof typeof functions]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  BASIS_PRODUCT: functions.basis_product,
  MUL: functions.mul,
  CONJ: functions.conj,
  NORM: functions.norm,
  INVERSE: functions.inverse,
  DIV_RIGHT: functions.div_right,
  DIV_LEFT: functions.div_left,
  COMMUTATOR: functions.commutator,
  ASSOCIATOR: functions.associator,
  MOUFANG_LEFT: functions.moufang_left,
  MOUFANG_RIGHT: functions.moufang_right,
  MOUFANG_MIDDLE: functions.moufang_middle,
  EXP: functions.exp,
  LN: functions.ln,
  DUAL_SIN: functions.dual_sin,
  DUAL_COS: functions.dual_cos,
  DUAL_TAN: functions.dual_tan,
  DUAL_SINH: functions.dual_sinh,
  DUAL_COSH: functions.dual_cosh,
  DUAL_TANH: functions.dual_tanh,
  DUAL_ATAN: functions.dual_atan,
  DUAL_SQRT: functions.dual_sqrt,
  DUAL_POWF: functions.dual_powf,
  DUAL_ASIN: functions.dual_asin,
  DUAL_ACOS: functions.dual_acos,
  DUAL_ASINH: functions.dual_asinh,
  DUAL_ACOSH: functions.dual_acosh,
  DUAL_ATANH: functions.dual_atanh,
  DUAL_EXP_M1: functions.dual_exp_m1,
  DUAL_LN_1P: functions.dual_ln_1p,
  POWF: functions.powf,
  SIN: functions.sin,
  COS: functions.cos,
  SINH: functions.sinh,
  COSH: functions.cosh,
  LEFT_MUL_MATRIX: functions.left_mul_matrix,
  RIGHT_MUL_MATRIX: functions.right_mul_matrix,
  CROSS7: functions.cross7,
  TWO_TERM_ZERO_DIVISORS: functions.two_term_zero_divisors,
  IS_ZERO_DIVISOR_PAIR: functions.is_zero_divisor_pair,
  IS_COMMUTATIVE: functions.is_commutative,
  IS_ASSOCIATIVE: functions.is_associative,
  IS_ALTERNATIVE: functions.is_alternative,
  IS_FLEXIBLE: functions.is_flexible,
  IS_COMPOSITION: functions.is_composition,
  SPLIT_POLAR: functions.split_polar,
  TO_NULL_BASIS: functions.to_null_basis,
  FROM_NULL_BASIS: functions.from_null_basis,
  SPLIT_SQRT: functions.split_sqrt,
  SPLIT_SIN: functions.split_sin,
  SPLIT_COS: functions.split_cos,
  SPLIT_QUATERNION_TO_MATRIX: functions.split_quaternion_to_matrix,
  SPLIT_QUATERNION_FROM_MATRIX: functions.split_quaternion_from_matrix,
  SPLIT_QUATERNION_KIND: functions.split_quaternion_kind,
  SPLIT_FROM_POLAR: functions.split_from_polar,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_algebras_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${response.status}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
