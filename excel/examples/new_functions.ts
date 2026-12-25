import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import {
  annihilator_in,
  is_zero_divisor_in,
  octonion_div_rem_right,
  octonion_norm,
  two_term_zero_divisor_count,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types new_functions.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

// Division with remainder of integral octonions of order 1, in doubled coordinates: a = q b + r.
const a = [[9, 5, 3, 7, 1, 1, 1, 1]];
const b = [[0, 2, 0, 0, 0, 0, 0, 0]];
const result = octonion_div_rem_right(1, a, b).map((row): number => row[0] ?? NaN);
const q = result.slice(0, 8);
const r = result.slice(8);
console.log("q = [" + q.join(" ") + "]");
console.log("r = [" + r.join(" ") + "]");
console.log(
  "norm b = " + String(octonion_norm(1, b)) + ", norm r = " + String(octonion_norm(1, [r])),
);

// The zero divisors of dimension 32: e1 + e10 in the algebra of five doublings.
const sig = [[-1, -1, -1, -1, -1]];
const v = [Array.from({ length: 32 }, (_, i): number => (i === 1 || i === 10 ? 1 : 0))];
console.log("zero divisor: " + (is_zero_divisor_in(sig, 0, v) ? "TRUE" : "FALSE"));
console.log("annihilator: " + String(annihilator_in(sig, 0, v).length / 32) + " vectors of 32 cells");
const count = two_term_zero_divisor_count(5);
console.log(
  "two-term: " + String(count[0]?.[0]) + " elements in " + String(count[1]?.[0]) + " planes",
);
