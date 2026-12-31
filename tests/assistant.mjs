//! Assistant catalogue checks use the same Python package as the Python gate step.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const python = process.env.ASSISTANT_PYTHON || 'python3';
function run(args) {
  const result = spawnSync(python, args, { encoding: 'utf8', timeout: 50000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('Given an omitted function or false result, when checked, then the fault is named', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmathalgebras', '--self-test']), /assistant: good/);
});

test('Given every question and example, when checked, then search and results agree', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmathalgebras']), /assistant: good/);
});

test('Given the package, when its resource is opened, then it equals the documented catalogue', () => {
  run(['-c', `
from importlib.resources import files
from pathlib import Path
import os
import pyrmathalgebras as package
if os.environ.get("ASSISTANT_PYTHON"):
    assert package._backend == "pyo3"
    assert "site-packages" in Path(package.__file__).parts
actual = files("pyrmathalgebras").joinpath("assistant.json").read_bytes()
assert actual == Path("docs/assistant/functions.json").read_bytes()
print("assistant resource: equal")
`]);
});
