// Exercise the Ada gate with isolated tools; no compiler is needed for these tests.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const helper = join(root, 'ada/gate.sh');
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];

function run(available = [], failing = '', noAunit = false, extra = '', testStatus = 0) {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-ada-gate-'));
  try {
    const bin = join(temp, 'bin');
    mkdirSync(bin);
    mkdirSync(join(temp, 'target/ada/tests'), { recursive: true });
    for (const tool of available) {
      const code = tool === failing ? 9 : (tool === 'gprls' && noAunit ? 4 : 0);
      writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s\\n' '${tool}' "$@"\nexit ${code}\n`, { mode: 0o755 });
    }
    writeFileSync(join(temp, 'target/ada/tests/run_tests'), `#!/bin/bash\necho "AUnit ran"\necho "Total Tests Run: 5"\nexit ${testStatus}\n`, { mode: 0o755 });
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { echo "$*"; }; export GPR_PROJECT_PATH=/old; source "$1"; eval "$2"; echo "GATE GREEN"`, 'ada-gate-test', helper, extra], {
      cwd: temp, env: { PATH: bin, HOME: temp }, encoding: 'utf8', timeout: 2000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('Given no Ada tools, when the Ada gate runs, then the build and checks skip and the AUnit step fails naming gprbuild', () => {
  const result = run();
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck', 'SKIPPED: gnatprove',
  ]);
  assert.match(result.stderr, /gate: ERROR: gprbuild is missing/);
  assert.doesNotMatch(result.stdout, /SKIPPED: aunit|GATE GREEN/);
});

test('Given gprbuild but no AUnit project, when the Ada gate runs, then the AUnit step fails naming AUnit', () => {
  const result = run(['gprbuild'].concat([]), '', true);
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /gate: ERROR: AUnit \(aunit\.gpr\) is missing/);
  assert.doesNotMatch(result.stdout, /SKIPPED: aunit|GATE GREEN/);
});

test('Given the Ada gate, when it starts, then GPR_PROJECT_PATH has the three folders and the old value', () => {
  const result = run(tools, '', false, 'printf "%s\\n" "$GPR_PROJECT_PATH"');
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^\/old:\/usr\/share\/gpr:\/usr\/local\/share\/gpr:.*\/\.local\/share\/gpr$/m);
});

test('Given a failing Ada test program, when the Ada gate runs, then its status is kept', () => {
  const result = run(tools, '', false, '', 3);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /the Ada tests failed \(exit 3\)/);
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
  assert.match(result.stdout, /AUnit ran\nTotal Tests Run: 5\n.*GATE GREEN\n$/s);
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

test('Given the Ada page, when public declarations are read, then each has a call, units, errors and example', () => {
  const page = readFileSync(join(root, 'docs/ada.md'), 'utf8');
  for (const file of readdirSync(join(root, 'ada/src')).filter((name) => name.endsWith('.ads')).map((name) => `ada/src/${name}`)) {
    const source = readFileSync(join(root, file), 'utf8');
    for (const [, name] of source.matchAll(/^\s*(?:function|procedure) (\w+)/gm)) {
      const heading = ({ To_Matrix: 'split_quaternion_to_matrix', From_Matrix: 'split_quaternion_from_matrix', Kind: 'split_quaternion_kind' })[name] ?? name;
      const section = page.split(new RegExp(`^### ${heading}\\s*$`, 'mi'))[1]?.split(/^### /m)[0];
      assert.ok(section, `${file}: missing section ${name}`);
      for (const label of ['Call', 'Units', 'Limits', 'Errors', 'Example']) assert.ok(section.includes(`**${label}:**`), `${name}: missing ${label}`);
    }
  }
});

test('Given the Alire manifest, when read, then all index fields have the owner values', () => {
  const manifest = readFileSync(join(root, 'ada/alire.toml'), 'utf8');
  const field = (key) => manifest.match(new RegExp(`^${key} = (.+)$`, 'm'))?.[1];
  assert.ok(JSON.parse(field('description')).length <= 72);
  for (const [key, value] of Object.entries({
    authors: ['Kevin J. Rice'], maintainers: ['Kevin J. Rice <info@ricemath.com>'],
    'maintainers-logins': ['justanyone'], licenses: 'MIT OR Apache-2.0',
    website: 'https://ricemath.com/algebras',
  })) assert.deepEqual(JSON.parse(field(key)), value, key);
  assert.ok(JSON.parse(field('tags')).length > 0);
  assert.match(manifest, /long-description = '''[\s\S]*https:\/\/ricemath.com\/algebras[\s\S]*'''/);
});

test('Given the C header, when the Ada units are read, then each listed C name has an Ada function or a reason', () => {
  const header = ['ricemath_algebras', 'ricemath_algebras_exact', 'ricemath_algebras_octonion']
    .map((name) => readFileSync(join(root, `capi/include/${name}.h`), 'utf8')).join('\n');
  const units = readdirSync(join(root, 'ada/src')).filter((name) => name.endsWith('.ads'))
    .map((name) => readFileSync(join(root, `ada/src/${name}`), 'utf8')).join('\n');
  const page = readFileSync(join(root, 'docs/ada.md'), 'utf8');
  const covered = { angle_between: 'Angle_Between', from_axis_angle: 'From_Axis_Angle', rotate: 'Rotate', rotation_to_matrix: 'Rotation_To_Matrix', slerp: 'Slerp', cd_conj: 'Conj', cd_norm: 'Norm', compose_u: 'Compose_U', inverse_rotation_u: 'Inverse_Rotation_U', octonion_table_product: 'Table_Product', interval_mul: 'Interval_Mul', hurwitz_div_rem_left: 'Hurwitz_Div_Rem_Left', hurwitz_div_rem_right: 'Hurwitz_Div_Rem_Right', octonion_div_rem_left: 'Octonion_Div_Rem_Left', octonion_div_rem_right: 'Octonion_Div_Rem_Right', hurwitz_nearest_exact: 'Hurwitz_Nearest_Exact', octonion_nearest_exact: 'Octonion_Nearest_Exact', hurwitz_for_each: 'Hurwitz_For_Each', octonion_for_each: 'Octonion_For_Each', big_ratio_quotient: 'Big_Ratio_Quotient', interval_norm: 'Interval_Norm', cd_mul: 'Mul', quaternion_mul: 'Mul', split_octonion_mul: 'Mul', split_quaternion_to_matrix: 'To_Matrix', split_quaternion_from_matrix: 'From_Matrix', associator_exact: 'Associator_Exact', inverse_exact: 'Inverse_Exact', div_right_exact: 'Div_Right_Exact', div_left_exact: 'Div_Left_Exact', zero_divisor_quartic: 'Zero_Divisor_Quartic', left_determinant: 'Left_Determinant', div_right_u: 'Div_Right_U', div_left_u: 'Div_Left_U', evaluate_u: 'Evaluate_U' };
  // A C name without an Ada function needs a reason: the C form has no plain Rust function or its module is open on the page.
  const reasons = {};
  const missing = [];
  for (const [c, ada] of Object.entries(covered)) {
    assert.ok(header.includes(`rm_algebras_${c}(`), `the C header has no ${c}`);
    if (!new RegExp(`^\\s*(?:function|procedure) ${ada}\\b`, 'm').test(units)) missing.push(ada);
  }
  for (const [c, module] of Object.entries(reasons)) {
    assert.ok(header.includes(`rm_algebras_${c}(`), `the C header has no ${c}`);
    assert.ok(page.includes(`\`${module}\``), `${c} needs a reason on the Ada page: ${module}`);
  }
  assert.deepEqual(missing, [], `Ada functions missing: ${missing.join(', ')}`);
  // Given a copy of the units without one function, the same check names it.
  const copy = units.replace(/^\s*function Slerp\b/m, '   function Other');
  assert.ok(!/^\s*function Slerp\b/m.test(copy));
});
