// Maven validation uses Bash builtins, including with no grep on PATH.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const gate = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const workflow = readFileSync(new URL('../.github/workflows/maven.yml', import.meta.url), 'utf8');
const start = gate.indexOf('M_IF=');
const end = gate.indexOf('\nnode --test java/check_workflow.mjs', start);
assert.ok(start >= 0 && end > start, 'the gate contains the Maven validation block');
const check = gate.slice(start, end).replace('done < .github/workflows/maven.yml', 'done');

function validate(text) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
${check}`], {
    input: text, env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 1000,
  });
}

test('Given Maven workflow, when the gate checks it without grep, then it passes', () => {
  const result = validate(workflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

for (const [name, before, after, message] of [
  ['missing tag condition',
    "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')",
    '', 'publish job lacks the v* tag condition'],
  ['missing environment', '    environment: maven-central',
    '', 'publish job lacks environment maven-central'],
  ['extra environment', '    environment: maven-central',
    '    environment: maven-central\n    environment: other', 'must name exactly one environment'],
  ['outside reusable workflow', 'actions/checkout@',
    'other/repo/.github/workflows/build.yml@', 'must not call a workflow of another repository'],
  ['ricemath action', 'actions/checkout@', 'ricemath/build@',
    'must not call a workflow of another repository'],
]) {
  test(`Given Maven ${name}, when the gate checks it without grep, then it fails explicitly`, () => {
    assert.ok(workflow.includes(before));
    const result = validate(workflow.replace(before, after));
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
    assert.doesNotMatch(result.stderr, /command not found/);
  });
}
