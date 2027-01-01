// Package test of @ricemath/algebras: builds the package contents with wasm/build-npm.sh, packs
// wasm/js/ with `npm pack`, extracts the tarball into a temporary node_modules folder, imports the
// package from there, and checks load() with and without an argument against a recorded fixture row.
// Node standard library only. Usage: node --test wasm/tests/package.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, existsSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
const cargoVersion = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)[1];

// One recorded exact row: the product of two reals (tests/fixtures/exact.tsv, made by the oracle).
const fixtureRow = () => {
  const header = [];
  for (const line of readFileSync(join(root, 'tests', 'fixtures', 'exact.tsv'), 'utf8').split('\n')) {
    if (line.startsWith('#') || line === '') continue;
    const f = line.split('\t');
    if (header.length === 0) {
      header.push(...f);
      continue;
    }
    const row = Object.fromEntries(header.map((h, i) => [h, f[i]]));
    if (row.function === 'mul' && row.sig === '0:' && row.error === '-') return row;
  }
  throw new Error('exact.tsv has no real mul row');
};

test('package.json: no private key, Cargo version, files list', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/algebras');
  assert.equal(pkg.version, cargoVersion);
  for (const f of ['algebras.js', 'algebras.d.ts', 'number-forms.js', 'number-forms.d.ts', 'number-adapter.js', 'algebras.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
});

// Repository fields: the npm page links must name the GitHub repository in the root Cargo.toml.
const cargoRepository = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^repository\s*=\s*"([^"]+)"/m)[1];

test('package.json: repository, homepage, bugs, keywords match the root Cargo.toml', () => {
  assert.equal(pkg.repository.url, 'git+' + cargoRepository + '.git', 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository.directory, 'wasm/js', 'field repository.directory must be "wasm/js"');
  assert.ok(typeof pkg.homepage === 'string' && pkg.homepage.startsWith(cargoRepository), 'field homepage must start with the Cargo.toml repository');
  assert.ok(typeof pkg.bugs?.url === 'string' && pkg.bugs.url.startsWith(cargoRepository), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'field keywords must include webassembly and wasm');
  assert.equal(pkg.version, cargoVersion, 'field version must equal the root Cargo.toml version');
});

// Walks a folder and returns the paths of all files that contain the old repository name.
const filesWithOldName = (dir, out = []) => {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) filesWithOldName(p, out);
    else if (readFileSync(p).includes('ricemath-algebras-rust')) out.push(p);
  }
  return out;
};

test('npm pack tarball installs; load() with and without bytes matches the fixture', async () => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { stdio: 'ignore' });
  for (const f of ['algebras.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, f)), `build-npm.sh made wasm/js/${f}`);
  }
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp], {
      cwd: jsDir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'],
    }))[0];
    const listed = packed.files.map((f) => f.path).sort();
    // npm always adds package.json; every other file must be on the "files" list.
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort());

    const dest = join(tmp, 'node_modules', '@ricemath', 'algebras');
    mkdirSync(dest, { recursive: true });
    execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', dest, '--strip-components=1']);
    const stale = filesWithOldName(dest);
    assert.deepEqual(stale, [], 'no file of the packed tarball may contain "ricemath-algebras-rust"');
    // Import by package name from a file inside the temporary folder, as a user would.
    const resolved = createRequire(join(tmp, 'index.mjs')).resolve('@ricemath/algebras');
    assert.ok(resolved.startsWith(dest), `${resolved} is in the temporary folder`);
    const mod = await import(pathToFileURL(resolved).href);

    const row = fixtureRow();
    const [a, b] = row.args.split('|').map((v) => v.split(';').map(Number));
    const want = row.o.split(';').map(Number);
    const m = await mod.load();
    assert.equal(m.version, cargoVersion);
    assert.deepEqual(Array.from(m.f64.cdMul([], a, b)), want);
    const m2 = await mod.load(readFileSync(join(dest, 'algebras.wasm')));
    assert.deepEqual(Array.from(m2.f64.cdMul([], a, b)), want);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
