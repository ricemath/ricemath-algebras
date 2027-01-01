import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { AlgebrasError, load, STATUS } from "../../wasm/js/algebras.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { basis_product, mul, conj, norm } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /not initialized/);
});
const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);

await test("Given ranges, when dispatched, then all four results match wrapper bits", (): void => {
  for (const sig of [[], [-1], [-1, -1], [-1, -1, 1], [1], [0]]) {
    const a = Array.from({ length: 2 ** sig.length }, (_, i): number => i - 0.5);
    const b = a.map((x: number): number => -x);
    const range = a.map((x: number): number[] => [x]);
    const basis = wasm.f64.basisProduct(sig, 0, 0);
    assert.deepEqual(basis_product([sig], 0, 0), [[basis.sign, basis.index]]);
    assert.deepEqual(
      mul([sig], range, [b]),
      wasm.f64.cdMul(sig, a, b).map((x: number): number[] => [x]),
    );
    assert.deepEqual(
      conj([sig], range),
      wasm.f64.cdConj(sig, a).map((x: number): number[] => [x]),
    );
    assert.deepEqual(norm([sig], range), wasm.f64.cdNorm(sig, a));
  }
  assert.deepEqual(
    conj(
      [[-1, -1]],
      [
        [1, 2],
        [3, 4],
      ],
    ),
    [[1], [-2], [-3], [-4]],
  );
  assert.deepEqual(conj([[-1]], [[-0, 0]]), [[-0], [-0]]);
});

await test("Given invalid inputs, when called, then NUM names the argument", (): void => {
  for (const i of [-1, 0.5, NaN, Infinity, 2, 2 ** 53]) {
    assert.throws((): unknown => basis_product([[-1]], i, 0), /#NUM!.*i/);
  }
  assert.throws((): unknown => basis_product([[-1]], 0, 0.5), /#NUM!.*j/);
  assert.throws((): unknown => norm([[-1]], [[NaN, 0]]), /#NUM!.*a/);
  assert.throws((): unknown => norm([[2]], [[1, 0]]), /#NUM!.*gammas/);
  assert.throws((): unknown => norm([[-1]], [[1]]), /#VALUE!/);
  assert.throws((): unknown => norm([[-1]], [[Number.MAX_VALUE, 0]]), /#NUM!/);
});

await test("Given error kinds, when mapped, then codes and unrelated errors survive", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC]) {
    const code = status === STATUS.PANIC ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new AlgebrasError(status, "kind", "a", "reason");
        }),
      (error: unknown): boolean => error instanceof Error && error.message === `${code}: a: reason`,
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});
