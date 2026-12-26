import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);
const col = (v: readonly number[]): number[][] => v.map((x): number[] => [x]);
const pt = (v: number[]): number[] => v.flatMap((x): number[] => [x, x]);

await test("Given the bracketings, when called, then they match the wrapper bits", (): void => {
  for (let n = 1; n <= 6; n++) {
    assert.deepEqual(f.left_bracketing(n), col(wasm.bracket.leftBracketing(n)));
    assert.deepEqual(f.right_bracketing(n), col(wasm.bracket.rightBracketing(n)));
    assert.deepEqual(f.balanced_bracketing(n), col(wasm.bracket.balancedBracketing(n)));
  }
  assert.equal(f.bracketing_count(5), 14);
  assert.equal(f.check_expression(2, [[0, 1, -1]]), 2);
  assert.deepEqual(f.next_bracketing(f.right_bracketing(3)), col([1, 0, 1, -1, 2, -1]));
  assert.deepEqual(f.next_bracketing(f.left_bracketing(3))[0], [0]);
});

await test("Given point intervals, when called, then every exact value lies inside", (): void => {
  const sig = [[-1, -1]];
  const a = [1, 2, -1, 0.5];
  const b = [0, 1, 2, -1];
  const c = [2, -1, 1, 1];
  const ev = f.evaluate_interval(sig, [[0, 1, -1, 2, -1]], 3, col([...pt(a), ...pt(b), ...pt(c)]));
  const as = f.associator_interval(sig, col(pt(a)), col(pt(b)), col(pt(c)));
  assert.equal(as.length, 8);
  assert.equal(ev.length, 8);
  const all = f.product_all_orders_interval(sig, 3, col([...pt(a), ...pt(b), ...pt(c)]));
  for (let i = 0; i < 4; i++) {
    const v = ev[2 * i];
    const w = ev[2 * i + 1];
    const lo = v?.[0] ?? NaN;
    const hi = w?.[0] ?? NaN;
    assert.ok((all[2 * i]?.[0] ?? NaN) <= lo && hi <= (all[2 * i + 1]?.[0] ?? NaN));
  }
  assert.deepEqual(f.conj_interval(sig, col(pt(a)))[2], [-2]);
});

await test("Given invalid input, when called, then NUM names the argument", (): void => {
  assert.throws((): unknown => f.left_bracketing(0), /#NUM!/);
  assert.throws((): unknown => f.check_expression(2, [[0, -1]]), /#NUM!.*steps/);
  assert.throws((): unknown => f.product_all_orders_interval([[-1]], 0, []), /#NUM!.*factors/);
  assert.throws((): unknown => f.conj_interval([[-1]], [[2, 1, 0, 0]]), /#NUM!/);
  assert.throws((): unknown => f.evaluate_interval([[-1]], [[0, -6]], 1, [[-1, 1, 0, 0]]), /#NUM!/);
});
