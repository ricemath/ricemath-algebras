// Exercise the Ada gate with isolated tools; no compiler is needed for these tests.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const helper = join(root, 'ada/gate.sh');
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];

function run(available = [], failing = '') {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-ada-gate-'));
  try {
    const bin = join(temp, 'bin');
    mkdirSync(bin);
    mkdirSync(join(temp, 'target/ada/tests'), { recursive: true });
    for (const tool of available) {
      writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s\\n' '${tool}' "$@"\nexit ${tool === failing ? 9 : 0}\n`, { mode: 0o755 });
    }
    writeFileSync(join(temp, 'target/ada/tests/run_tests'), '#!/bin/bash\necho "AUnit ran"\n', { mode: 0o755 });
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { echo "$*"; }; source "$1"; echo "GATE GREEN"`, 'ada-gate-test', helper], {
      cwd: temp, env: { PATH: bin }, encoding: 'utf8', timeout: 2000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('Given no Ada tools, when the Ada gate runs, then every step skips and ends green', () => {
  const result = run();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: aunit',
  ]);
  assert.match(result.stdout, /GATE GREEN\n$/);
});

test('Given all Ada tools, when the Ada gate runs, then checks and AUnit use target/ada', () => {
  const result = run(tools);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  for (const tool of tools.filter((name) => name !== 'gprls')) assert.match(result.stdout, new RegExp(`^${tool}$`, 'm'));
  assert.match(result.stdout, /-XRICEMATH_ADA_BUILD=.*\/target\/ada/);
  assert.match(result.stdout, /--level=2/);
  assert.match(result.stdout, /--mode=silver/);
  assert.match(result.stdout, /AUnit ran\nGATE GREEN\n$/);
});

for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`Given a failing ${tool}, when the Ada gate runs, then the gate fails`, () => {
    const result = run(tools, tool);
    assert.ifError(result.error);
    assert.equal(result.status, 9, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

test('Given the project gate, when read, then it runs Ada behavior tests and checks after Go', () => {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  assert.match(gate, /node --test ada\/tests\/gate\.mjs\nsource ada\/gate\.sh/);
  assert.ok(gate.indexOf('source ada/gate.sh') > gate.indexOf('Go: the module alone'));
});
