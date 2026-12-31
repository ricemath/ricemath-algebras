// Gate prerequisites fail before builds, using an isolated tool PATH.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, readFileSync, readdirSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran',
  'go', 'gofmt', 'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker',
  'prove', 'python3', 'ruff', 'rustup', 'rustc', 'staticcheck', 'tsc', 'maturin', 'pyright',
  'java', 'javac', 'javadoc', 'dotnet', 'R', 'Rscript', 'gprbuild', 'gprls', 'gnatformat',
  'gnatcheck', 'gnatprove', 'kotlinc', 'php', 'swift', 'eslint', 'prettier', 'wine',
  'x86_64-w64-mingw32-gcc', 'pkg-config', 'bash', 'sh', 'git', 'awk', 'basename', 'cat',
  'chmod', 'cmp', 'cp', 'cut', 'diff', 'dirname', 'env', 'find', 'grep', 'head', 'ln',
  'make', 'mkdir', 'mktemp', 'nice', 'readlink', 'rm', 'gzip', 'sed', 'sort', 'tail', 'tar', 'tee', 'uname',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const modules = ['Test2::V0', 'pytest', 'setuptools', 'wheel', 'pip', 'venv', 'testthat',
  'codetools', 'AUnit (aunit.gpr)', 'PHP ffi', '@types/node', 'typescript-eslint'];

function runGate(options = {}) {
  const temp = mkdtempSync(join(tmpdir(), 'algebras-gate-'));
  try {
    const bin = join(temp, 'bin');
    const workflows = join(temp, '.github/workflows');
    mkdirSync(bin);
    mkdirSync(join(temp, 'tools'));
    if (options.workflow !== undefined) {
      mkdirSync(workflows, { recursive: true });
      writeFileSync(join(workflows, 'ci.yml'), options.workflow);
    }
    // Run only the actual prerequisite and workflow blocks, never builds or the full gate.
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const prefix = gate.slice(0, gate.indexOf('python3 -I tools/parts.py --write'));
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    const end = gate.indexOf('\nstep ', start + 5);
    writeFileSync(join(temp, 'tools/gate.sh'), `${prefix}\n${gate.slice(start, end)}\ncargo sentinel\n`);
    writeFileSync(join(temp, 'Cargo.toml'), 'rust-version = "1.87"\n');
    for (const module of ['@types/node', 'typescript-eslint']) {
      if (module !== options.missingModule) mkdirSync(join(temp, 'js/node_modules', module), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === options.missingTool || options.missingTools?.includes(tool)) continue;
      if (['dirname', 'sed', 'grep'].includes(tool)) {
        symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
        continue;
      }
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `
if [[ "$2" == --version ]]; then
  if [[ "$1" == "\${MISSING_COMPONENT:-}" ]]; then exit 8; fi
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      } else if (tool === 'cobc') {
        body = "printf 'cobc (GnuCOBOL) 3.2.0\\n'";
      } else if (tool === 'rustup') {
        body = `
if [[ "$1" == which ]]; then [[ \"\${MISSING_MODULE:-}\" != 'Rust toolchain 1.87' ]]; exit; fi
[[ "$*" == 'target list --installed' ]] || exit 8
[[ "\${BROKEN_RUSTUP:-}" != 1 ]] || exit 9
printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`;
      } else if (tool === 'perl') {
        body = '[[ "${MISSING_MODULE:-}" != "Test2::V0" ]]';
      } else if (tool === 'python3') {
        body = '[[ "$*" != "-c import ${MISSING_MODULE:-}" ]]';
      } else if (tool === 'Rscript') {
        body = '[[ "$*" != *"requireNamespace(\'${MISSING_MODULE:-}\'"* ]]';
      } else if (tool === 'gprls') {
        body = '[[ "${MISSING_MODULE:-}" != "AUnit (aunit.gpr)" ]]';
      } else if (tool === 'php') {
        body = '[[ "${MISSING_MODULE:-}" != "PHP ffi" ]]';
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
        MISSING_MODULE: options.missingModule ?? '',
        RICEMATH_JS_TOOLS: join(temp, 'js'),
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
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (!allowCargo) assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
test('Given several absent tools, when prerequisites run, then every missing tool is named', () => {
  const result = runGate({ missingTools: ['gcc', 'node', 'ruff'], missingModule: 'wheel' });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const name of ['gcc', 'node', 'ruff', 'wheel']) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  }
});

for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `MISSING TOOL: ${target}`);
  });
}
test('rustup listing failure is explicit', () => {
  assertFailure(runGate({ brokenRustup: true }), 'MISSING TOOL: rustup target list');
});
for (const module of [...modules, 'Rust toolchain 1.87']) {
  test(`missing module ${module} fails before cargo`, () => {
    assertFailure(runGate({ missingModule: module }), `MISSING TOOL: ${module}`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing ${component} component fails explicitly`, () => {
    const name = component;
    assertFailure(runGate({ allowComponents: true, missingComponent: component }),
      `MISSING TOOL: cargo ${name}`);
  });
}
test('unpinned workflow action fails', () => {
  assertFailure(runGate({ allowComponents: true, workflow: 'steps:\n  - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag');
});
for (const [name, workflow] of [
  ['no workflow folder', undefined],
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

test('the complete gate parses as Bash', () => {
  const result = spawnSync('/bin/bash', ['-n', join(root, 'tools/gate.sh')], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
test('Given the gate scripts, when searched, then no missing-tool skip remains', () => {
  for (const path of ['tools/gate.sh', 'ada/gate.sh', 'kotlin/gate.sh', 'php/gate.sh',
    'swift/gate.sh', 'vb/gate.sh', 'java/check.sh', 'csharp/check.sh', 'csharp/pack.sh',
    ...readdirSync(join(root, 'tools/gate.d')).filter((name) => name.endsWith('.sh'))
      .map((name) => `tools/gate.d/${name}`)]) {
    assert.doesNotMatch(readFileSync(join(root, path), 'utf8'), /SKIPPED|NOT RUN/);
  }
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
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 1);
  for (const action of actions) assert.match(action, /@[a-f0-9]{40} # v\S+$/);
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|rustup|RUSTUP_TOOLCHAIN/);
  assert.match(workflow, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
});

test('Given CI, when read, then the gate job runs in the shared image by sha256 digest', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  assert.doesNotMatch(workflow, /ricemath-gate:(?!.*@sha256)/);
});

test('Given CI, when read, then the checkout has full history and the safe.directory line', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[a-f0-9]{40} # v\S+\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});

test('Given the gate job steps, when read, then no step installs a tool or language', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.doesNotMatch(workflow, /apt-get|npm install|pip|go install|rustup (toolchain|target) (install|add)|cargo install/);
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

test('Given runner setup, when read, then it fetches every tracked Cargo.lock', () => {
  const path = join(root, '.github/workflows/gate-setup.sh');
  const result = spawnSync('/bin/bash', ['-n', path], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const setup = readFileSync(path, 'utf8');
  assert.match(setup, /set -euo pipefail/);
  assert.match(setup, /^\s*cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"$/m);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
});

test('Given runner setup, when read, then it installs no tool, language or target', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.doesNotMatch(setup, /apt-get|apt |npm |\bpip\b|python3 -m|go install|rustup|cargo install|\bsudo\b|maturin|curl |wget /);
  for (const tool of tools) {
    assert.doesNotMatch(setup, new RegExp(`(^|[\\s;&|])${tool.replace(/[+]/g, '\\+')} (install|add|-m)\\b`), tool);
  }
});

// Exercise the actual XLL gate block with isolated tools.
for (const missing of ['compiler', 'target', 'clang-tidy', 'cppcheck', 'wine']) {
  test(`Given no XLL ${missing}, when the gate block runs, then it fails and names the prerequisite`, () => {
    const temp = mkdtempSync(join(tmpdir(), 'algebras-xll-'));
    try {
      const bin = join(temp, 'bin');
      mkdirSync(bin);
      for (const tool of ['grep', 'sed', 'mkdir']) symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
      const mocks = {
        rustup: missing === 'target' ? 'exit 0' : "echo x86_64-pc-windows-gnu",
        cargo: 'echo native-static-libs: -lkernel32',
        'x86_64-w64-mingw32-gcc': 'case " $* " in *" -static-libgcc "*) exit 0;; *) echo "XLL must link libgcc statically" >&2; exit 74;; esac',
        'clang-tidy': 'exit 0',
        cppcheck: 'exit 0',
      };
      if (missing === 'compiler') delete mocks['x86_64-w64-mingw32-gcc'];
      delete mocks[missing];
      for (const [tool, body] of Object.entries(mocks)) {
        writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const start = gate.indexOf('\nXLL_CC=');
      assert.ok(start >= 0, 'XLL gate block exists');
      const result = spawnSync('/bin/bash', ['-c',
        `set -euo pipefail\nJ="-j 2"\nstep() { printf '\n== %s\n' "$*"; }\nmissing_tool() { echo \"MISSING TOOL: $*\" >&2; }\n${gate.slice(start, gate.indexOf('step \"Kotlin package tests\"'))}`], {
        cwd: temp, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, 1, result.stdout + result.stderr);
      const reason = { compiler: 'x86_64-w64-mingw32-gcc',
        target: 'x86_64-pc-windows-gnu', 'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', wine: 'wine' }[missing];
      assert.ok(result.stderr.includes(`MISSING TOOL: ${reason}`), result.stderr);
      assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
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

// Checks the release workflow for the trusted-publishing contract (no stored token).
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule/);
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 0, 'no secrets. reference');
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, 'job publish-crate exists');
  assert.doesNotMatch(check, /id-token/, 'id-token is not in the check job');
  assert.doesNotMatch(check, /tools\/gate\.sh/, 'the check job does not run tools/gate.sh');
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n      attestations: write$/m);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-algebras$/m);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => step.startsWith('run: cargo publish --locked\n'));
  assert.equal(publishSteps.length, 1, 'one cargo publish step exists');
  assert.match(publishSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 8);
  for (const action of actions) assert.match(action, /@[a-f0-9]{40} # \S+$/);
}

const releaseWorkflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');

test('Given the release workflow, when checked, then tag trigger, trusted publishing and pins hold', () => {
  checkReleaseWorkflow(releaseWorkflow);
});

for (const [name, edit] of [
  ['stored secret in the publish step', (workflow) => workflow.replace(
    '${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}',
  )],
  ['id-token in the check job', (workflow) => workflow.replace(
    '  check:\n    runs-on: ubuntu-24.04\n',
    '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n',
  )],
  ['no environment', (workflow) => workflow.replace('    environment: crates-io\n', '')],
  ['gate run in the check job', (workflow) => workflow.replace(
    '      - run: cargo package --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n',
  )],
  ['unguarded publish step', (workflow) => workflow.replace(
    "      - run: cargo publish --locked\n        if: steps.exists.outputs.found == 'false'\n",
    '      - run: cargo publish --locked\n',
  )],
]) {
  test(`Given a mutation of ${name}, when checked, then release validation fails`, () => {
    const changed = edit(releaseWorkflow);
    assert.notEqual(changed, releaseWorkflow, 'mutation changes the workflow');
    assert.throws(() => checkReleaseWorkflow(changed), assert.AssertionError);
  });
}

for (const [folder, tool, script] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'],
  ['vb', 'dotnet'], ['java', 'javac'], ['csharp', 'dotnet'], ['csharp', 'dotnet', 'pack.sh']]) {
  test(`Given no ${tool}, when ${folder}/${script ?? 'checks'} starts, then it fails with MISSING TOOL`, () => {
    const temp = mkdtempSync(join(tmpdir(), 'algebras-language-tool-'));
    try {
      symlinkSync('/usr/bin/dirname', join(temp, 'dirname'));
      const file = script ?? (['java', 'csharp'].includes(folder) ? 'check.sh' : 'gate.sh');
      const result = spawnSync('/bin/bash', [join(root, folder, file)], {
        env: { PATH: temp, HOME: temp }, encoding: 'utf8', timeout: 2000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
    } finally {
      rmSync(temp, { recursive: true, force: true });
    }
  });
}

test('Given no Ruff, when the lint checker probes it, then a missing-tool fault is recorded', () => {
  const result = spawnSync('python3', ['-I', '-c', `
import pathlib
import runpy
from unittest.mock import patch
checker = runpy.run_path('tools/lint/check_lints.py')
faults = []
with patch('shutil.which', return_value=None):
    checker['ruff_pairs'](pathlib.Path('.'), faults)
assert faults == ['MISSING TOOL: ruff'], faults
`], { cwd: root, encoding: 'utf8', timeout: 2000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
