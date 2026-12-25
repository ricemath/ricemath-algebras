import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = new URL("../../", import.meta.url);
const document = readFileSync(new URL("docs/excel.md", root), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(text: string, language: string): { content: string; line: number } {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "Missing example output marker");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(text.slice(start));
  assert.ok(match, `Missing ${language} block after example marker`);
  const offset = start + match.index + language.length + 4;
  return { content: match[1] ?? "", line: text.slice(0, offset).split("\n").length };
}

function compareOutput(text: string, output: string): void {
  const expected = block(text, "text");
  const lines = expected.content.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(actual[i], lines[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the Excel guide, when the example runs, then every output line matches", (): void => {
  const wasm = process.env.RICEMATH_ALGEBRAS_WASM;
  assert.ok(wasm, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(new URL("excel/examples/example.ts", root)), wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given a changed output line, when compared, then the document line is named", (): void => {
  const expected = block(document, "text");
  const lines = expected.content.split("\n");
  for (let i = 0; i < lines.length - 1; i++) {
    const changed = [...lines];
    changed[i] = "changed output";
    assert.throws(
      (): void => {
        compareOutput(document.replace(expected.content, changed.join("\n")), expected.content);
      },
      new RegExp(`docs/excel\\.md line ${String(expected.line + i)}\\b`),
    );
  }
  assert.throws((): void => {
    compareOutput(document, expected.content + "extra\n");
  }, /docs\/excel\.md line/);
  assert.throws((): void => {
    compareOutput(document, lines.slice(0, -2).join("\n") + "\n");
  }, /docs\/excel\.md line/);
});

await test("Given the documented TypeScript, when read, then it equals the example source", (): void => {
  const source = readFileSync(new URL("excel/examples/example.ts", root), "utf8");
  assert.equal(block(document, "ts").content, source);
});

await test("Given the guide, when inspected, then every function and required section exists", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const ids = [...document.matchAll(/^\| `ALGEBRAS\.(\w+)\(/gm)].map(
    (match): string => match[1] ?? "",
  );
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), `Missing section: ${section}`);
  }
  assert.doesNotMatch(document, /\bTODO\b/);
});

await test("Given each function section, when the example runs, then its output is on the page", (): void => {
  const wasm = process.env.RICEMATH_ALGEBRAS_WASM;
  assert.ok(wasm, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("excel/examples/functions.ts", root)),
      wasm,
    ],
    { encoding: "utf8", timeout: 20000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const lines = result.stdout.split("\n").filter((line): boolean => line !== "");
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(lines.length, metadata.functions.length);
  for (const fn of metadata.functions) {
    const start = document.indexOf(`\n### \`${fn.id}\`\n`);
    assert.ok(start >= 0, `Missing section ${fn.id}`);
    const next = document.indexOf("\n### ", start + 1);
    const section = document.slice(start, next < 0 ? undefined : next);
    const expected = lines.find((line): boolean => line.startsWith(`=ALGEBRAS.${fn.id}(`));
    assert.ok(expected, `No example output for ${fn.id}`);
    assert.ok(section.includes("```text\n" + expected + "\n```"), `Example of ${fn.id} differs`);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`**${label}:**`), `${fn.id} has no ${label}`);
    }
  }
});

await test("Given the worked examples, when the script runs, then the page holds its source and output", (): void => {
  const wasm = process.env.RICEMATH_ALGEBRAS_WASM;
  assert.ok(wasm, "RICEMATH_ALGEBRAS_WASM must name the wasm module");
  const start = document.indexOf("<!-- worked examples of excel/examples/new_functions.ts -->");
  assert.ok(start >= 0, "Missing worked examples marker");
  const part = document.slice(start);
  const source = readFileSync(new URL("excel/examples/new_functions.ts", root), "utf8");
  const code = /```typescript\n([\s\S]*?)```/.exec(part);
  assert.equal(code?.[1], source);
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("excel/examples/new_functions.ts", root)),
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const text = /```text\n([\s\S]*?)```/.exec(part);
  assert.equal(text?.[1], result.stdout);
  for (const word of ["division with remainder", "zero divisors of dimension 32"])
    assert.ok(part.toLowerCase().includes(word), word);
});
