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
type Argument = number | number[][];
const bound = functions as Record<string, (...args: Argument[]) => number | boolean | number[][]>;
function argumentsFor(name: string, wire: string): Argument[] {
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
  for (const [index, member] of Object.keys(wasm.f64).entries()) {
    const name = wasm.functionNames[index]?.replace(/^rm_algebras_(cd_|division_)?/, "");
    assert.ok(name);
    requireBinding(member, name, bound);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
  }
  const sources = new Map<string, string[][]>();
  const seen = new Set<string>();
  let replayed = 0;
  for (const row of await results(path)) {
    const [, kind = "", , name = "", id = "", wire = "", want = "", status = ""] = row;
    if (!sources.has(kind)) sources.set(kind, await fixtures(kind));
    const fixture = sources.get(kind)?.shift();
    assert.ok(fixture, `${kind}: missing fixture`);
    assert.equal(fixture[0], name);
    assert.equal(fixture[1], id);
    const fn = bound[name];
    assert.ok(fn, `${name}: missing custom function`);
    const parameters = argumentsFor(name, wire);
    const expected = fromBits(want);
    const at = `${kind} ${name} ${id}`;
    if (status === "0") {
      const got = fn(...parameters);
      if (Array.isArray(got)) {
        assert.equal(
          got.length,
          name.startsWith("dual_") || ["basis_product", "two_term_zero_divisors"].includes(name)
            ? 1
            : expected.length,
          at,
        );
      }
      assert.equal(
        toBits(
          typeof got === "boolean" ? [Number(got)] : typeof got === "number" ? [got] : got.flat(),
        ),
        toBits(expected),
        at,
      );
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
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `${name}: no replay rows`);
  t.diagnostic(`${String(replayed)} R lines replayed; every wrapper member bound`);
});

function requireBinding(member: string, name: string, available: typeof bound): void {
  assert.equal(typeof available[name], "function", `${member}: missing custom function ${name}`);
}
await test("Given a missing custom function, when coverage runs, then the member is named", (): void => {
  assert.throws((): void => requireBinding("cdMul", "mul", {}), /cdMul: missing custom function/);
});
