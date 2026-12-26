import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/algebras.js";
import * as functions from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";

const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path);
const wasm = await load(await readFile(path));
setEngine(wasm);
const cell = (values: number[]): number[][] => values.map((v): number[] => [v]);
const sig = cell([-1, -1]);
const a = [3, -1, 4, 2];
const ones = [1, 1, 1, 1];
const b = [1, 5, -2, 7];
const same = (got: number[][], want: number[]): void => {
  assert.deepEqual(got.flat(), want);
};
await test(
  "Given a quaternion, when divided by itself exactly, then the quotient is one",
  (): void => {
    const q = functions.div_right_exact(sig, cell(a), cell(ones), cell(a), cell(ones)).flat();
    assert.deepEqual(q.slice(0, 4).map((n, i): number => n / (q[4 + i] ?? 1)), [1, 0, 0, 0]);
    const p = functions.div_left_exact(sig, cell(a), cell(ones), cell(a), cell(ones)).flat();
    assert.deepEqual(p.slice(0, 4).map((n, i): number => n / (p[4 + i] ?? 1)), [1, 0, 0, 0]);
  },
);
await test(
  "Given exact functions, when called, then they equal the wasm division group",
  (): void => {
    const r = wasm.division.inverseExact([-1, -1], a, ones);
    same(functions.inverse_exact(sig, cell(a), cell(ones)), [...r.num, ...r.den]);
    const d = wasm.division.divRightExact([-1, -1], a, ones, b, ones);
    same(functions.div_right_exact(sig, cell(a), cell(ones), cell(b), cell(ones)), [
      ...d.num,
      ...d.den,
    ]);
    const e = wasm.division.associatorExact([-1, -1], a, ones, b, ones, a, ones);
    same(
      functions.associator_exact(
        sig,
        cell(a),
        cell(ones),
        cell(b),
        cell(ones),
        cell(a),
        cell(ones),
      ),
      [...e.num, ...e.den],
    );
  },
);
await test(
  "Given zero covariance, when divided, then the value equals the exact quotient",
  (): void => {
    const zero = new Array<number>(16).fill(0);
    const u = functions.div_right_u(sig, cell(a), cell(b), cell(zero), cell(zero)).flat();
    const exact = functions.div_right_exact(sig, cell(a), cell(ones), cell(b), cell(ones)).flat();
    for (let i = 0; i < 4; i += 1) {
      assert.ok(Math.abs((u[i] ?? 0) - (exact[i] ?? 0) / (exact[4 + i] ?? 1)) < 1e-12);
    }
    assert.ok(u.slice(4).every((v): boolean => v === 0));
    const l = functions.div_left_u(sig, cell(a), cell(b), cell(zero), cell(zero)).flat();
    assert.equal(l.length, 20);
  },
);
await test(
  "Given x times x, when evaluated with a variance, then the variance is 4 x^2 v",
  (): void => {
    const out = functions.evaluate_u(cell([]), cell([0, 0, -1]), 1, cell([2]), cell([0.25])).flat();
    assert.deepEqual(out, [4, 4]);
  },
);
await test(
  "Given a sedenion, when its determinant is asked, then it is whole and the quartic is whole",
  (): void => {
    const v = cell([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert.equal(functions.left_determinant(v), 1);
    assert.equal(functions.zero_divisor_quartic(v), 1);
  },
);
await test("Given an invalid input, when called, then the error is #NUM! or #VALUE!", (): void => {
  const bad = (f: () => unknown): void => {
    assert.throws(
      f,
      (e: unknown): boolean => e instanceof Error && /^#(NUM|VALUE)!/.test(e.message),
    );
  };
  bad((): unknown => functions.left_determinant(cell([1, 2, 3])));
  bad((): unknown => functions.inverse_exact(sig, cell([0, 0, 0, 0]), cell(ones)));
  bad((): unknown => functions.evaluate_u(cell([]), cell([9]), 1, cell([2]), cell([0.25])));
});
