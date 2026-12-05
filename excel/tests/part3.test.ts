import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import type { ZeroDivisors } from "../../wasm/js/algebras.js";
import { load } from "../../wasm/js/algebras.js";
import * as functions from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
import { toBits } from "./lib/fixtures.ts";

type Argument = number | number[][];
type Result = number | boolean | number[][];
const bound = functions as Record<string, (...args: Argument[]) => Result>;
const cases: [string, string, Argument[][]][] = [];
for (const name of ["powf", "sin", "cos", "sinh", "cosh", "left_mul_matrix", "right_mul_matrix"]) {
  const args: Argument[][] = [
    [[[-1]], [[2, 0.5]]],
    [[[0]], [[1], [-0]]],
  ];
  if (name === "powf")
    args.forEach((a): void => {
      a.push(0.5);
    });
  cases.push([name, name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase()), args]);
}
for (const property of ["commutative", "associative", "alternative", "flexible", "composition"]) {
  cases.push([
    `is_${property}`,
    `is${property.charAt(0).toUpperCase()}${property.slice(1)}`,
    [[[[-1]]], [[[-1, -1, -1]]]],
  ]);
}
for (const name of "split_polar to_null_basis from_null_basis split_sqrt split_sin split_cos split_quaternion_to_matrix split_quaternion_from_matrix split_quaternion_kind".split(
  " ",
)) {
  const inputs = name.startsWith("split_quaternion")
    ? [[[2, 1, 0, -0]], [[1, 0, 2, 3]]]
    : [[[2, 0.5]], [[1], [-0]]];
  cases.push([
    name,
    name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase()),
    inputs.map((a): Argument[] => [a]),
  ]);
}
for (const name of "split_from_polar cross7 is_zero_divisor_pair two_term_zero_divisors".split(
  " ",
)) {
  const inputs: Record<string, Argument[][]> = {
    split_from_polar: [2, 0].map((rho): Argument[] => [rho, -0]),
    cross7: [0, 1].map((offset): Argument[] => [
      [Array.from({ length: 7 }, (_, i): number => i + offset)],
      [[1, 0, 0, 0, 0, 0, 0]],
    ]),
    is_zero_divisor_pair: [
      [[[-1]], [[1, 0]], [[0, 1]]],
      [[[1]], [[1, 1]], [[1, -1]]],
    ],
    two_term_zero_divisors: [0, 2].map((capacity): Argument[] => [[[-1, -1, -1, -1]], capacity]),
  };
  cases.push([
    name,
    name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase()),
    inputs[name] ?? [],
  ]);
}
await test("Given part three, when exports are inspected, then all 25 bindings exist", (): void => {
  assert.equal(cases.length, 25);
  for (const [name] of cases) assert.equal(typeof bound[name], "function", name);
});
const path = process.env.RICEMATH_ALGEBRAS_WASM;
assert.ok(path);
const wasm = await load(await readFile(path));
setEngine(wasm);
await test("Given two valid inputs per function, when dispatched, then wrapper bits and shapes match", (): void => {
  const wrapper = wasm.f64 as unknown as Record<
    string,
    (...args: (number | number[])[]) => unknown
  >;
  for (const [name, member, inputs] of cases)
    for (const args of inputs) {
      const expected = wrapper[member]?.(
        ...args.map((a): number | number[] => (typeof a === "number" ? a : a.flat())),
      );
      const got = bound[name]?.(...args);
      if (typeof expected === "boolean") assert.equal(got, expected, name);
      else {
        let values: number[];
        if (name === "two_term_zero_divisors") {
          const result = expected as ZeroDivisors;
          values = [
            result.total,
            ...result.pairs.flatMap(({ i, j, s, k, l, t }): number[] => [i, j, s, k, l, t]),
          ];
          assert.deepEqual(got, [values], name);
        } else {
          values = typeof expected === "number" ? [expected] : Array.from(expected as number[]);
          assert.deepEqual(
            got,
            typeof expected === "number" ? expected : values.map((v): number[] => [v]),
            name,
          );
        }
        assert.equal(
          toBits(typeof got === "number" ? [got] : (got as number[][]).flat()),
          toBits(values),
          name,
        );
      }
    }
});
await test("Given invalid inputs in each module, when dispatched, then Excel errors match", (): void => {
  for (const [name, args] of [
    ["powf", [[[-1]], [[0, 0]], 0]],
    ["left_mul_matrix", [[[-1]], [[1]]]],
    ["is_associative", [[[2]]]],
    ["split_polar", [[[0, 1]]]],
    ["split_quaternion_kind", [[[NaN, 0, 0, 0]]]],
  ] as [string, Argument[]][]) {
    assert.throws(
      (): unknown => bound[name]?.(...args),
      name === "left_mul_matrix" ? /#VALUE!/ : /#NUM!/,
      name,
    );
  }
  for (const capacity of [-1, 0.5, NaN, Infinity, 2796203, 2 ** 53]) {
    assert.throws(
      (): unknown => bound.two_term_zero_divisors?.([[-1]], capacity),
      /#NUM!.*capacity/,
    );
  }
});
