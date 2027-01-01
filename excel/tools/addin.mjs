import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function type(value) {
  const matrix = value === "Range" || value.endsWith("[][]");
  const base = value.replace(/\[\]/g, "");
  if (!["Range", "number", "boolean", "string"].includes(base)) fail(`Unsupported type ${value}`);
  return { type: base === "Range" ? "number" : base, dimensionality: matrix ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([\w[\]]+)\s*\{/g,
    )) {
      const [, block, name, args, result] = match;
      const doc = block
        .split("\n")
        .map((s) => s.replace(/^\s*\*?\s?/, ""))
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args
        ? args
            .split(",")
            .filter((arg) => arg.trim() !== "")
            .map((arg) => {
              const [param, value] = arg.trim().split(/:\s*/);
              const text = new RegExp(`@param ${param}([^\\n]*)`).exec(doc)?.[1]?.trim();
              if (!text) fail(`${id}: missing @param ${param} text`);
              return { name: param, description: text, ...type(value) };
            })
        : [];
      if (functions.some((fn) => fn.id === id)) fail(`${name}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: type(result) });
    }
  }
  return { functions };
}
function functionsJson(check = false) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  const file = "excel/generated/functions.json";
  if (check) {
    const old = read(file).split("\n"),
      lines = text.split("\n");
    const line = lines.findIndex((value, i) => value !== old[i]);
    if (line >= 0 || old.length !== lines.length) {
      const index = line < 0 ? lines.length : line;
      const id =
        lines
          .slice(0, index + 1)
          .reverse()
          .find((s) => s.includes('"id":')) ?? "functions";
      fail(
        `${id.trim()} line ${index + 1}: expected ${lines[index] ?? "<EOF>"}; found ${old[index] ?? "<EOF>"}`,
      );
    }
  } else {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, file), text);
  }
}
// Validate the manifest XML subset without a dependency or external entities.
function xml(text) {
  if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(text)) fail("Malformed XML entity");
  const stack = [],
    elements = [];
  let end = 0,
    roots = 0;
  for (const token of text.matchAll(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>/g)) {
    const gap = text.slice(end, token.index);
    if (gap.includes("<") || (!stack.length && gap.trim())) fail("Malformed XML text");
    end = token.index + token[0].length;
    const tag = token[0];
    if (tag.startsWith("<!--") || tag.startsWith("<?")) continue;
    const match =
      /^<(\/)?([A-Za-z_][\w:.-]*)((?:\s+[A-Za-z_][\w:.-]*\s*=\s*"[^"<]*")*)\s*(\/?)>$/.exec(tag);
    if (!match) fail(`Malformed XML: ${tag}`);
    const [, closing, name, attrs, empty] = match;
    const keys = [...attrs.matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
    if (new Set(keys).size !== keys.length) fail("Duplicate XML attribute");
    if (closing) {
      if (attrs.trim() || empty || stack.pop() !== name) fail(`Malformed XML closing ${name}`);
    } else {
      if (!stack.length) roots++;
      elements.push({ name, attrs, text: text.slice(end).split("<")[0] });
      if (!empty) stack.push(name);
    }
  }
  if (stack.length || roots !== 1 || text.slice(end).trim()) fail("Malformed XML document");
  return elements;
}
const resources = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
];
function checkManifest() {
  const elements = xml(read("excel/manifest.xml"));
  const value = (name) => elements.find((e) => e.name === name)?.text;
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Invalid GUID Id");
  if (value("Version") !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("Invalid Version");
  const namespace = elements.find(
    (e) => e.name === "bt:String" && e.attrs.includes('id="Functions.Namespace"'),
  );
  if (!namespace?.attrs.includes('DefaultValue="ALGEBRAS"')) fail("Invalid ALGEBRAS namespace");
  const urls = elements
    .filter(
      (e) =>
        e.name === "bt:Url" || (e.name === "SourceLocation" && e.attrs.includes("DefaultValue=")),
    )
    .map((e) => /DefaultValue="([^"]+)"/.exec(e.attrs)?.[1] ?? fail("Missing resource URL"));
  for (const url of urls) {
    const parsed = new URL(url),
      path = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !resources.includes(path))
      fail(`Missing build resource: ${url}`);
    const source = path.endsWith("register.js") ? path.replace(/\.js$/, ".ts") : path;
    if (!existsSync(join(root, source))) fail(`Missing resource: ${source}`);
  }
  for (const path of resources)
    if (!urls.some((url) => new URL(url).pathname === `/${path}`))
      fail(`Missing manifest resource: ${path}`);
}
function build(out) {
  if (!out) fail("build requires an output directory");
  functionsJson(true);
  checkManifest();
  const target = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", target],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0)
    fail(`tsc build failed: ${result.error?.message ?? result.status}`);
  const copy = (source, dest = source) => {
    mkdirSync(dirname(join(target, dest)), { recursive: true });
    copyFileSync(join(root, source), join(target, dest));
  };
  for (const path of [
    "wasm/js/algebras.js",
    "wasm/js/number-forms.js",
    "wasm/js/number-adapter.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path);
  const wasm = "target/wasm/ricemath_algebras_wasm.wasm";
  if (!existsSync(join(root, wasm))) fail(`Required wasm module missing: ${wasm}`);
  copy(wasm, "excel/src/ricemath_algebras_wasm.wasm");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
