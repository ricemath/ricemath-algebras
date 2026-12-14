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
];

/** Write an argument the way a person types it in a cell. */
function typed(arg: Arg): string {
  return typeof arg === "number" ? String(arg) : "{" + arg.join(",") + "}";
}

function format(value: unknown): string {
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (typeof value === "number") return value.toPrecision(12);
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
