import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
const nums = (s: string): number[] => s.split(" ").map(Number);
const col = (v: number[]): number[][] => v.map((x): number[] => [x]);

await test(
  "Given tests/fixtures/large.tsv, when each row is called, then the result is equal",
  async (): Promise<void> => {
    const url = new URL("../../tests/fixtures/large.tsv", import.meta.url);
    const lines = (await readFile(url, "utf8"))
      .split("\n")
      .filter((x) => x !== "" && !x.startsWith("#"));
    let rows = 0;
    for (const line of lines.slice(1)) {
      const c = line.split("\t");
      const want = nums(c[6] ?? "");
      if (c[0] === "large_work_len") {
        assert.equal(f.large_work_len(2 ** Number(c[1])), want[0]);
        rows += 1;
        continue;
      }
      const g = [nums(c[3] ?? "")];
      const a = col(nums(c[4] ?? ""));
      const b = col(nums(c[5] ?? ""));
      const calls: Record<string, () => unknown> = {
        mul_large: (): unknown => f.large_mul(g, a, b),
        mul_large_fast: (): unknown => f.large_mul_fast(g, a, b),
        mul_large_direct: (): unknown => f.large_mul_direct(g, a, b),
        conj_large: (): unknown => f.large_conj(g, a),
        norm_large: (): unknown => f.large_norm(g, a),
        large_fast_multiplication_count: (): unknown => f.large_fast_mult_count(g),
        large_multiplication_count: (): unknown => f.large_mult_count(g),
      };
      const got = calls[c[0] ?? ""]?.();
      const flat = typeof got === "number" ? [got] : (got as number[][]).flat();
      assert.deepEqual(flat.map((v): number => v + 0), want, line);
      rows += 1;
    }
    assert.equal(rows, 162);
  },
);

await test("Given the text standard, when called, then it equals all -1", (): void => {
  const a = col([1, 2, 3, 4]);
  const b = col([4, 3, 2, 1]);
  assert.deepEqual(
    f.large_mul([["standard"]] as unknown as number[][], a, b),
    f.large_mul([[-1, -1]], a, b),
  );
});

await test("Given invalid input, when called, then Excel errors name the cause", (): void => {
  assert.throws(
    (): unknown => f.large_mul([[-1, 0]], col([1, 2, 3, 4]), col([1, 2, 3, 4])),
    /#NUM!/,
  );
  assert.throws(
    (): unknown => f.large_mul([["other"]] as unknown as number[][], col([1, 2]), col([1, 2])),
    /#NUM!.*sig/,
  );
  assert.throws(
    (): unknown =>
      f.large_mul([["standard"]] as unknown as number[][], col([1, 2, 3]), col([1, 2, 3])),
    /#NUM!/,
  );
});
