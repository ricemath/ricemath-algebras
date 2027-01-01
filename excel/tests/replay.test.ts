import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, fromBits, results, toBits } from "./lib/fixtures.ts";
const required =
  "inverse div_right div_left commutator associator moufang_left moufang_right moufang_middle dual_sin dual_cos dual_tan dual_sinh dual_cosh dual_tanh dual_atan dual_sqrt dual_powf dual_asin dual_acos dual_asinh dual_acosh dual_atanh dual_exp_m1 dual_ln_1p exp ln".split(
    " ",
  );
// Bracket and interval functions have no native fixture rows; excel/tests/bracket.test.ts replays them.
const bracketed = new Set(
  "check_expression left_bracketing right_bracketing balanced_bracketing bracketing_count next_bracketing conj_interval associator_interval evaluate_interval product_all_orders_interval".split(
    " ",
  ),
);
const rotationNames = new Set([
  "associator_exact",
  "inverse_exact",
  "div_right_exact",
  "div_left_exact",
  "zero_divisor_quartic",
  "left_determinant",
  "div_right_u",
  "div_left_u",
  "evaluate_u",
  "rotation_from_matrix",
  "to_axis_angle",
  "from_rotation_vector",
  "to_rotation_vector",
  "from_euler",
  "to_euler",
  "mean_rotation",
]);
type Argument = number | number[][];
const bound = functions as Record<string, (...args: Argument[]) => number | boolean | number[][]>;
// Part three wire shapes: N is one number, S a length slot and that many gammas, a digit a list of
// that many numbers, V a list of 2 to the power of the signature length numbers.
const shapes: Record<string, string> = {
  is_hurwitz: "4",
  is_integral_octonion: "N,8",
  hurwitz_mul: "4,4",
  hurwitz_norm: "4",
  integral_octonion_mul: "N,8,8",
  octonion_norm: "N,8",
  hurwitz_count: "N",
  octonion_count: "N",
  hurwitz_for_each: "N",
  octonion_for_each: "N,N",
  hurwitz_unit: "N",
  octonion_unit: "N,N",
  hurwitz_nearest: "4",
  hurwitz_nearest_exact: "4,4",
  octonion_nearest: "N,8",
  octonion_nearest_exact: "N,8,8",
  hurwitz_div_rem_right: "4,4",
  hurwitz_div_rem_left: "4,4",
  octonion_div_rem_right: "N,8,8",
  octonion_div_rem_left: "N,8,8",
  zero_divisor_work_len: "N",
  is_zero_divisor_in: "S,N,V",
  is_zero_divisor_float_in: "S,N,V",
  annihilator_in: "S,N,V",
  annihilator_float_in: "S,N,V",
  two_term_zero_divisor_count: "N",
  two_term_zero_divisor_planes: "N",
  annihilator_angles: "16,16",
  zero_divisor_from_octonions: "7,7",
  derivation_matrix: "8,8",
  is_derivation: "64",
  is_automorphism: "64",
  derivation_basis: "",
  automorphism_from_triple: "24",
  triality_matrices: "8",
  triality_identity_holds: "8,8,8",
  automorphism_from_triple_float: "24,N",
  derivation_defect: "64",
  automorphism_defect: "64",
  exp_derivation: "64",
};
function partThreeArguments(name: string, wire: string): Argument[] {
  const slots = fromBits(wire);
  const shape = shapes[name.replace(/_i64$/, "")] ?? "";
  const parameters: Argument[] = [];
  let gammas = 0;
  for (const token of shape === "" ? [] : shape.split(",")) {
    const take = (count: number): number[] => {
      assert.ok(slots.length >= count, `${name}: short wire`);
      return slots.splice(0, count);
    };
    if (token === "N") parameters.push(take(1)[0] ?? NaN);
    else if (token === "S") {
      gammas = take(1)[0] ?? 0;
      parameters.push([take(gammas)]);
    } else parameters.push([take(token === "V" ? 2 ** gammas : Number(token))]);
  }
  assert.equal(slots.length, 0, `${name}: wire longer than the shape`);
  return parameters;
}
function argumentsFor(name: string, wire: string, kind = ""): Argument[] {
  if (kind === "part_three") return partThreeArguments(name, wire);
  const slots = fromBits(wire);
  if (name.startsWith("dual_")) {
    return name === "dual_powf" ? [[slots.slice(0, -1)], slots.at(-1) ?? NaN] : [[slots]];
  }
  if (name === "split_from_polar") return slots;
  if (name === "cross7") return [[slots.slice(0, 7)], [slots.slice(7)]];
  if (/^(split_|to_null_basis|from_null_basis)/.test(name)) return [[slots]];
  const parameters: Argument[] = [[slots.splice(1, slots[0])]];
  slots.shift();
  if (name === "basis_product" || name === "two_term_zero_divisors")
    return [...parameters, ...slots];
  if (name.startsWith("is_") && name !== "is_zero_divisor_pair") return parameters;
  if (name === "powf") {
    const length = slots.shift();
    assert.ok(length !== undefined);
    return [...parameters, [slots.splice(0, length)], ...slots];
  }
  const count = ["mul", "div_right", "div_left", "commutator", "is_zero_divisor_pair"].includes(
    name,
  )
    ? 2
    : ["associator", "moufang_left", "moufang_right", "moufang_middle"].includes(name)
      ? 3
      : 1;
  for (let i = 1; i < count; i += 1) {
    const length = slots.shift();
    assert.ok(length !== undefined);
    parameters.push([slots.splice(0, length)]);
  }
  return [...parameters, [slots]];
}
await test("Given part two, when exports are inspected, then all 26 bindings exist", (): void => {
  for (const name of required) assert.equal(typeof bound[name], "function", name);
});
await test("Given native results, when every bound fixture runs, then bits or Excel errors match", async (t): Promise<void> => {
  const path = process.env.RICEMATH_ALGEBRAS_RESULTS;
  assert.ok(path, "RICEMATH_ALGEBRAS_RESULTS must name the native results file");
  const wasmPath = process.env.RICEMATH_ALGEBRAS_WASM;
  assert.ok(wasmPath, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
  const wasm = await load(await readFile(wasmPath));
  setEngine(wasm);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  // Numeric forms use bigint or single precision; Office custom functions accept double cells.
  for (const [index, member] of Object.keys(wasm.f64)
    .filter((member): boolean => !/(F32|Ratio)$/.test(member))
    .entries()) {
    const name = wasm.functionNames[index]?.replace(/^rm_algebras_(cd_|division_)?/, "");
    assert.ok(name);
    requireBinding(member, name, bound);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
  }
  const sources = new Map<string, string[][]>();
  const seen = new Set<string>();
  let replayed = 0;
  const extra = process.env.RICEMATH_ALGEBRAS_PART_THREE;
  assert.ok(extra, "RICEMATH_ALGEBRAS_PART_THREE must name the part three results file");
  for (const row of [...(await results(path)), ...(await results(extra))]) {
    const [, kind = "", , name = "", id = "", wire = "", want = "", status = ""] = row;
    if (kind !== "part_three") {
      if (!sources.has(kind)) sources.set(kind, await fixtures(kind));
      const fixture = sources.get(kind)?.shift();
      assert.ok(fixture, `${kind}: missing fixture`);
      assert.equal(fixture[0], name);
      assert.equal(fixture[1], id);
    }
    const fn = bound[name];
    assert.ok(fn, `${name}: missing custom function`);
    const parameters = argumentsFor(name, wire, kind);
    const expected = fromBits(want);
    const at = `${kind} ${name} ${id}`;
    if (status === "0") {
      const got = fn(...parameters);
      if (Array.isArray(got)) {
        assert.equal(got.length, rowCount(name, expected.length), at);
      }
      assert.equal(toBits(Array.isArray(got) ? got.flat() : [Number(got)]), toBits(expected), at);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => fn(...parameters),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(`${code}:`),
        at,
      );
    }
    replayed += 1;
    seen.add(name);
  }
  for (const rows of sources.values()) assert.equal(rows.length, 0);
  const skipped = new Set([...bracketed, ...rotationNames]);
  // The rotation conversions and the nine division calls have no native result rows; excel/tests/rotation.test.ts and division.test.ts check them.
  // The large_* functions are replayed from tests/fixtures/large.tsv by large.test.ts.
  for (const name of Object.keys(functions).filter(
    (n): boolean => !skipped.has(n) && !n.startsWith("large_"),
  )) {
    assert.ok(seen.has(name), `${name}: no replay rows`);
  }
  t.diagnostic(`${String(replayed)} R lines replayed; every wrapper member bound`);
});

function rowCount(name: string, flat: number): number {
  return name.startsWith("dual_") || ["basis_product", "two_term_zero_divisors"].includes(name)
    ? 1
    : flat;
}
function requireBinding(member: string, name: string, available: typeof bound): void {
  assert.equal(typeof available[name], "function", `${member}: missing custom function ${name}`);
}
await test("Given a missing custom function, when coverage runs, then the member is named", (): void => {
  assert.throws((): void => {
    requireBinding("cdMul", "mul", {});
  }, /cdMul: missing custom function/);
});
