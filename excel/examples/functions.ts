import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath)
  throw new Error("Usage: node --experimental-strip-types functions.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

type Arg = number | number[];
const quat = [-1, -1];
const octo = [-1, -1, -1];
const sed = [-1, -1, -1, -1];
const unit = (n: number, k: number): number[] =>
  Array.from({ length: n }, (_, i): number => (i === k ? 1 : 0));
const q = [1, 2, 3, 4];
const d = [0.5, 1];
// Point intervals: each coefficient has the same lower and upper end.
const pa = [1, 1, 2, 2, -1, -1, 0.5, 0.5];
const pb = [0, 0, 1, 1, 2, 2, -1, -1];
const pc = [2, 2, -1, -1, 1, 1, 1, 1];

/** One example call of each function: the Excel name and its arguments. */
const examples: readonly [string, Arg[]][] = [
  ["BASIS_PRODUCT", [quat, 1, 2]],
  ["MUL", [quat, q, [5, 6, 7, 8]]],
  ["CONJ", [quat, q]],
  ["NORM", [quat, q]],
  ["INVERSE", [quat, q]],
  ["DIV_RIGHT", [quat, q, unit(4, 1)]],
  ["DIV_LEFT", [quat, q, unit(4, 1)]],
  ["COMMUTATOR", [quat, unit(4, 1), unit(4, 2)]],
  ["ASSOCIATOR", [octo, unit(8, 1), unit(8, 2), unit(8, 4)]],
  ["MOUFANG_LEFT", [octo, unit(8, 1), unit(8, 2), unit(8, 4)]],
  ["MOUFANG_RIGHT", [octo, unit(8, 1), unit(8, 2), unit(8, 4)]],
  ["MOUFANG_MIDDLE", [octo, unit(8, 1), unit(8, 2), unit(8, 4)]],
  ["EXP", [[-1], [0, 1]]],
  ["LN", [[-1], [1, 1]]],
  ["DUAL_SIN", [d]],
  ["DUAL_COS", [d]],
  ["DUAL_TAN", [d]],
  ["DUAL_SINH", [d]],
  ["DUAL_COSH", [d]],
  ["DUAL_TANH", [d]],
  ["DUAL_ATAN", [d]],
  ["DUAL_SQRT", [[4, 1]]],
  ["DUAL_POWF", [[2, 1], 3]],
  ["DUAL_ASIN", [d]],
  ["DUAL_ACOS", [d]],
  ["DUAL_ASINH", [d]],
  ["DUAL_ACOSH", [[2, 1]]],
  ["DUAL_ATANH", [d]],
  ["DUAL_EXP_M1", [d]],
  ["DUAL_LN_1P", [d]],
  ["POWF", [[-1], [1, 1], 2]],
  ["SIN", [[-1], [0, 1]]],
  ["COS", [[-1], [0, 1]]],
  ["SINH", [[-1], [0, 1]]],
  ["COSH", [[-1], [0, 1]]],
  ["LEFT_MUL_MATRIX", [[-1], [1, 2]]],
  ["RIGHT_MUL_MATRIX", [[-1], [1, 2]]],
  ["CROSS7", [unit(7, 0), unit(7, 1)]],
  ["ASSOCIATOR_EXACT", [[-1], [1, 2], [1, 1], [3, 4], [1, 1], [5, 6], [1, 1]]],
  ["INVERSE_EXACT", [[-1], [1, 2], [2, 3]]],
  [
    "DIV_RIGHT_EXACT",
    [
      [-1, -1],
      [1, 2, 3, 4],
      [1, 1, 1, 1],
      [1, 0, 0, 0],
      [2, 1, 1, 1],
    ],
  ],
  [
    "DIV_LEFT_EXACT",
    [
      [-1, -1],
      [1, 2, 3, 4],
      [1, 1, 1, 1],
      [1, 0, 0, 0],
      [2, 1, 1, 1],
    ],
  ],
  ["ZERO_DIVISOR_QUARTIC", [[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]]],
  ["LEFT_DETERMINANT", [[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]]],
  ["DIV_RIGHT_U", [[-1], [1, 2], [2, 1], [0.01, 0, 0, 0.01], [0.01, 0, 0, 0.01]]],
  ["DIV_LEFT_U", [[-1], [1, 2], [2, 1], [0.01, 0, 0, 0.01], [0.01, 0, 0, 0.01]]],
  ["EVALUATE_U", [[], [0, 0, -1], 1, [2], [0.25]]],
  ["TWO_TERM_ZERO_DIVISORS", [sed, 2]],
  [
    "IS_ZERO_DIVISOR_PAIR",
    [
      sed,
      [...unit(16, 1).map((v, i): number => (i === 10 ? 1 : v))],
      [...unit(16, 4).map((v, i): number => (i === 15 ? -1 : v))],
    ],
  ],
  ["IS_COMMUTATIVE", [quat]],
  ["IS_ASSOCIATIVE", [quat]],
  ["IS_ALTERNATIVE", [octo]],
  ["IS_FLEXIBLE", [octo]],
  ["IS_COMPOSITION", [octo]],
  ["SPLIT_POLAR", [[2, 1]]],
  ["TO_NULL_BASIS", [[2, 1]]],
  ["FROM_NULL_BASIS", [[3, 1]]],
  ["SPLIT_SQRT", [[2, 1]]],
  ["SPLIT_SIN", [[0.5, 0.25]]],
  ["SPLIT_COS", [[0.5, 0.25]]],
  ["SPLIT_QUATERNION_TO_MATRIX", [q]],
  ["SPLIT_QUATERNION_FROM_MATRIX", [q]],
  ["SPLIT_QUATERNION_KIND", [q]],
  ["SPLIT_FROM_POLAR", [2, 0.5]],
  ["IS_HURWITZ", [[1, 1, 1, 1]]],
  ["IS_INTEGRAL_OCTONION", [1, [2, 0, 0, 0, 0, 0, 0, 0]]],
  [
    "HURWITZ_MUL",
    [
      [2, 0, 0, 0],
      [1, 1, 1, 1],
    ],
  ],
  ["HURWITZ_NORM", [[1, 1, 1, 1]]],
  ["INTEGRAL_OCTONION_MUL", [1, [2, 0, 0, 0, 0, 0, 0, 0], [0, 2, 0, 0, 0, 0, 0, 0]]],
  ["OCTONION_NORM", [1, [0, 2, 0, 0, 0, 0, 0, 0]]],
  ["HURWITZ_COUNT", [3]],
  ["OCTONION_COUNT", [2]],
  ["HURWITZ_FOR_EACH", [1]],
  ["OCTONION_FOR_EACH", [1, 1]],
  ["HURWITZ_UNIT", [3]],
  ["OCTONION_UNIT", [1, 5]],
  ["HURWITZ_NEAREST", [[0.3, 0.4, 0.9, 1.2]]],
  [
    "HURWITZ_NEAREST_EXACT",
    [
      [1, 2, 3, 4],
      [3, 3, 5, 7],
    ],
  ],
  ["LARGE_MUL", [quat, q, [5, 6, 7, 8]]],
  ["LARGE_MUL_FAST", [quat, q, [5, 6, 7, 8]]],
  ["LARGE_MUL_DIRECT", [quat, q, [5, 6, 7, 8]]],
  ["LARGE_CONJ", [quat, q]],
  ["LARGE_NORM", [quat, q]],
  ["LARGE_WORK_LEN", [8]],
  ["LARGE_FAST_MULT_COUNT", [octo]],
  ["LARGE_MULT_COUNT", [octo]],
  ["OCTONION_NEAREST", [1, [0.3, 0.4, 0.9, 1.2, 0.1, 0.2, 0.7, 0.8]]],
  ["OCTONION_NEAREST_EXACT", [1, [1, 1, 1, 1, 1, 1, 1, 1], [3, 3, 3, 3, 3, 3, 3, 3]]],
  [
    "HURWITZ_DIV_REM_RIGHT",
    [
      [9, 5, 3, 7],
      [2, 2, 0, 0],
    ],
  ],
  [
    "HURWITZ_DIV_REM_LEFT",
    [
      [9, 5, 3, 7],
      [2, 2, 0, 0],
    ],
  ],
  ["OCTONION_DIV_REM_RIGHT", [1, [9, 5, 3, 7, 1, 1, 1, 1], [0, 2, 0, 0, 0, 0, 0, 0]]],
  ["OCTONION_DIV_REM_LEFT", [1, [9, 5, 3, 7, 1, 1, 1, 1], [0, 2, 0, 0, 0, 0, 0, 0]]],
  ["ZERO_DIVISOR_WORK_LEN", [4]],
  ["IS_ZERO_DIVISOR_IN", [[-1, -1, -1, -1], 0, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]]],
  [
    "IS_ZERO_DIVISOR_FLOAT_IN",
    [[-1, -1, -1, -1], 0, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]],
  ],
  ["ANNIHILATOR_IN", [[-1, -1, -1, -1], 0, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]]],
  ["ANNIHILATOR_FLOAT_IN", [[-1, -1, -1, -1], 1, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]]],
  ["TWO_TERM_ZERO_DIVISOR_COUNT", [4]],
  ["TWO_TERM_ZERO_DIVISOR_PLANES", [4]],
  [
    "ANNIHILATOR_ANGLES",
    [
      [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
      [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0],
    ],
  ],
  [
    "ZERO_DIVISOR_FROM_OCTONIONS",
    [
      [1, 0, 0, 0, 0, 0, 0],
      [0, 1, 0, 0, 0, 0, 0],
    ],
  ],
  [
    "DERIVATION_MATRIX",
    [
      [0, 1, 0, 0, 0, 0, 0, 0],
      [0, 0, 1, 0, 0, 0, 0, 0],
    ],
  ],
  [
    "IS_DERIVATION",
    [
      [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
      ],
    ],
  ],
  [
    "IS_AUTOMORPHISM",
    [
      [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        0, 1,
      ],
    ],
  ],
  ["DERIVATION_BASIS", []],
  [
    "AUTOMORPHISM_FROM_TRIPLE",
    [[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]],
  ],
  ["TRIALITY_MATRICES", [[0, 1, 0, 0, 0, 0, 0, 0]]],
  [
    "TRIALITY_IDENTITY_HOLDS",
    [
      [0, 1, 0, 0, 0, 0, 0, 0],
      [0, 0, 1, 0, 0, 0, 0, 0],
      [0, 0, 0, 0, 1, 0, 0, 0],
    ],
  ],
  [
    "DERIVATION_MATRIX_I64",
    [
      [0, 1, 0, 0, 0, 0, 0, 0],
      [0, 0, 1, 0, 0, 0, 0, 0],
    ],
  ],
  [
    "IS_DERIVATION_I64",
    [
      [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
      ],
    ],
  ],
  [
    "IS_AUTOMORPHISM_I64",
    [
      [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        0, 1,
      ],
    ],
  ],
  ["DERIVATION_BASIS_I64", []],
  [
    "AUTOMORPHISM_FROM_TRIPLE_I64",
    [[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]],
  ],
  ["TRIALITY_MATRICES_I64", [[0, 1, 0, 0, 0, 0, 0, 0]]],
  [
    "TRIALITY_IDENTITY_HOLDS_I64",
    [
      [0, 1, 0, 0, 0, 0, 0, 0],
      [0, 0, 1, 0, 0, 0, 0, 0],
      [0, 0, 0, 0, 1, 0, 0, 0],
    ],
  ],
  [
    "DERIVATION_DEFECT",
    [
      [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        0, 1,
      ],
    ],
  ],
  [
    "AUTOMORPHISM_DEFECT",
    [
      [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        0, 1,
      ],
    ],
  ],
  [
    "AUTOMORPHISM_FROM_TRIPLE_FLOAT",
    [[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], 1e-12],
  ],
  [
    "EXP_DERIVATION",
    [
      [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
      ],
    ],
  ],
  ["CHECK_EXPRESSION", [2, [0, 1, -1]]],
  ["LEFT_BRACKETING", [4]],
  ["RIGHT_BRACKETING", [4]],
  ["BALANCED_BRACKETING", [4]],
  ["BRACKETING_COUNT", [5]],
  ["NEXT_BRACKETING", [[0, 1, -1, 2, -1]]],
  ["CONJ_INTERVAL", [quat, pa]],
  ["ASSOCIATOR_INTERVAL", [quat, pa, pb, pc]],
  ["EVALUATE_INTERVAL", [quat, [0, 1, -1, 2, -1], 3, [...pa, ...pb, ...pc]]],
  ["PRODUCT_ALL_ORDERS_INTERVAL", [quat, 3, [...pa, ...pb, ...pc]]],
  ["ROTATION_FROM_MATRIX", [[1, 0, 0, 0, 1, 0, 0, 0, 1]]],
  ["TO_AXIS_ANGLE", [[0.5, 0.5, 0.5, 0.5]]],
  ["FROM_ROTATION_VECTOR", [[0, 0, 1]]],
  ["TO_ROTATION_VECTOR", [[0.5, 0.5, 0.5, 0.5]]],
  ["FROM_EULER", [[0.3, 0.7, -1.2], 0]],
  ["TO_EULER", [[0.5, 0.5, 0.5, 0.5], 3]],
  ["MEAN_ROTATION", [[1, 0, 0, 0], [1]]],
];

/** Write an argument the way a person types it in a cell. */
function typed(arg: Arg): string {
  return typeof arg === "number" ? String(arg) : "{" + arg.join(",") + "}";
}

function format(value: unknown): string {
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (typeof value === "number") return value.toPrecision(12);
  const cells = (value as number[][]).flat();
  // A long result shows its first 24 cells and the count of all cells.
  if (cells.length > 24)
    return (
      cells
        .slice(0, 24)
        .map((c): string => c.toPrecision(12))
        .join("; ") + `; ... (${String(cells.length)} cells)`
    );
  return (value as number[][])
    .map((row): string => row.map((c): string => c.toPrecision(12)).join(", "))
    .join("; ");
}

/** Run one example and return its line `formula | result`. */
function line(id: string, args: Arg[]): string {
  const f = (fn as unknown as Record<string, ((...a: unknown[]) => unknown) | undefined>)[
    id.toLowerCase()
  ];
  if (f === undefined) throw new Error("No function " + id);
  const formula = "=ALGEBRAS." + id + "(" + args.map(typed).join(",") + ")";
  let result: string;
  try {
    result = format(f(...args.map((a): unknown => (typeof a === "number" ? a : [a]))));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    result = error.message;
  }
  return formula + " | " + result;
}

for (const [id, args] of examples) console.log(line(id, args));
