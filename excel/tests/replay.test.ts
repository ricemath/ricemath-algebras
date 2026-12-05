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
const bound = functions as Record<string, (...args: Argument[]) => number | number[][]>;
function argumentsFor(name: string, fixture: string[]): Argument[] {
  const [, , signature = "", args = ""] = fixture;
  const parameters: Argument[] =
    args === "-"
      ? []
      : args.split("|").map((arg): Argument => [arg === "-" ? [] : arg.split(";").map(Number)]);
  if (!name.startsWith("dual_") && signature !== "-") {
    const gamma = signature.split(":")[1] ?? "";
    parameters.unshift([gamma === "" ? [] : gamma.split(",").map(Number)]);
  }
  if (name === "basis_product" || name === "dual_powf") {
    for (let i = 1; i < parameters.length; i += 1) {
      const value = parameters[i];
      assert.ok(Array.isArray(value));
      parameters[i] = value.flat()[0] ?? NaN;
    }
  }
  return parameters;
}
await test("Given part two, when exports are inspected, then all 26 bindings exist", (): void => {
  for (const name of required) assert.equal(typeof bound[name], "function", name);
});
await test("Given native results, when every bound fixture runs, then bits or Excel errors match", async (t): Promise<void> => {
  const path = process.env.RICEMATH_ALGEBRAS_RESULTS;
  assert.ok(path, "RICEMATH_ALGEBRAS_RESULTS must name the native results file");
  const wasmPath = process.env.RICEMATH_ALGEBRAS_WASM;
  assert.ok(wasmPath, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
  setEngine(await load(await readFile(wasmPath)));
  const sources = new Map<string, string[][]>();
  const skipped = new Map<string, number>();
  const seen = new Set<string>();
  let replayed = 0;
  for (const row of await results(path)) {
    const [, kind = "", , name = "", id = "", , want = "", status = ""] = row;
    if (!sources.has(kind)) sources.set(kind, await fixtures(kind));
    const fixture = sources.get(kind)?.shift();
    assert.ok(fixture, `${kind}: missing fixture`);
    assert.equal(fixture[0], name);
    assert.equal(fixture[1], id);
    const fn = bound[name];
    if (!fn) {
      skipped.set(name, (skipped.get(name) ?? 0) + 1);
      continue;
    }
    const parameters = argumentsFor(name, fixture);
    const expected = fromBits(want);
    const at = `${kind} ${name} ${id}`;
    if (status === "0") {
      const got = fn(...parameters);
      if (typeof got !== "number") {
        assert.equal(
          got.length,
          name.startsWith("dual_") || name === "basis_product" ? 1 : expected.length,
          at,
        );
      }
      assert.equal(
        toBits(typeof got === "number" ? [got] : got.flat()),
        toBits(fromBits(want)),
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
  t.diagnostic(
    `${String(replayed)} bound rows replayed; unbound: ${JSON.stringify(Object.fromEntries(skipped))}`,
  );
});
