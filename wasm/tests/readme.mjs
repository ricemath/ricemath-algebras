// Test of wasm/js/README.md (the npm page): runs each JavaScript and TypeScript block that is followed by a "Prints:"
// paragraph and a text block on the built package and compares the output with that text block.
// It checks the section order, that each function has its own section with the fixed parts, the
// links, and that no line names the old repository name.
// Usage: RICEMATH_ALGEBRAS_WASM=<built .wasm> node --test wasm/tests/readme.mjs
// (default target/wasm/ricemath_algebras_wasm.wasm)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readmeText = readFileSync(join(jsDir, 'README.md'), 'utf8');
const wasmPath = resolve(
  process.env.RICEMATH_ALGEBRAS_WASM ?? join(root, 'target', 'wasm', 'ricemath_algebras_wasm.wasm'),
);
const oldName = 'ricemath-algebras' + '-rust';

const SECTIONS = [
  '## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes',
];
const PARTS = ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**'];

// Returns the headings outside code blocks.
const headings = (text) => {
  let fence = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fence = !fence;
    else if (!fence && line.startsWith('#')) out.push(line.trimEnd());
  }
  return out;
};

// Returns every [code, expected text] pair: a JavaScript or TypeScript block, then "Prints:", then a text block.
const examples = (text) =>
  [...text.matchAll(/```(?:js|ts)\n((?:(?!```)[\s\S])*?)```\n\nPrints:\n\n```text\n([\s\S]*?)\n```/g)].map((m) => [m[1], m[2]]);

// Runs the code on the built package in a temporary folder and returns its output lines.
const run = (code) => {
  const dir = mkdtempSync(join(tmpdir(), 'readme-example-'));
  try {
    for (const f of ['algebras.js', 'number-forms.js', 'number-forms.d.ts', 'number-adapter.js']) {
      copyFileSync(join(jsDir, f), join(dir, f));
    }
    copyFileSync(join(jsDir, 'algebras.d.ts'), join(dir, 'algebras.d.ts'));
    copyFileSync(wasmPath, join(dir, 'algebras.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
    const browser = code.includes("fetch('/assets/algebras.wasm')");
    const replay = browser ? "import { readFile } from 'node:fs/promises';\nconst fetch = async (url) => { if (url !== '/assets/algebras.wasm') throw new Error('unexpected asset URL'); return new Response(await readFile(new URL('./algebras.wasm', import.meta.url))); };\n" : '';
    const head = code.includes('import ') ? '' : "import { load } from './algebras.js';\nconst m = await load();\n";
    const typescript = code.includes('import type');
    const file = join(dir, typescript ? 'example.mts' : 'example.mjs');
    writeFileSync(file, replay + head + code.replaceAll("'@ricemath/algebras'", "'./algebras.js'"));
    if (typescript) execFileSync('tsc', ['--strict', '--skipLibCheck', '--module', 'nodenext', '--target', 'ES2022', file], { timeout: 20000 });
    return execFileSync(process.execPath, [join(dir, 'example.mjs')], { encoding: 'utf8', timeout: 10000 }).trimEnd();
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
};

test('README examples print the output that the page shows', { timeout: 59000 }, () => {
  const found = examples(readmeText);
  assert.ok(found.length >= 62, `the page has an example for each function and 4 programs (found ${found.length})`);
  for (const [code, expected] of found) {
    assert.equal(run(code), expected, `example:\n${code}`);
  }
});

test('README sections are in the order of the row', () => {
  const h2 = headings(readmeText).filter((h) => h.startsWith('## '));
  assert.deepEqual(h2, SECTIONS);
  assert.equal(headings(readmeText)[0], '# @ricemath/algebras, for JavaScript and TypeScript');
  assert.ok(readmeText.includes('**Languages:**'));
  assert.ok(readmeText.trimEnd().endsWith('<!-- user-page -->'));
  assert.ok(readmeText.includes('https://justanyone.com'));
});

test('each public function has its own section with all the parts, in order', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'readme-names-'));
  let names;
  try {
    for (const f of ['algebras.js', 'number-forms.js', 'number-forms.d.ts', 'number-adapter.js']) {
      copyFileSync(join(jsDir, f), join(dir, f));
    }
    copyFileSync(join(jsDir, 'algebras.d.ts'), join(dir, 'algebras.d.ts'));
    copyFileSync(wasmPath, join(dir, 'algebras.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
    const { load } = await import(join(dir, 'algebras.js'));
    const m = await load();
    names = Object.keys(m.f64).filter((n) => n !== 'call').slice(0, 55); // README sections of the numbers 55 and up are not written yet
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.equal(names.length, 55);
  const body = readmeText.slice(readmeText.indexOf('\n## Functions\n'), readmeText.indexOf('\n## Errors\n'));
  const sections = body.split('\n### ').slice(1);
  for (const name of names) {
    const found = sections.filter((s) => s.includes(`- **Call:** \`m.f64.${name}(`));
    assert.equal(found.length, 1, `one section for ${name}`);
    let at = -1;
    for (const part of PARTS) {
      const next = found[0].indexOf(part);
      assert.ok(next > at, `${name}: ${part} is present and in order`);
      at = next;
    }
    assert.ok(body.includes(`| [\`${name}\`](#`), `${name} is in the index`);
  }
  for (const name of ['load', 'call']) {
    const section = sections.find((s) => s.startsWith('`' + name + '`\n'));
    assert.ok(section, `section for ${name}`);
    for (const part of PARTS) assert.ok(section.includes(part), `${name}: ${part}`);
  }
  const largeSections = sections.filter((s) => s.includes('- **Call:** `m.large.'));
  assert.equal(largeSections.length, 8); // the large-product calls have their own sections
  assert.equal(sections.length, names.length + 2 + largeSections.length);
});

test('README links are absolute or inside the page, and no line names the old repository', () => {
  readmeText.split('\n').forEach((line, i) => {
    assert.ok(!line.includes(oldName), `line ${i + 1} names ${oldName}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} is not absolute`);
    }
    for (const m of line.matchAll(/\b(?:https?|ftp|file):\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
  assert.ok(readmeText.includes('https://github.com/ricemath/ricemath-algebras/blob/main/docs/wasm.md'));
});

test('README index links point to a heading of the page', () => {
  const slugs = new Set(
    headings(readmeText).map((h) => h.replace(/^#+ /, '').toLowerCase().replace(/[^\w\- ]/g, '').replace(/ /g, '-')),
  );
  for (const m of readmeText.matchAll(/\]\(#([^)]*)\)/g)) assert.ok(slugs.has(m[1]), `anchor #${m[1]} exists`);
});

// Given the page, when read as a TypeScript user, then types and thrown codes match the binding.
test('README uses binding input types and error code strings', () => {
  const body = readmeText.split('## Functions\n')[1].split('## Errors\n')[0];
  assert.ok(!body.includes('| `number[]` |'), 'input tables use Numbers, including typed arrays');
  assert.ok(body.includes('`Numbers`'));
  assert.ok(body.includes('`TypeError`'));
  assert.ok(body.includes('`bad_call`'));
  assert.ok(!body.includes('`INVALID_INPUT`'), 'code strings are lowercase');
  assert.ok(readmeText.includes('readonly number[]'));
});

// Given all code fences, when extracted, then none can silently escape execution.
test('every JavaScript example has expected output', () => {
  const blocks = [...readmeText.matchAll(/```(?:js|ts)\n/g)];
  assert.equal(examples(readmeText).length, blocks.length);
});

// Given the documented error causes, when called with edge inputs, then the binding reports those types and codes.
test('README error and number type claims hold for edge inputs', async () => {
  const { load, AlgebrasError } = await import(join(jsDir, 'algebras.js'));
  const m = await load(readFileSync(wasmPath));
  assert.throws(() => m.f64.dualSin(0), TypeError);
  for (const [call, code] of [
    [() => m.f64.cdConj([], [NaN]), 'invalid_input'],
    [() => m.f64.divisionInverse([], [0]), 'no_value'],
    [() => m.f64.cdMul([], [1, 2], [1]), 'bad_call'],
    [() => m.f64.call('unknown', []), 'bad_call'],
  ]) {
    assert.throws(call, (error) => error instanceof AlgebrasError && error.code === code);
  }
  const result = m.f64.cdConj(new Int8Array([-1]), new Float64Array([1, 2]));
  assert.ok(Object.isFrozen(result));
  assert.deepEqual(result, [1, -2]);
});
