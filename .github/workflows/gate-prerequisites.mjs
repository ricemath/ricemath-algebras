// Gate prerequisites fail before builds, using an isolated tool PATH.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, readFileSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic',
  'perltidy', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function runGate(options = {}) {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-gate-'));
  try {
    const bin = join(temp, 'bin');
    const workflows = join(temp, '.github/workflows');
    mkdirSync(bin);
    mkdirSync(join(temp, 'tools'));
    mkdirSync(workflows, { recursive: true });
    writeFileSync(join(workflows, 'maven.yml'), options.mavenWorkflow ??
      readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8'));
    if (options.workflow !== undefined) {
      writeFileSync(join(workflows, 'ci.yml'), options.workflow);
    }
    copyFileSync(join(root, 'tools/gate.sh'), join(temp, 'tools/gate.sh'));
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === options.missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `
if [[ "\${ALLOW_COMPONENTS:-}" == 1 && "$2" == --version ]]; then
  if [[ "$1" == "\${MISSING_COMPONENT:-}" ]]; then exit 8; fi
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      } else if (tool === 'cobc') {
        body = "printf 'cobc (GnuCOBOL) 3.2.0\\n'";
      } else if (tool === 'rustup') {
        body = `
[[ "$*" == 'target list --installed' ]] || exit 8
[[ "\${BROKEN_RUSTUP:-}" != 1 ]] || exit 9
printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`;
      } else if (tool === 'perl' && options.missingModule === 'Test2::V0') {
        body = 'exit 8';
      } else if (tool === 'python3' && options.missingModule === 'pytest') {
        body = 'exit 8';
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: temp,
      env: {
        HOME: temp, PATH: bin,
        BROKEN_RUSTUP: options.brokenRustup ? '1' : '',
        ALLOW_COMPONENTS: options.allowComponents ? '1' : '',
        MISSING_COMPONENT: options.missingComponent ?? '',
      },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

function assertFailure(result, message, allowCargo = false) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (!allowCargo) assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup listing failure is explicit', () => {
  assertFailure(runGate({ brokenRustup: true }), 'cannot list installed Rust targets');
});
for (const module of ['Test2::V0', 'pytest']) {
  test(`missing module ${module} fails before cargo`, () => {
    const language = module === 'pytest' ? 'Python' : 'Perl';
    assertFailure(runGate({ missingModule: module }), `required ${language} module ${module} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing ${component} component fails explicitly`, () => {
    const name = component === 'fmt' ? 'rustfmt' : 'clippy';
    assertFailure(runGate({ allowComponents: true, missingComponent: component }),
      `required Rust component ${name} is not installed`);
  });
}
test('unpinned workflow action fails', () => {
  assertFailure(runGate({ allowComponents: true, workflow: 'steps:\n  - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag');
});
for (const [name, workflow] of [
  ['no CI workflow', undefined],
  ['pinned workflow action', 'steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n'],
  ['pinned action subpath', 'steps:\n  - uses: owner/repo/path@0123456789ABCDEF0123456789ABCDEF01234567 # v1\n'],
]) {
  test(`${name} passes workflow check`, () => {
    const result = runGate({ allowComponents: true, workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|gate: ERROR:/);
  });
}

const mavenWorkflow = readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8');
for (const [name, before, after, message] of [
  ['missing tag condition',
    "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')",
    '', 'maven.yml publish job lacks the v* tag condition'],
  ['missing environment', '    environment: maven-central',
    '', 'maven.yml publish job lacks environment maven-central'],
  ['extra environment', '    environment: maven-central',
    '    environment: maven-central\n    environment: other',
    'maven.yml must name exactly one environment'],
  ['outside reusable workflow',
    'actions/checkout@', 'other/repo/.github/workflows/build.yml@',
    'maven.yml must not call a workflow of another repository'],
  ['ricemath action', 'actions/checkout@', 'ricemath/build@',
    'maven.yml must not call a workflow of another repository'],
]) {
  test(`Given Maven ${name}, when the gate runs without grep, then it rejects the workflow`, () => {
    assert.ok(mavenWorkflow.includes(before));
    assertFailure(runGate({
      allowComponents: true, mavenWorkflow: mavenWorkflow.replace(before, after),
    }), message);
  });
}

test('the complete gate parses as Bash', () => {
  const result = spawnSync('/bin/bash', ['-n', join(root, 'tools/gate.sh')], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
test('only repository-file and required Excel and XLL skip paths remain', () => {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|command -v cc|rustup target list.*grep/);
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.deepEqual(skips, [
    'if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
    'if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"',
    'if [ -z "$TS_FILES" ]; then echo "SKIPPED: no wasm JavaScript files for TypeScript checking"',
    'else echo "SKIPPED: setuptools or wheel is not installed"; fi',
    'else echo "SKIPPED: node or excel/tools/addin.mjs missing"; fi',
    '  else echo "SKIPPED: @types/node missing (Excel test types)"; fi',
    'else echo "SKIPPED: tsc missing"; fi',
    'else echo "SKIPPED: eslint or typescript-eslint missing"; fi',
    'else echo "SKIPPED: prettier missing"; fi',
    'else echo "SKIPPED: node, excel/manifest.xml or excel/tools/addin.mjs missing"; fi',
    'else echo "SKIPPED: node or wasm32-unknown-unknown target missing"; fi',
    'else echo "SKIPPED: node, tsc or excel/tools/addin.mjs missing"; fi',
    '  if ! command -v "$XLL_CC" >/dev/null; then echo "SKIPPED: XLL compiler $XLL_CC missing"; return 1; fi',
    '  if ! grep -qx "$XLL_TARGET" <<< "$installed"; then echo "SKIPPED: XLL Rust target $XLL_TARGET missing"; return 1; fi',
    '  else echo "SKIPPED: XLL clang-tidy missing"; fi',
    '  else echo "SKIPPED: XLL cppcheck missing"; fi',
    '  else echo "SKIPPED: XLL wine missing"; fi',
  ]);
});

function runReleaseCheck(edit = () => {}) {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-release-'));
  try {
    for (const file of ['CITATION.cff', '.zenodo.json']) {
      copyFileSync(join(root, file), join(temp, file));
    }
    edit(temp);
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "release files: CITATION.cff and .zenodo.json"';
    const start = gate.indexOf(marker);
    assert.ok(start >= 0, 'release files gate step exists');
    const end = gate.indexOf('\nstep ', start + marker.length);
    return spawnSync('/bin/bash', ['-c', `step() { :; }\n${gate.slice(start, end)}`], {
      cwd: temp, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('Given real release files, when checked, then empty owner fields pass', () => {
  const result = runReleaseCheck();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`Given a filled doi in ${file}, when checked, then release validation fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, file);
      if (file.endsWith('.json')) {
        const metadata = JSON.parse(readFileSync(path, 'utf8'));
        metadata.doi = '10.0000/example';
        writeFileSync(path, JSON.stringify(metadata));
      } else {
        writeFileSync(path, `${readFileSync(path, 'utf8')}doi: "10.0000/example"\n`);
      }
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /doi must be empty/);
  });
}

test('Given CI, when read, then pinned steps run setup, prerequisite tests and gate', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 3);
  for (const action of actions) assert.match(action, /@[a-f0-9]{40} # v\S+$/);
  assert.doesNotMatch(workflow, /dtolnay/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.match(workflow, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
});

for (const [name, edit] of [
  ['title mismatch', (data) => { data.title = 'other'; }],
  ['license mismatch', (data) => { data.license = 'MIT'; }],
  ['publication date', (data) => { data.publication_date = '2026-12-04'; }],
  ['creator orcid', (data) => { data.creators[0].orcid = 'filled'; }],
  ['second creator orcid', (data) => { data.creators.push({ name: 'Example', orcid: 'filled' }); }],
  ['missing doi', (data) => { delete data.doi; }],
  ['invalid creators', (data) => { data.creators = null; }],
]) {
  test(`Given ${name}, when checked, then Zenodo validation fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, '.zenodo.json');
      const data = JSON.parse(readFileSync(path, 'utf8'));
      edit(data);
      writeFileSync(path, JSON.stringify(data));
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

for (const [name, before, after] of [
  ['version', 'cff-version: 1.2.0', 'cff-version: 1.1.0'],
  ['title', 'title: "ricemath-algebras"', ''],
  ['license', 'license: "MIT OR Apache-2.0"', 'license: "MIT"'],
  ['orcid', '', '    orcid: "filled"\n'],
  ['date-released', '', 'date-released: "2026-12-04"\n'],
]) {
  test(`Given invalid CFF ${name}, when checked, then release validation fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, 'CITATION.cff');
      const text = readFileSync(path, 'utf8');
      writeFileSync(path, before ? text.replace(before, after) : text + after);
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test('Given explicit empty CFF owner fields, when checked, then release validation passes', () => {
  const result = runReleaseCheck((temp) => {
    const path = join(temp, 'CITATION.cff');
    writeFileSync(path, `${readFileSync(path, 'utf8')}orcid: ""\ndoi: ""\ndate-released: ""\n`);
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given runner setup, when read, then it covers gate tools and extra Cargo manifests', () => {
  const path = join(root, '.github/workflows/gate-setup.sh');
  const result = spawnSync('/bin/bash', ['-n', path], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const setup = readFileSync(path, 'utf8');
  assert.match(setup, /set -euo pipefail/);
  assert.match(setup, /rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown/);
  assert.match(setup, /^cargo fetch --locked$/m);
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  for (const [, manifest] of gate.matchAll(/--manifest-path (\S+)/g)) {
    assert.ok(setup.includes(`cargo fetch --locked --manifest-path ${manifest}`));
  }
});

test('Given every tool of the gate, when the setup is read, then it installs it or the runner image has it', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const image = new Set(['c++', 'cc', 'g++', 'gcc', 'cargo', 'rustup', 'node', 'perl', 'prove', 'python3', 'go', 'nm', 'tsc']);
  const installedBy = {
    'clang-tidy': 'clang-tidy', cobc: 'gnucobol3', cppcheck: 'cppcheck', fpm: 'fortran-fpm', gfortran: 'gfortran',
    gofumpt: 'gofumpt@v', goimports: 'goimports@v',
    'golangci-lint': 'golangci-lint@v', mh_lint: 'miss_hit==', mh_metric: 'miss_hit==', mh_style: 'miss_hit==',
    mkoctfile: 'liboctave-dev', octave: 'octave', perlcritic: 'libperl-critic-perl', perltidy: 'perltidy',
    ruff: 'ruff==', staticcheck: 'staticcheck@v',
  };
  for (const tool of tools) {
    if (image.has(tool)) continue;
    const needle = installedBy[tool];
    assert.ok(needle !== undefined && setup.includes(needle), `setup does not install tool ${tool}`);
  }
});

// Exercise the actual XLL gate block without installing optional Windows tools.
for (const missing of ['compiler', 'target', 'wine']) {
  test(`Given no XLL ${missing}, when the gate block runs, then it skips and ends green`, () => {
    const temp = mkdtempSync(join(tmpdir(), 'algebras-xll-'));
    try {
      const bin = join(temp, 'bin');
      mkdirSync(bin);
      for (const tool of ['grep', 'sed', 'mkdir']) symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
      const mocks = {
        rustup: missing === 'target' ? 'exit 0' : "echo x86_64-pc-windows-gnu",
        cargo: missing === 'wine' ? 'echo native-static-libs: -lkernel32' : 'exit 73',
        'x86_64-w64-mingw32-gcc': 'case " $* " in *" -static-libgcc "*) exit 0;; *) echo "XLL must link libgcc statically" >&2; exit 74;; esac',
        'clang-tidy': 'exit 0',
        cppcheck: 'exit 0',
      };
      if (missing === 'compiler') delete mocks['x86_64-w64-mingw32-gcc'];
      for (const [tool, body] of Object.entries(mocks)) {
        writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const start = gate.indexOf('\nXLL_CC=');
      assert.ok(start >= 0, 'XLL gate block exists');
      const result = spawnSync('/bin/bash', ['-c',
        `set -euo pipefail\nJ="-j 2"\nstep() { printf '\n== %s\n' "$*"; }\n${gate.slice(start)}`], {
        cwd: temp, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, 0, result.stdout + result.stderr);
      const reason = { compiler: 'compiler x86_64-w64-mingw32-gcc',
        target: 'Rust target x86_64-pc-windows-gnu', wine: 'wine' }[missing];
      assert.equal(result.stdout.split(`SKIPPED: XLL ${reason} missing`).length - 1,
        missing === 'wine' ? 1 : 4, result.stdout);
      assert.equal((result.stdout.match(/== XLL:/g) ?? []).length, 4);
      assert.ok(result.stdout.endsWith('GATE GREEN\n'), result.stdout);
    } finally {
      rmSync(temp, { recursive: true, force: true });
    }
  });
}

let packageList;
function repositoryPackageList() {
  if (packageList === undefined) {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root, encoding: 'utf8', timeout: 30000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    packageList = result.stdout.split('\n').filter(Boolean);
  }
  return packageList;
}

function runPackageCheck(paths, status = 0) {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-package-'));
  try {
    const bin = join(temp, 'bin');
    mkdirSync(bin);
    writeFileSync(join(temp, 'list'), paths.map((path) => `${path}\n`).join(''));
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat '${join(temp, 'list')}'\nexit ${status}\n`,
      { mode: 0o755 });
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "crates.io package: file list and size"';
    const start = gate.indexOf(marker);
    assert.ok(start >= 0, 'crates.io package gate step exists');
    const end = gate.indexOf('\nstep ', start + marker.length);
    return spawnSync('/bin/bash', ['-c', `step() { :; }\n${gate.slice(start, end)}`], {
      cwd: root, encoding: 'utf8', timeout: 30000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when checked, then the package step passes', () => {
  const result = runPackageCheck(repositoryPackageList());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given an extra path tools/gate.sh, when checked, then the package step names it', () => {
  const result = runPackageCheck([...repositoryPackageList(), 'tools/gate.sh']);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed.*tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when checked, then the package step fails', () => {
  const result = runPackageCheck(repositoryPackageList().filter((path) => path !== 'LICENSE-MIT'));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});

test('Given a cargo that exits 1, when checked, then the package step fails', () => {
  const result = runPackageCheck(['Cargo.toml'], 1);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\njobs:$/m);
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(workflow, /pull_request|workflow_dispatch|schedule|id-token|crates-io-auth-action/);
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 1);
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, 'job publish-crate exists');
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read$/m);
  assert.match(check, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*nice -n 10 tools\/gate\.sh[\s\S]*test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"[\s\S]*cargo publish --dry-run --locked/);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/ri\/ce\/ricemath-algebras/);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => step.startsWith('run: cargo publish --locked\n'));
  assert.equal(publishSteps.length, 1, 'one cargo publish step exists');
  assert.match(publishSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n$/);
  const ciUses = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8')
    .split('\n').filter((line) => line.includes('uses:')).map((line) => line.trim());
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 4);
  for (const action of actions) assert.match(action, /@[a-f0-9]{40} # v\S+$/);
  for (const line of ciUses) assert.ok(check.includes(line), line);
}

const releaseWorkflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');

test('Given the release workflow, when checked, then tag trigger, organization token and pins hold', () => {
  checkReleaseWorkflow(releaseWorkflow);
});

const tokenEnv = '        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
for (const [name, edit] of [
  ['job level', (workflow) => workflow.replace(tokenEnv, '').replace(
    '    permissions:\n      contents: read\n    env:\n',
    '    permissions:\n      contents: read\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n',
  )],
  ['second step', (workflow) => workflow.replace(tokenEnv, '')
    + '      - run: echo misplaced\n' + tokenEnv],
  ['additional step', (workflow) => workflow + '      - run: echo duplicate\n' + tokenEnv],
  ['unguarded publish step', (workflow) => workflow.replace(
    "        if: steps.exists.outputs.found == 'false'\n", '',
  )],
]) {
  test(`Given a token at ${name}, when checked, then release validation fails`, () => {
    const changed = edit(releaseWorkflow);
    assert.notEqual(changed, releaseWorkflow, 'mutation changes the workflow');
    assert.throws(() => checkReleaseWorkflow(changed), assert.AssertionError);
  });
}
