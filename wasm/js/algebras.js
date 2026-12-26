// JavaScript wrapper of the algebras WebAssembly module. ES module for Node 22 and browsers.
// The wrapper computes nothing: every number comes from the module. See docs/wasm.md.

/** Status codes: the C kinds and the call status of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

/** A failed call: the status, the kind name, the faulty argument and the reason. */
export class AlgebrasError extends Error {
  /**
   * @param {number} status The status of the call.
   * @param {string} code The kind name of the status.
   * @param {string} input The detail field: the name of the faulty argument.
   * @param {string} reason What is wrong.
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'AlgebrasError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * The numeric wire ABI exported by the module built in wasm/src/lib.rs.
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_algebras_wasm_error_ptr: () => number,
 *   rm_algebras_wasm_status_name: (status: number) => number,
 *   rm_algebras_wasm_args: (length: number) => number,
 *   rm_algebras_wasm_call: (index: number) => number,
 *   rm_algebras_wasm_result_len: () => number,
 *   rm_algebras_wasm_result_ptr: () => number,
 *   rm_algebras_wasm_function_count: () => number,
 *   rm_algebras_wasm_function_name: (index: number) => number,
 *   rm_algebras_wasm_large_call: (index: number) => number,
 *   rm_algebras_wasm_large_count: () => number,
 *   rm_algebras_wasm_large_name: (index: number) => number,
 *   rm_algebras_wasm_octonion_call: (index: number) => number,
 *   rm_algebras_wasm_octonion_count: () => number,
 *   rm_algebras_wasm_octonion_name: (index: number) => number,
<<<<<<< HEAD
 *   rm_algebras_wasm_division_call: (index: number) => number,
 *   rm_algebras_wasm_division_count: () => number,
 *   rm_algebras_wasm_division_name: (index: number) => number,
=======
 *   rm_algebras_wasm_bracket_call: (index: number) => number,
 *   rm_algebras_wasm_bracket_count: () => number,
 *   rm_algebras_wasm_bracket_name: (index: number) => number,
>>>>>>> origin/dev-002
 *   rm_algebras_wasm_version: () => number
 * }} ModuleExports
 */

const PREFIX = 'rm_algebras_';
const DETAIL_BYTES = 208;

// One row per function: member, function name after the prefix, argument names with a kind
// (S = signature, L = list with length slot, R = list without length, N = number), result kind
// (e = element list, d = dual, s = number, b = flag, p = basis product, z = zero divisors).
const TABLE = [
  ['basisProduct', 'basis_product', 'sig:S,i:N,j:N', 'p'],
  ['cdMul', 'cd_mul', 'sig:S,a:L,b:R', 'e'],
  ['cdConj', 'cd_conj', 'sig:S,a:R', 'e'],
  ['divisionInverse', 'division_inverse', 'sig:S,a:R', 'e'],
  ['divisionDivRight', 'division_div_right', 'sig:S,a:L,b:R', 'e'],
  ['divisionDivLeft', 'division_div_left', 'sig:S,a:L,b:R', 'e'],
  ['divisionCommutator', 'division_commutator', 'sig:S,a:L,b:R', 'e'],
  ['divisionAssociator', 'division_associator', 'sig:S,a:L,b:L,c:R', 'e'],
  ['divisionMoufangLeft', 'division_moufang_left', 'sig:S,a:L,b:L,c:R', 'e'],
  ['divisionMoufangRight', 'division_moufang_right', 'sig:S,a:L,b:L,c:R', 'e'],
  ['divisionMoufangMiddle', 'division_moufang_middle', 'sig:S,a:L,b:L,c:R', 'e'],
  ['cdNorm', 'cd_norm', 'sig:S,a:R', 's'],
  ['dualSin', 'dual_sin', 'x:R', 'd'],
  ['dualCos', 'dual_cos', 'x:R', 'd'],
  ['dualTan', 'dual_tan', 'x:R', 'd'],
  ['dualSinh', 'dual_sinh', 'x:R', 'd'],
  ['dualCosh', 'dual_cosh', 'x:R', 'd'],
  ['dualTanh', 'dual_tanh', 'x:R', 'd'],
  ['dualAtan', 'dual_atan', 'x:R', 'd'],
  ['dualSqrt', 'dual_sqrt', 'x:R', 'd'],
  ['dualPowf', 'dual_powf', 'x:R,p:N', 'd'],
  ['dualAsin', 'dual_asin', 'x:R', 'd'],
  ['dualAcos', 'dual_acos', 'x:R', 'd'],
  ['dualAsinh', 'dual_asinh', 'x:R', 'd'],
  ['dualAcosh', 'dual_acosh', 'x:R', 'd'],
  ['dualAtanh', 'dual_atanh', 'x:R', 'd'],
  ['dualExpM1', 'dual_exp_m1', 'x:R', 'd'],
  ['dualLn1p', 'dual_ln_1p', 'x:R', 'd'],
  ['exp', 'exp', 'sig:S,a:R', 'e'],
  ['ln', 'ln', 'sig:S,a:R', 'e'],
  ['powf', 'powf', 'sig:S,a:L,p:N', 'e'],
  ['sin', 'sin', 'sig:S,a:R', 'e'],
  ['cos', 'cos', 'sig:S,a:R', 'e'],
  ['sinh', 'sinh', 'sig:S,a:R', 'e'],
  ['cosh', 'cosh', 'sig:S,a:R', 'e'],
  ['leftMulMatrix', 'left_mul_matrix', 'sig:S,a:R', 'e'],
  ['rightMulMatrix', 'right_mul_matrix', 'sig:S,a:R', 'e'],
  ['cross7', 'cross7', 'u:R,v:R', 'e'],
  ['twoTermZeroDivisors', 'two_term_zero_divisors', 'sig:S,capacity:N', 'z'],
  ['isZeroDivisorPair', 'is_zero_divisor_pair', 'sig:S,a:L,b:R', 'b'],
  ['isCommutative', 'is_commutative', 'sig:S', 'b'],
  ['isAssociative', 'is_associative', 'sig:S', 'b'],
  ['isAlternative', 'is_alternative', 'sig:S', 'b'],
  ['isFlexible', 'is_flexible', 'sig:S', 'b'],
  ['isComposition', 'is_composition', 'sig:S', 'b'],
  ['splitPolar', 'split_polar', 'z:R', 'e'],
  ['toNullBasis', 'to_null_basis', 'z:R', 'e'],
  ['fromNullBasis', 'from_null_basis', 'p:R', 'e'],
  ['splitSqrt', 'split_sqrt', 'z:R', 'e'],
  ['splitSin', 'split_sin', 'z:R', 'e'],
  ['splitCos', 'split_cos', 'z:R', 'e'],
  ['splitQuaternionToMatrix', 'split_quaternion_to_matrix', 'q:R', 'e'],
  ['splitQuaternionFromMatrix', 'split_quaternion_from_matrix', 'm:R', 'e'],
  ['splitFromPolar', 'split_from_polar', 'rho:N,phi:N', 'e'],
  ['splitQuaternionKind', 'split_quaternion_kind', 'q:R', 's'],
  // Integral octonions (integers are exact up to 2^53; coordinates are doubled), zero divisors and
  // octonion symmetries. Fixed-size lists have no length slot; the matrices have 64 entries by row.
  ['isHurwitz', 'is_hurwitz', 'x:R', 'b'],
  ['isIntegralOctonion', 'is_integral_octonion', 'order:N,x:R', 'b'],
  ['hurwitzMul', 'hurwitz_mul', 'a:R,b:R', 'e'],
  ['hurwitzNorm', 'hurwitz_norm', 'a:R', 's'],
  ['integralOctonionMul', 'integral_octonion_mul', 'order:N,a:R,b:R', 'e'],
  ['octonionNorm', 'octonion_norm', 'order:N,a:R', 's'],
  ['hurwitzCount', 'hurwitz_count', 'n:N', 's'],
  ['octonionCount', 'octonion_count', 'n:N', 's'],
  ['hurwitzForEach', 'hurwitz_for_each', 'n:N', 'e'],
  ['octonionForEach', 'octonion_for_each', 'order:N,n:N', 'e'],
  ['hurwitzUnit', 'hurwitz_unit', 'index:N', 'e'],
  ['octonionUnit', 'octonion_unit', 'order:N,index:N', 'e'],
  ['hurwitzNearest', 'hurwitz_nearest', 'p:R', 'e'],
  ['hurwitzNearestExact', 'hurwitz_nearest_exact', 'num:R,den:R', 'e'],
  ['octonionNearest', 'octonion_nearest', 'order:N,p:R', 'e'],
  ['octonionNearestExact', 'octonion_nearest_exact', 'order:N,num:R,den:R', 'e'],
  ['hurwitzDivRemRight', 'hurwitz_div_rem_right', 'a:R,b:R', 'e'],
  ['hurwitzDivRemLeft', 'hurwitz_div_rem_left', 'a:R,b:R', 'e'],
  ['octonionDivRemRight', 'octonion_div_rem_right', 'order:N,a:R,b:R', 'e'],
  ['octonionDivRemLeft', 'octonion_div_rem_left', 'order:N,a:R,b:R', 'e'],
  ['zeroDivisorWorkLen', 'zero_divisor_work_len', 'levels:N', 's'],
  ['isZeroDivisorIn', 'is_zero_divisor_in', 'sig:S,side:N,v:R', 'b'],
  ['isZeroDivisorFloatIn', 'is_zero_divisor_float_in', 'sig:S,side:N,v:R', 's'],
  ['annihilatorIn', 'annihilator_in', 'sig:S,side:N,v:R', 'e'],
  ['annihilatorFloatIn', 'annihilator_float_in', 'sig:S,side:N,v:R', 'e'],
  ['twoTermZeroDivisorCount', 'two_term_zero_divisor_count', 'levels:N', 'e'],
  ['twoTermZeroDivisorPlanes', 'two_term_zero_divisor_planes', 'levels:N', 'e'],
  ['annihilatorAngles', 'annihilator_angles', 'v:R,u:R', 'e'],
  ['zeroDivisorFromOctonions', 'zero_divisor_from_octonions', 'a:R,b:R', 'e'],
  ['derivationMatrix', 'derivation_matrix', 'a:R,b:R', 'e'],
  ['isDerivation', 'is_derivation', 'm:R', 'b'],
  ['isAutomorphism', 'is_automorphism', 'm:R', 'b'],
  ['derivationBasis', 'derivation_basis', '', 'e'],
  ['automorphismFromTriple', 'automorphism_from_triple', 'u:R', 'e'],
  ['trialityMatrices', 'triality_matrices', 'u:R', 'e'],
  ['trialityIdentityHolds', 'triality_identity_holds', 'u:R,x:R,y:R', 'b'],
  ['derivationMatrixI64', 'derivation_matrix_i64', 'a:R,b:R', 'e'],
  ['isDerivationI64', 'is_derivation_i64', 'm:R', 'b'],
  ['isAutomorphismI64', 'is_automorphism_i64', 'm:R', 'b'],
  ['derivationBasisI64', 'derivation_basis_i64', '', 'e'],
  ['automorphismFromTripleI64', 'automorphism_from_triple_i64', 'u:R', 'e'],
  ['trialityMatricesI64', 'triality_matrices_i64', 'u:R', 'e'],
  ['trialityIdentityHoldsI64', 'triality_identity_holds_i64', 'u:R,x:R,y:R', 'b'],
  ['derivationDefect', 'derivation_defect', 'm:R', 's'],
  ['automorphismDefect', 'automorphism_defect', 'm:R', 's'],
  ['automorphismFromTripleFloat', 'automorphism_from_triple_float', 'u:R,tol:N', 'e'],
  ['expDerivation', 'exp_derivation', 'd:R', 'e'],
  // Rotation conversions. Quaternions are [w, x, y, z]; a matrix has 9 values by row; the Euler order is
  // the index 0 to 11 (xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz).
  // toAxisAngle returns [x, y, z, angle]; toEuler returns [a, b, c, gimbal] with gimbal 1 at lock.
  ['rotationFromMatrix', 'rotation_from_matrix', 'matrix:R', 'e'],
  ['toAxisAngle', 'to_axis_angle', 'q:R', 'e'],
  ['fromRotationVector', 'from_rotation_vector', 'vector:R', 'e'],
  ['toRotationVector', 'to_rotation_vector', 'q:R', 'e'],
  ['fromEuler', 'from_euler', 'angles:R,order:N', 'e'],
  ['toEuler', 'to_euler', 'q:R,order:N', 'e'],
  ['meanRotation', 'mean_rotation', 'quaternions:L,weights:R', 'e'],
];

// The group of exact division, determinants and uncertain quotients. A list of fractions is a list
// of numerators and a list of denominators (integers, exact up to 2^53); result kinds: f fractions
// (num, den), s integer, u value and covariance (row by row). Steps of evaluateU: input number k
// from 0, then -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv.
const DIVISION_TABLE = [
  ['associatorExact', 'associator_exact', 'sig:S,aNum:R,aDen:R,bNum:R,bDen:R,cNum:R,cDen:R', 'f'],
  ['inverseExact', 'inverse_exact', 'sig:S,aNum:R,aDen:R', 'f'],
  ['divRightExact', 'div_right_exact', 'sig:S,aNum:R,aDen:R,bNum:R,bDen:R', 'f'],
  ['divLeftExact', 'div_left_exact', 'sig:S,aNum:R,aDen:R,bNum:R,bDen:R', 'f'],
  ['zeroDivisorQuartic', 'zero_divisor_quartic', 'v:R', 's'],
  ['leftDeterminant', 'left_determinant', 'v:R', 's'],
  ['divRightU', 'div_right_u', 'sig:S,a:R,b:R,covA:R,covB:R', 'u'],
  ['divLeftU', 'div_left_u', 'sig:S,a:R,b:R,covA:R,covB:R', 'u'],
  ['evaluateU', 'evaluate_u', 'sig:S,steps:S,count:N,inputs:R,covs:R', 'u'],
];

// The group of integral elements, zero divisors and octonion symmetries. Integers are exact up to
// 2^53; result kinds: b flag, s number, e list, q quotient and remainder, l4 l8 l2p lists of
// elements, a annihilator basis, c two-term counts, x exponential of a derivation.
const OCTONION_TABLE = [
  ['isHurwitz', 'is_hurwitz', 'x:R', 'b'],
  ['isIntegralOctonion', 'is_integral_octonion', 'order:N,x:R', 'b'],
  ['hurwitzMul', 'hurwitz_mul', 'a:R,b:R', 'e'],
  ['hurwitzNorm', 'hurwitz_norm', 'a:R', 's'],
  ['integralOctonionMul', 'integral_octonion_mul', 'order:N,a:R,b:R', 'e'],
  ['octonionNorm', 'octonion_norm', 'order:N,a:R', 's'],
  ['hurwitzCount', 'hurwitz_count', 'n:N', 's'],
  ['octonionCount', 'octonion_count', 'n:N', 's'],
  ['hurwitzForEach', 'hurwitz_for_each', 'n:N', 'l4'],
  ['octonionForEach', 'octonion_for_each', 'order:N,n:N', 'l8'],
  ['hurwitzUnit', 'hurwitz_unit', 'index:N', 'e'],
  ['octonionUnit', 'octonion_unit', 'order:N,index:N', 'e'],
  ['hurwitzNearest', 'hurwitz_nearest', 'p:R', 'e'],
  ['hurwitzNearestExact', 'hurwitz_nearest_exact', 'num:R,den:R', 'e'],
  ['octonionNearest', 'octonion_nearest', 'order:N,p:R', 'e'],
  ['octonionNearestExact', 'octonion_nearest_exact', 'order:N,num:R,den:R', 'e'],
  ['hurwitzDivRemRight', 'hurwitz_div_rem_right', 'a:R,b:R', 'q'],
  ['hurwitzDivRemLeft', 'hurwitz_div_rem_left', 'a:R,b:R', 'q'],
  ['octonionDivRemRight', 'octonion_div_rem_right', 'order:N,a:R,b:R', 'q'],
  ['octonionDivRemLeft', 'octonion_div_rem_left', 'order:N,a:R,b:R', 'q'],
  ['zeroDivisorWorkLen', 'zero_divisor_work_len', 'levels:N', 's'],
  ['isZeroDivisorIn', 'is_zero_divisor_in', 'sig:S,side:N,v:R', 'b'],
  ['isZeroDivisorFloatIn', 'is_zero_divisor_float_in', 'sig:S,side:N,v:R', 's'],
  ['annihilatorIn', 'annihilator_in', 'sig:S,side:N,v:R', 'a'],
  ['annihilatorFloatIn', 'annihilator_float_in', 'sig:S,side:N,v:R', 'a'],
  ['twoTermZeroDivisorCount', 'two_term_zero_divisor_count', 'levels:N', 'c'],
  ['twoTermZeroDivisorPlanes', 'two_term_zero_divisor_planes', 'levels:N', 'l2p'],
  ['annihilatorAngles', 'annihilator_angles', 'v:R,u:R', 'e'],
  ['zeroDivisorFromOctonions', 'zero_divisor_from_octonions', 'a:R,b:R', 'e'],
  ['derivationMatrix', 'derivation_matrix', 'a:R,b:R', 'e'],
  ['isDerivation', 'is_derivation', 'm:R', 'b'],
  ['isAutomorphism', 'is_automorphism', 'm:R', 'b'],
  ['derivationBasis', 'derivation_basis', '', 'e'],
  ['automorphismFromTriple', 'automorphism_from_triple', 'u:R', 'e'],
  ['trialityMatrices', 'triality_matrices', 'u:R', 'e'],
  ['trialityIdentityHolds', 'triality_identity_holds', 'u:R,x:R,y:R', 'b'],
  ['derivationMatrixI64', 'derivation_matrix_i64', 'a:R,b:R', 'e'],
  ['isDerivationI64', 'is_derivation_i64', 'm:R', 'b'],
  ['isAutomorphismI64', 'is_automorphism_i64', 'm:R', 'b'],
  ['derivationBasisI64', 'derivation_basis_i64', '', 'e'],
  ['automorphismFromTripleI64', 'automorphism_from_triple_i64', 'u:R', 'e'],
  ['trialityMatricesI64', 'triality_matrices_i64', 'u:R', 'e'],
  ['trialityIdentityHoldsI64', 'triality_identity_holds_i64', 'u:R,x:R,y:R', 'b'],
  ['derivationDefect', 'derivation_defect', 'm:R', 's'],
  ['automorphismDefect', 'automorphism_defect', 'm:R', 's'],
  ['automorphismFromTripleFloat', 'automorphism_from_triple_float', 'u:R,tol:N', 'e'],
  ['expDerivation', 'exp_derivation', 'd:R', 'x'],
];

// The bracketed products and the guaranteed bounds. A step is one number: k >= 0 is Input(k) and
// -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv. An interval element is lo and hi of each
// coefficient, 2 * dim numbers; a list of elements is one flat list. Result kinds: s number,
// e list, w word (list of steps), n next bracketing (flag and word), i interval element.
const BRACKET_TABLE = [
  ['checkExpression', 'check_expression', 'inputCount:N,steps:S', 's'],
  ['leftBracketing', 'left_bracketing', 'n:N', 'e'],
  ['rightBracketing', 'right_bracketing', 'n:N', 'e'],
  ['balancedBracketing', 'balanced_bracketing', 'n:N', 'e'],
  ['bracketingCount', 'bracketing_count', 'n:N', 's'],
  ['nextBracketing', 'next_bracketing', 'word:S', 'n'],
  ['conjInterval', 'conj_interval', 'sig:S,a:R', 'e'],
  ['associatorInterval', 'associator_interval', 'sig:S,a:R,b:R,c:R', 'e'],
  ['evaluateInterval', 'evaluate_interval', 'sig:S,steps:S,inputCount:N,inputs:R', 'e'],
  ['productAllOrdersInterval', 'product_all_orders_interval', 'sig:S,count:N,factors:R', 'e'],
];

// Products of elements with 2 to 4096 parts (module `large`). Lists have a length slot; gammas
// are -1 or +1, level 1 first. Only f64 numbers are offered.
const LARGE_TABLE = [
  ['largeWorkLen', 'large_work_len', 'n:N', 's'],
  ['mulLarge', 'mul_large', 'gammas:L,a:L,b:L', 'e'],
  ['mulLargeFast', 'mul_large_fast', 'gammas:L,a:L,b:L', 'e'],
  ['mulLargeDirect', 'mul_large_direct', 'gammas:L,a:L,b:L', 'e'],
  ['conjLarge', 'conj_large', 'gammas:L,a:L', 'e'],
  ['normLarge', 'norm_large', 'gammas:L,a:L', 's'],
  ['largeFastMultiplicationCount', 'large_fast_multiplication_count', 'gammas:L', 's'],
  ['largeMultiplicationCount', 'large_multiplication_count', 'gammas:L', 's'],
];

/** @param {Uint8Array} bytes */
const text = (bytes) => {
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
};

/**
 * Reads a NUL-terminated string at an address of the module memory.
 * @param {ModuleExports} ex
 * @param {number} address
 */
const cString = (ex, address) => {
  if (address === 0) return '';
  return text(new Uint8Array(ex.memory.buffer, address));
};

/**
 * @param {string} name
 * @param {string} kind
 * @param {unknown} value
 * @returns {number[]}
 */
const flat = (name, kind, value) => {
  if (kind === 'N') {
    if (typeof value !== 'number') throw new TypeError(`${name} must be a number`);
    return [value];
  }
  if (!Array.isArray(value) && !ArrayBuffer.isView(value)) throw new TypeError(`${name} must be a list`);
  // The public API supplies numeric lists; keep the existing Array.from coercion
  // for other views (including DataView) without adding runtime validation.
  const list = Array.from(/** @type {ArrayLike<number>} */ (value));
  return kind === 'R' ? list : [list.length, ...list];
};

/**
 * @param {string} kind
 * @param {number[]} out
 * @param {number} pairCount
 */
const decode = (kind, out, pairCount) => {
  const chunks = (list, size) => Object.freeze(
    Array.from({ length: Math.floor(list.length / size) }, (_, i) => Object.freeze(list.slice(i * size, (i + 1) * size))),
  );
  switch (kind) {
    case 'q': {
      const half = out.length / 2;
      return Object.freeze({ quotient: Object.freeze(out.slice(0, half)), remainder: Object.freeze(out.slice(half)) });
    }
    case 'f': {
      const half = out.length / 2;
      return Object.freeze({ num: Object.freeze(out.slice(0, half)), den: Object.freeze(out.slice(half)) });
    }
    case 'u': return Object.freeze({ value: Object.freeze(out.slice(0, pairCount)), cov: Object.freeze(out.slice(pairCount)) });
    case 'l4': return chunks(out, 4);
    case 'l8': return chunks(out, 8);
    case 'l2p': return chunks(out.slice(1, 1 + 2 * out[0]), 2);
    case 'a': return chunks(out.slice(1, 1 + out[0] * pairCount), pairCount);
    case 'c': return Object.freeze({ elements: out[0], planes: out[1] });
    case 'x': return Object.freeze({ matrix: Object.freeze(out.slice(0, 64)), defect: out[64] });
    case 'd': return Object.freeze({ value: out[0], derivative: out[1] });
    case 'p': return Object.freeze({ sign: out[0], index: out[1] });
    case 'n': return Object.freeze({ changed: out[0] !== 0, word: Object.freeze(out.slice(1)) });
    case 's': return out[0];
    case 'b': return out[0] !== 0;
    case 'z': {
      const pairs = [];
      for (let k = 0; k < out[0] && k < pairCount; k += 1) {
        const [i, j, s, kk, l, t] = out.slice(1 + 6 * k, 7 + 6 * k);
        pairs.push(Object.freeze({ i, j, s, k: kk, l, t }));
      }
      return Object.freeze({ total: out[0], pairs: Object.freeze(pairs) });
    }
    default: return Object.freeze(out);
  }
};

class Precision {
  #ex;
  #names;
  #caller;

  /**
   * @param {ModuleExports} ex
   * @param {string[]} names
   * @param {string[][]} [table]
<<<<<<< HEAD
   * @param {'rm_algebras_wasm_call' | 'rm_algebras_wasm_octonion_call' | 'rm_algebras_wasm_division_call' | 'rm_algebras_wasm_large_call'} [caller]
=======
   * @param {'rm_algebras_wasm_call' | 'rm_algebras_wasm_octonion_call' | 'rm_algebras_wasm_bracket_call' | 'rm_algebras_wasm_large_call'} [caller]
>>>>>>> origin/dev-002
   */
  constructor(ex, names, table = TABLE, caller = 'rm_algebras_wasm_call') {
    this.#ex = ex;
    this.#names = names;
    this.#caller = caller;
    for (const [member, name, args, result] of table) {
      const spec = args === '' ? [] : args.split(',').map((a) => a.split(':'));
      const full = table === LARGE_TABLE ? name : PREFIX + name;
      Object.defineProperty(this, member, {
        enumerable: true,
        /** @param {...unknown} values */
        value: (...values) => {
          /** @type {number[]} */
          const slots = [];
          spec.forEach(([n, kind], index) => slots.push(...flat(n, kind, values[index])));
          let capacity = name === 'two_term_zero_divisors' ? /** @type {number} */ (values[1]) : 0;
          if (result === 'a' || result === 'u') capacity = 2 ** /** @type {number[]} */ (values[0]).length;
          return decode(result, this.#slots(full, slots), capacity);
        },
      });
    }
  }

  /**
   * Throws the error class for the last status of the module.
   * @param {number} status
   * @returns {never}
   */
  #fail(status) {
    const ex = this.#ex;
    const detail = new Uint8Array(ex.memory.buffer, ex.rm_algebras_wasm_error_ptr(), DETAIL_BYTES);
    const kind = cString(ex, ex.rm_algebras_wasm_status_name(status));
    throw new AlgebrasError(status, kind, text(detail.subarray(48, 80)), text(detail.subarray(80, 208)));
  }

  /**
   * Runs one call and returns a copy of the result slots.
   * @param {string} name
   * @param {number[]} slots
   */
  #slots(name, slots) {
    const number = this.#names.indexOf(name);
    if (number < 0) {
      throw new AlgebrasError(STATUS.BAD_CALL, 'bad_call', '', `unknown function ${String(name)}`);
    }
    const ex = this.#ex;
    const address = ex.rm_algebras_wasm_args(slots.length);
    if (address === 0 && slots.length > 0) this.#fail(STATUS.BAD_CALL);
    new Float64Array(ex.memory.buffer, address, slots.length).set(slots);
    const status = ex[this.#caller](number);
    if (status !== 0) this.#fail(status);
    const count = ex.rm_algebras_wasm_result_len();
    return Array.from(new Float64Array(ex.memory.buffer, ex.rm_algebras_wasm_result_ptr(), count));
  }

  /**
   * Calls a function by its C export name with the wire slots of docs/wasm.md.
   * @param {string} name
   * @param {number[]} args
   * @returns {number[]}
   */
  call(name, args) {
    return this.#slots(name, Array.from(args));
  }
}

/** The file name of the module packaged next to this file (wasm/build-npm.sh copies it). */
const PACKAGED_WASM = 'algebras.wasm';

/**
 * Reads the packaged module: from the file system for a file: URL (Node), else with fetch.
 * @param {URL} url
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes(url) {
  if (url.protocol === 'file:') {
    // Module names in variables: the wrapper type-checks without the Node type declarations.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument, loads algebras.wasm packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
<<<<<<< HEAD
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: string[], f64: Precision, octonion: Precision, octonionNames: string[], division: Precision, divisionNames: string[], large: Precision, largeNames: string[]}>}
=======
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: string[], f64: Precision, octonion: Precision, octonionNames: string[], bracket: Precision, bracketNames: string[], large: Precision, largeNames: string[]}>}
>>>>>>> origin/dev-002
 */
export async function load(source) {
  const bytes = source ?? await packagedBytes(new URL(PACKAGED_WASM, import.meta.url));
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(
    // The public source type also includes views backed by shared buffers;
    // WebAssembly.compile retains responsibility for accepting the buffer.
    /** @type {BufferSource} */ (bytes),
  );
  const instance = await WebAssembly.instantiate(module, {});
  // This loader targets the module's fixed wire ABI.
  const ex = /** @type {ModuleExports} */ (instance.exports);
  const functionNames = [];
  for (let n = 0; n < ex.rm_algebras_wasm_function_count(); n += 1) {
    functionNames.push(cString(ex, ex.rm_algebras_wasm_function_name(n)));
  }
  const octonionNames = [];
  for (let n = 0; n < ex.rm_algebras_wasm_octonion_count(); n += 1) {
    octonionNames.push(cString(ex, ex.rm_algebras_wasm_octonion_name(n)));
  }
<<<<<<< HEAD
  const divisionNames = [];
  for (let n = 0; n < ex.rm_algebras_wasm_division_count(); n += 1) {
    divisionNames.push(cString(ex, ex.rm_algebras_wasm_division_name(n)));
  }
  const division = new Precision(ex, divisionNames, DIVISION_TABLE, 'rm_algebras_wasm_division_call');
=======
  const bracketNames = [];
  for (let n = 0; n < ex.rm_algebras_wasm_bracket_count(); n += 1) {
    bracketNames.push(cString(ex, ex.rm_algebras_wasm_bracket_name(n)));
  }
>>>>>>> origin/dev-002
  const largeNames = [];
  for (let n = 0; n < ex.rm_algebras_wasm_large_count(); n += 1) {
    largeNames.push(cString(ex, ex.rm_algebras_wasm_large_name(n)));
  }
  const version = cString(ex, ex.rm_algebras_wasm_version());
  const octonion = new Precision(ex, octonionNames, OCTONION_TABLE, 'rm_algebras_wasm_octonion_call');
  const bracket = new Precision(ex, bracketNames, BRACKET_TABLE, 'rm_algebras_wasm_bracket_call');
  const large = new Precision(ex, largeNames, LARGE_TABLE, 'rm_algebras_wasm_large_call');
<<<<<<< HEAD
  return { version, exports: ex, functionNames, f64: new Precision(ex, functionNames), octonion, octonionNames, division, divisionNames, large, largeNames };
=======
  return { version, exports: ex, functionNames, f64: new Precision(ex, functionNames), octonion, octonionNames, bracket, bracketNames, large, largeNames };
>>>>>>> origin/dev-002
}
