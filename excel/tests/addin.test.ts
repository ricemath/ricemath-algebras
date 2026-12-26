import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("../../", import.meta.url));
function run(command: string, edit?: (dir: string) => void): string {
  const dir = mkdtempSync(join(tmpdir(), "algebras-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  edit?.(dir);
  const result = spawnSync(process.execPath, ["excel/tools/addin.mjs", ...command.split(" ")], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.ifError(result.error);
  if (edit) assert.notEqual(result.status, 0);
  else assert.equal(result.status, 0, result.stderr);
  return result.stdout + result.stderr;
}
function change(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, "excel", file);
  const source = readFileSync(path, "utf8");
  assert.ok(source.includes(from));
  writeFileSync(path, source.replace(from, to));
}
<<<<<<< HEAD
await test("Given source metadata, when checked, then all 118 functions match", (): void => {
=======
await test("Given source metadata, when checked, then all 117 functions match", (): void => {
>>>>>>> 6d727b6902a6a76ad12dd3d838fa6cff7f778379
  run("functions-json --check");
  const data = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
<<<<<<< HEAD
  assert.equal(data.functions.length, 118);
=======
  assert.equal(data.functions.length, 117);
>>>>>>> 6d727b6902a6a76ad12dd3d838fa6cff7f778379
});
await test("Given changed param text, when checked, then the function and first line are named", (): void => {
  assert.match(
    run("functions-json --check", (dir): void => {
      change(dir, "src/functions.ts", "@param i Dimensionless", "@param i Changed dimensionless");
    }),
    /BASIS_PRODUCT.*line/,
  );
});
for (const [from, to] of [
  ["Multiply two basis elements.", ""],
  ["@param i Dimensionless integer basis index, 0 through dimension minus one.", "@param i"],
] as const) {
  await test(`Given missing documentation ${from}, when generated, then the function is named`, (): void => {
    assert.match(
      run("functions-json", (dir): void => {
        change(dir, "src/functions.ts", from, to);
      }),
      /BASIS_PRODUCT/,
    );
  });
}
await test("Given valid manifest, when checked, then resources and version pass", (): void => {
  run("check-manifest");
});
for (const [from, to] of [
  ["ALGEBRAS", "WRONG"],
  ["excel/src/functions.html", "missing.html"],
  ["0.1.2.0", "0.2.0.0"],
  ["</OfficeApp>", "</Broken>"],
] as const) {
  await test(`Given invalid manifest ${to}, when checked, then validation fails`, (): void => {
    run("check-manifest", (dir): void => {
      change(dir, "manifest.xml", from, to);
    });
  });
}
await test("Given registration map, when inspected, then every metadata id maps to its export", async (): Promise<void> => {
  const callbacks: (() => Promise<void>)[] = [];
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        callbacks.push(fn);
      },
    },
  });
  const { registrations } = await import("../src/register.ts");
  const functions = await import("../src/functions.ts");
  const data = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.deepEqual(
    Object.keys(registrations).sort(),
    data.functions.map((fn): string => fn.id).sort(),
  );
  for (const [id, fn] of Object.entries(registrations)) {
    assert.equal(fn, functions[id.toLowerCase() as keyof typeof functions]);
  }
  assert.equal(callbacks.length, 1);
  const associated: string[] = [];
  const codes: string[] = [];
  const bytes = readFileSync(
    process.env.RICEMATH_ALGEBRAS_WASM ?? join(root, "target/wasm/ricemath_algebras_wasm.wasm"),
  );
  Object.assign(globalThis, {
    fetch: (): Promise<Response> => Promise.resolve(new Response(new Uint8Array(bytes).buffer)),
    CustomFunctions: {
      associate: (id: string): void => {
        associated.push(id);
      },
      ErrorCode: { invalidNumber: "num", notAvailable: "na", invalidValue: "value" },
      Error: class extends Error {
        constructor(code: string, message: string) {
          super(message);
          codes.push(code);
        }
      },
    },
  });
  await callbacks[0]?.();
  assert.deepEqual(associated.sort(), Object.keys(registrations).sort());
  assert.equal(functions.norm([[-1]], [[3, 4]]), 25);
  assert.throws((): void => {
    functions.norm([[-1]], [[NaN, 0]]);
  });
  assert.deepEqual(codes, ["num"]);
});
await test("Given built wasm, when the add-in builds, then all manifest resources exist", (): void => {
  const out = mkdtempSync(join(tmpdir(), "algebras-dist-"));
  const result = spawnSync(process.execPath, ["excel/tools/addin.mjs", "build", out], {
    cwd: root,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const file of [
    "excel/src/functions.js",
    "excel/src/engine.js",
    "excel/src/register.js",
    "wasm/js/algebras.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    assert.ok(readFileSync(join(out, file)).length, file);
  assert.ok(WebAssembly.validate(readFileSync(join(out, "excel/src/ricemath_algebras_wasm.wasm"))));
});
