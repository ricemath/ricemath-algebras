import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
const taskNames = [
  "angle_between",
  "big_ratio_normalize",
  "big_ratio_quotient",
  "bracketing_length",
  "from_axis_angle",
  "interval_inverse",
  "interval_mul",
  "interval_norm",
  "quaternion_mul",
  "ratio_inverse",
  "ratio_new",
  "rotate",
  "rotate_u",
  "rotation_to_matrix",
  "slerp",
  "split_octonion_mul",
  "table_product",
];

await test("Given the 17 Excel gaps, when coverage is read, then each has one reason and no gap line", (): void => {
  const coverage = read("docs/language-coverage.md");
  const gapPath = "tools/language_gaps/excel.txt";
  const gaps = new Set(existsSync(new URL(gapPath, root)) ? read(gapPath).split("\n") : []);
  for (const name of taskNames) {
    const rows = coverage
      .split("\n")
      .filter((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.equal(rows.length, 1, name);
    assert.doesNotMatch(rows[0] ?? "", /later|not yet|to do/i, name);
    assert.ok(!gaps.has(name), name);
  }
});

await test("Given specialized products, when coverage names their alias, then it identifies MUL and its signature", (): void => {
  const coverage = read("docs/language-coverage.md");
  for (const [name, signature] of [
    ["quaternion_mul", "{-1,-1}"],
    ["split_octonion_mul", "{-1,-1,1}"],
  ] as const) {
    const row = coverage
      .split("\n")
      .find((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.ok(row?.includes(`the name is ALGEBRAS.MUL with signature ${signature}`), name);
  }
});

await test("Given wasm export exclusions, when wrapper metadata is read, then none has an exported wire function", (): void => {
  const wrapper = read("wasm/js/algebras.js");
  const wireNames = new Set(
    [...wrapper.matchAll(/\['\w+', '([a-z0-9_]+)',/g)].map((match): string => match[1] ?? ""),
  );
  assert.ok(wireNames.has("cd_mul"), "wrapper metadata was found");
  for (const name of taskNames) {
    if (name === "quaternion_mul" || name === "split_octonion_mul") continue;
    const wireName = name === "table_product" ? "octonion_table_product" : name;
    assert.ok(!wireNames.has(wireName), `${name}: reconsider its wasm exclusion`);
  }
});
