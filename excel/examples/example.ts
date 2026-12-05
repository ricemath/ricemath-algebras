import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import { dual_sin, exp, inverse, norm, split_polar, norm as invalidRange } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function format(value: number | number[][]): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value.map((row): string => row.map((cell): string => cell.toPrecision(12)).join(", ")).join("; ");
}

const examples: readonly [string, () => number | number[][]][] = [
  ["=ALGEBRAS.NORM({-1},{3,4})", (): number => norm([[-1]], [[3, 4]])],
  ["=ALGEBRAS.INVERSE({-1},{1,2})", (): number[][] => inverse([[-1]], [[1, 2]])],
  ["=ALGEBRAS.EXP({-1},{0,1})", (): number[][] => exp([[-1]], [[0, 1]])],
  ["=ALGEBRAS.DUAL_SIN({0.5,1})", (): number[][] => dual_sin([[0.5, 1]])],
  ["=ALGEBRAS.SPLIT_POLAR({2,1})", (): number[][] => split_polar([[2, 1]])],
  ["=ALGEBRAS.INVERSE({-1},{0,0})", (): number[][] => inverse([[-1]], [[0, 0]])],
  ["=ALGEBRAS.NORM({-1},{3})", (): number => invalidRange([[-1]], [[3]])],
];

console.log("Formula | Result (columns separated by commas; rows by semicolons)");
for (const [formula, calculate] of examples) {
  let result: string;
  try {
    result = format(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}
