// Checks the names of wasm/js/algebras.js against wasm/js/algebras.d.ts and package.json.
// Node standard library only. Usage: node wasm/tests/check-types.mjs <module.wasm>
import { readFileSync } from 'node:fs';
import { load } from '../js/algebras.js';

const dir = new URL('../js/', import.meta.url);
const js = readFileSync(new URL('algebras.js', dir), 'utf8');
const dts = readFileSync(new URL('algebras.d.ts', dir), 'utf8');
const problems = [];

if (/^export\s*\{/m.test(js) || /^export\s+default/m.test(js)) {
  problems.push('algebras.js uses `export {` or `export default`');
}
const jsNames = [...js.matchAll(/^export (?:async )?(?:const|let|var|function|class) (\w+)/gm)].map((x) => x[1]);
const dtsNames = [...dts.matchAll(/^export (?:declare )?(?:const|let|var|function|class) (\w+)/gm)].map((x) => x[1]);
const real = Object.keys(await import(new URL('algebras.js', dir).href)).sort();
const sorted = (list) => [...list].sort().join(',');
if (sorted(jsNames) !== real.join(',')) {
  problems.push(`js exports ${sorted(jsNames)} differ from module keys ${real.join(',')}`);
}
for (const n of real) if (!dtsNames.includes(n)) problems.push(`no declaration of ${n} in algebras.d.ts`);
for (const n of dtsNames) if (!real.includes(n)) problems.push(`declaration ${n} has no export in algebras.js`);

const block = dts.match(/export interface Functions extends NumberFunctions \{([\s\S]*?)^\}/m);
const generated = readFileSync(new URL('number-forms.d.ts', dir), 'utf8');
const forms = generated.match(/export interface NumberFunctions \{([\s\S]*?)^\}/m);
const declared = block ? [...block[1].matchAll(/^\s+(\w+)\(/gm)].map((x) => x[1]) : [];
if (forms) declared.push(...[...forms[1].matchAll(/^\s+(\w+)\(/gm)].map((x) => x[1]));
const wasmPath = process.argv[2];
if (!wasmPath) {
  problems.push('usage: check-types.mjs <module.wasm>');
} else {
  const m = await load(readFileSync(wasmPath));
  if (sorted(declared) !== sorted(Object.keys(m.f64))) {
    problems.push(`Functions ${sorted(declared)} differ from Object.keys(m.f64) ${sorted(Object.keys(m.f64))}`);
  }
}

const pkg = JSON.parse(readFileSync(new URL('package.json', dir), 'utf8'));
if (pkg.private !== undefined) problems.push('package.json has a "private" key');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] !== undefined) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(p);
  process.exit(1);
}
console.log(`types check: ${real.length} value exports and ${declared.length} functions agree with algebras.d.ts`);
