// Test of wasm/js/README.md (the npm page): runs the first "Example (Node)" code block on the built
// package, compares its output with the "// prints:" comments, checks the section order, the links,
// and that no line names the old repository name.
// Usage: node --test wasm/tests/readme.mjs [path of the built .wasm]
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
  process.argv.slice(2).find((a) => a.endsWith('.wasm')) ?? join(root, 'target', 'wasm', 'ricemath_algebras_wasm.wasm'),
);
const oldName = 'ricemath-algebras' + '-rust';

const SECTIONS = [
  '# @ricemath/algebras', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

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

// Returns the first js code block after the heading.
const firstBlock = (text, heading) => {
  const i = text.indexOf('\n' + heading + '\n');
  assert.ok(i >= 0, `heading ${heading} exists`);
  const m = /```js\n([\s\S]*?)```/.exec(text.slice(i));
  assert.ok(m, `${heading} has a js code block`);
  return m[1];
};

test('README example (Node) prints the output of its comments', () => {
  const code = firstBlock(readmeText, '## Example (Node)');
  const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map((m) => m[1]);
  assert.ok(expected.length >= 2, 'the example has expected output comments');
  const dir = mkdtempSync(join(tmpdir(), 'readme-example-'));
  try {
    copyFileSync(join(jsDir, 'algebras.js'), join(dir, 'algebras.js'));
    copyFileSync(wasmPath, join(dir, 'algebras.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
    const file = join(dir, 'example.mjs');
    writeFileSync(file, code.replace("'@ricemath/algebras'", "'./algebras.js'"));
    const out = execFileSync(process.execPath, [file], { encoding: 'utf8' }).trimEnd().split('\n');
    assert.deepEqual(out, expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('README sections are in the order of the row', () => {
  assert.deepEqual(headings(readmeText), SECTIONS);
});

test('README links start with https:// and no line names the old repository', () => {
  readmeText.split('\n').forEach((line, i) => {
    assert.ok(!line.includes(oldName), `line ${i + 1} names ${oldName}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/\b(?:https?|ftp|file):\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
  assert.ok(readmeText.includes('https://github.com/ricemath/ricemath-algebras/blob/HEAD/docs/wasm.md'));
});
