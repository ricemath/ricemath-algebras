import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/algebras.js";
import * as functions from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";

const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));
const ORDERS = ["xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz"];
const EPS = 2 ** -52;
const numbers = (text: string): number[] => text.split(";").map(Number);
const column = (values: number[]): number[][] => values.map((v): number[] => [v]);
function spread(a: number[][], b: number[]): number {
  const flat = a.flat();
  const plus = Math.max(...flat.map((v, i): number => Math.abs(v - (b[i] ?? 0))));
  const minus = Math.max(...flat.map((v, i): number => Math.abs(v + (b[i] ?? 0))));
  return Math.min(plus, minus);
}
const table = (
  await readFile(new URL("../../tests/fixtures/rotation.tsv", import.meta.url), "utf8")
).split("\n");
await test("Given the rotation fixture rows, when the Excel functions run, then they match at the Rust bound", (): void => {
  let rows = 0;
  for (const line of table) {
    if (line === "" || line.startsWith("#") || line.startsWith("function\t")) continue;
    const [name = "", argText = "", o = "", x = "", scale = "", k = ""] = line.split("\t");
    const args = argText.split("|").map(numbers);
    let got: number[][];
    if (name === "from_rotation_vector") got = functions.from_rotation_vector(column(args[0] ?? []));
    else if (name === "mean_rotation")
      got = functions.mean_rotation(
        [args[0] ?? [], args[1] ?? []],
        column(args[2] ?? []),
      );
    else if (name.startsWith("from_euler_"))
      got = functions.from_euler(
        column(args[0] ?? []),
        ORDERS.indexOf(name.slice("from_euler_".length)),
      );
    else continue;
    rows += 1;
    for (const want of [o, x]) {
      const expected = numbers(want);
      const sign = got.flat().reduce((t, v, i): number => t + v * (expected[i] ?? 0), 0) < 0 ? -1 : 1;
      expected.forEach((e, i): void => {
        const bound = Number(k) * EPS * (numbers(scale)[i] ?? 1);
        assert.ok(Math.abs((got[i]?.[0] ?? NaN) * sign - e) <= bound, `${name}[${i}]`);
      });
    }
    if (name.startsWith("from_euler_")) {
      const order = ORDERS.indexOf(name.slice("from_euler_".length));
      const euler = functions.to_euler(got, order).flat();
      assert.equal(euler[3], 0, name);
      assert.ok(spread(functions.from_euler(column(euler.slice(0, 3)), order), got.flat()) < 4e-14);
      const [w = 0, a = 0, b = 0, c = 0] = got.flat();
      const matrix = [
        1 - 2 * (b * b + c * c), 2 * (a * b - w * c), 2 * (a * c + w * b),
        2 * (a * b + w * c), 1 - 2 * (a * a + c * c), 2 * (b * c - w * a),
        2 * (a * c - w * b), 2 * (b * c + w * a), 1 - 2 * (a * a + b * b),
      ];
      assert.ok(spread(functions.rotation_from_matrix(column(matrix)), got.flat()) < 3e-14);
      const axisAngle = functions.to_axis_angle(got).flat();
      const vector = functions.to_rotation_vector(got).flat();
      assert.ok(Math.abs((vector[2] ?? 0) - (axisAngle[2] ?? 0) * (axisAngle[3] ?? 0)) < 1e-15);
      assert.ok(spread(functions.from_rotation_vector(column(vector)), got.flat()) < 3e-14);
    }
  }
  assert.equal(rows, 29);
});
await test("Given an invalid input, when each rotation function runs, then Excel gives #NUM!", (): void => {
  const bad: [() => unknown, string][] = [
    [(): unknown => functions.rotation_from_matrix(column([2, 0, 0, 0, 1, 0, 0, 0, 1])), "matrix"],
    [(): unknown => functions.to_axis_angle(column([0, 0, 0, 0])), "q"],
    [(): unknown => functions.from_rotation_vector(column([NaN, 0, 0])), "vector"],
    [(): unknown => functions.to_rotation_vector(column([0, 0, 0, 0])), "q"],
    [(): unknown => functions.from_euler(column([0, 0, 0]), 12), "order"],
    [(): unknown => functions.to_euler(column([1, 0, 0, 0]), 12), "order"],
    [(): unknown => functions.mean_rotation([[1, 0, 0, 0]], [[-1]]), "weights"],
  ];
  for (const [run, field] of bad) assert.throws(run, new RegExp(`#NUM!.*${field}`));
});
