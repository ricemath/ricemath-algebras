// Replays the fixture rows of the native build (wasm/examples/fixture_results.rs) under Node
// and compares status, bits and detail field. Node standard library only.
// Usage: node wasm/tests/replay.mjs <module.wasm> <fixture_results.tsv> [<oct_results.tsv> [<part_three.tsv>]]
// The third file holds the `O` lines of the integral, zero-divisor and octonion-symmetry group
// (fixture_results --octonion); every call of that group is replayed with equal bits.
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const [wasmPath, tsvPath, octPath, extraPath] = process.argv.slice(2);
// The fresh oracle points cover the first 55 functions; numbers 55 and up replay the rows of the
// native producer with --part-three (extraPath), which are checked bit for bit.
const FRESH_FUNCTIONS = 55;
if (!wasmPath || !tsvPath) {
  console.error('usage: replay.mjs <module.wasm> <fixture_results.tsv> [<oct_results.tsv> [<part_three.tsv>]]');
  process.exit(1);
}

const bits = new BigUint64Array(1);
const view = new Float64Array(bits.buffer);
const toHex = (v) => {
  view[0] = v;
  return bits[0].toString(16).padStart(16, '0');
};
const fromHex = (text) => {
  if (text === '-') return [];
  return text.split(',').map((h) => {
    bits[0] = BigInt(`0x${h}`);
    return view[0];
  });
};
const hexList = (values) => (values.length === 0 ? '-' : values.map(toHex).join(','));

const module = await WebAssembly.compile(readFileSync(wasmPath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

const failures = [];
const fail = (text) => {
  failures.push(text);
};
const seen = new Set();
let rows = 0;
let end = -1;
for (const line of [tsvPath, extraPath].filter(Boolean).flatMap((p) => readFileSync(p, 'utf8').split('\n'))) {
  if (line === '') continue;
  if (line.startsWith('END ')) {
    end = (end < 0 ? 0 : end) + Number(line.slice(4));
    continue;
  }
  const [tag, kind, number, name, id, args, want, status, field] = line.split('\t');
  if (tag !== 'R' || field === undefined) {
    fail(`bad line: ${line.slice(0, 80)}`);
    continue;
  }
  rows += 1;
  const index = Number(number);
  seen.add(index);
  const at = `${kind} ${name} ${id}`;
  let gotStatus = 0;
  let gotField = '-';
  let got = [];
  try {
    got = m.f64.call(m.functionNames[index], fromHex(args));
  } catch (e) {
    if (!(e instanceof AlgebrasError)) throw e;
    gotStatus = e.status;
    gotField = e.input === '' ? '-' : e.input;
  }
  if (String(gotStatus) !== status) fail(`${at}: status ${gotStatus}, native ${status}`);
  else if (gotField !== field) fail(`${at}: detail field ${gotField}, native ${field}`);
  else if (hexList(got) !== want) fail(`${at}: bits ${hexList(got)}, native ${want}`);
}
if (end !== rows) fail(`count ${rows} differs from END ${end}`);
// Numbers 102 and up (rotation conversions) are replayed from tests/fixtures/rotation.tsv below.
const ROTATION_FIRST = 102;
for (let n = 0; n < Math.min(ROTATION_FIRST, m.functionNames.length); n += 1) {
  if (!seen.has(n)) fail(`function number ${n} (${m.functionNames[n]}) has no line`);
}

// Fresh oracle points (route O values from tools/sverif/fresh_points.py), through the wire call.
const freshPath = new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url);
const fresh = new Set();
const nameIndex = (fn) =>
  m.functionNames.findIndex((n) => new RegExp(`^rm_algebras_(cd_|division_)?${fn}$`).test(n));
const wireSlots = (index, sigText, argText) => {
  const slots = [];
  const gammas = sigText.includes(':')
    ? sigText.split(':')[1].split(',').filter((v) => v !== '').map(Number)
    : [];
  if (!((index >= 12 && index <= 27) || index === 37 || (index >= 45 && index <= 54))) {
    slots.push(gammas.length, ...gammas);
  }
  if (index === 38) return [...slots, 4];
  const list = argText === '-' ? [] : argText.split('|');
  const prefixed = index === 1 || (index >= 4 && index <= 10) || index === 30 || index === 39;
  list.forEach((arg, i) => {
    const values = arg.split(';').map(Number);
    if (prefixed && i + 1 < list.length) slots.push(values.length);
    slots.push(...values);
  });
  return slots;
};
for (const line of readFileSync(freshPath, 'utf8').split('\n')) {
  const f = line.split('\t');
  if (line.startsWith('#') || (f[0] !== 'f64' && f[0] !== 'f32')) continue;
  // Wide table: type function case sig a..j error o scale k route_x.
  if (f.length < 23 || f[19] !== '-') continue; // error rows are checked elsewhere
  const argCells = f.slice(4, 19).filter((v) => v !== '-');
  const argText = argCells.length ? argCells.join('|') : '-';
  const [type, name, id, sigText] = f;
  const [want, scale, k] = f.slice(20, 23);
  const index = nameIndex(name);
  if (index < 0) {
    fail(`fresh ${name}: no wasm function`);
    continue;
  }
  const eps = type === 'f32' ? 2 ** -23 : 2 ** -52;
  let got;
  try {
    got = m.f64.call(m.functionNames[index], wireSlots(index, sigText, argText));
  } catch (e) {
    fail(`fresh ${type} ${name} ${id}: ${e}`);
    continue;
  }
  const expected = want.split(';').map(Number);
  const scales = scale.split(';').map(Number);
  fresh.add(name);
  // The wire returns the count first and then pairs for the zero-divisor search.
  const values = name === 'two_term_zero_divisors' ? got.slice(0, 1) : got;
  if (values.length !== expected.length) {
    fail(`fresh ${type} ${name} ${id}: length ${values.length}, oracle ${expected.length}`);
    continue;
  }
  expected.forEach((o, i) => {
    if (!(Math.abs(values[i] - o) <= Number(k) * eps * scales[i % scales.length])) {
      fail(`fresh ${type} ${name} ${id}[${i}]: ${values[i]} vs oracle ${o}`);
    }
  });
}
if (fresh.size !== FRESH_FUNCTIONS) {
  fail(`fresh points cover ${fresh.size} of ${FRESH_FUNCTIONS} functions`);
}


// Rotation conversions: replay the rows of tests/fixtures/rotation.tsv in place, at the bound of the
// Rust test (k * epsilon * scale, a quaternion may differ in sign), then round trips and invalid input.
{
  const ORDERS = ['xyz', 'xzy', 'yxz', 'yzx', 'zxy', 'zyx', 'xyx', 'xzx', 'yxy', 'yzy', 'zxz', 'zyz'];
  const EPS = 2 ** -52;
  const used = new Set();
  const nums = (t) => t.split(';').map(Number);
  const text = readFileSync(new URL('../../tests/fixtures/rotation.tsv', import.meta.url), 'utf8');
  const sameRotation = (a, b) => {
    const plus = Math.max(...a.map((v, i) => Math.abs(v - b[i])));
    const minus = Math.max(...a.map((v, i) => Math.abs(v + b[i])));
    return Math.min(plus, minus);
  };
  let replayed = 0;
  for (const line of text.split('\n')) {
    if (line === '' || line.startsWith('#') || line.startsWith('function\t')) continue;
    const [fn, argText, o, x, scale, k] = line.split('\t');
    const args = argText.split('|').map(nums);
    let got;
    let call;
    if (fn === 'from_rotation_vector') call = 'fromRotationVector';
    else if (fn === 'mean_rotation') call = 'meanRotation';
    else if (fn.startsWith('from_euler_')) call = 'fromEuler';
    else continue;
    if (call === 'fromRotationVector') got = m.f64.fromRotationVector(args[0]);
    else if (call === 'meanRotation') got = m.f64.meanRotation([...args[0], ...args[1]], args[2]);
    else got = m.f64.fromEuler(args[0], ORDERS.indexOf(fn.slice('from_euler_'.length)));
    used.add(call);
    replayed += 1;
    for (const want of [o, x]) {
      const expected = nums(want);
      const sign = got.reduce((t, v, i) => t + v * expected[i], 0) < 0 ? -1 : 1;
      expected.forEach((e, i) => {
        if (!(Math.abs(got[i] * sign - e) <= Number(k) * EPS * nums(scale)[i])) {
          fail(`rotation ${fn} ${argText}[${i}]: ${got[i]} vs ${e}`);
        }
      });
    }
    if (call === 'fromEuler') {
      // The other four conversions return to the same rotation.
      const order = ORDERS.indexOf(fn.slice('from_euler_'.length));
      const angles = m.f64.toEuler(got, order);
      const back = m.f64.fromEuler(angles.slice(0, 3), order);
      if (sameRotation(got, back) > 4e-14 || angles[3] !== 0) fail(`rotation toEuler ${fn}`);
      const fromMatrix = m.f64.rotationFromMatrix(
        // The matrix of the quaternion, written from the definition (a check input, not a fixture value).
        (([w, a, b, c]) => [1 - 2 * (b * b + c * c), 2 * (a * b - w * c), 2 * (a * c + w * b), 2 * (a * b + w * c), 1 - 2 * (a * a + c * c), 2 * (b * c - w * a), 2 * (a * c - w * b), 2 * (b * c + w * a), 1 - 2 * (a * a + b * b)])(got));
      if (sameRotation(got, fromMatrix) > 3e-14) fail(`rotation rotationFromMatrix ${fn}`);
      const axisAngle = m.f64.toAxisAngle(got);
      const vector = m.f64.toRotationVector(got);
      if (Math.abs(vector[2] - axisAngle[2] * axisAngle[3]) > 1e-15) fail(`rotation toRotationVector ${fn}`);
      if (sameRotation(got, m.f64.fromRotationVector(vector)) > 3e-14) fail(`rotation fromRotationVector ${fn}`);
    }
  }
  if (replayed !== 29) fail(`rotation rows ${replayed}`);
  used.add('rotationFromMatrix').add('toAxisAngle').add('toRotationVector').add('toEuler');
  if (used.size !== 7) fail(`rotation replay covers ${used.size} of 7 functions`);
  const invalid = [
    ['rotationFromMatrix', [[2, 0, 0, 0, 1, 0, 0, 0, 1]], 'matrix'],
    ['toAxisAngle', [[0, 0, 0, 0]], 'q'],
    ['fromRotationVector', [[Number.NaN, 0, 0]], 'vector'],
    ['toRotationVector', [[0, 0, 0, 0]], 'q'],
    ['fromEuler', [[0, 0, 0], 12], 'order'],
    ['toEuler', [[1, 0, 0, 0], 12], 'order'],
    ['meanRotation', [[1, 0, 0, 0], [-1]], 'weights'],
  ];
  for (const [fn, a, field] of invalid) {
    try {
      m.f64[fn](...a);
      fail(`rotation ${fn}: no error for invalid input`);
    } catch (e) {
      if (!(e instanceof AlgebrasError) || e.code !== 'invalid_input' || e.input !== field) fail(`rotation ${fn}: wrong error ${e}`);
    }
  }
}

// The module version equals the core VERSION (Cargo.toml) and every wasm name is a C name.
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const coreVersion = /^version = "([^"]+)"/m.exec(cargo)?.[1];
if (m.version !== coreVersion) fail(`wasm version ${m.version}, core ${coreVersion}`);
const header = ['ricemath_algebras.h', 'ricemath_algebras_octonion.h', 'ricemath_algebras_exact.h']
  .map((f) => readFileSync(new URL('../../capi/include/' + f, import.meta.url), 'utf8'))
  .join('\n');
for (const n of m.functionNames) {
  if (!header.includes(`${n}(`)) fail(`wasm function ${n} is not declared in the C header`);
}

// Three named members agree with call.
const same = (a, b) => hexList(a) === hexList(b);
const sig = [-1, -1];
const q = [1, 2, 3, 4];
const r = [0.5, -1.5, 2, 0.25];
if (!same(m.f64.cdMul(sig, q, r), m.f64.call('rm_algebras_cd_mul', [sig.length, ...sig, 4, ...q, ...r]))) {
  fail('member cdMul differs from call');
}
const d = m.f64.dualSin([0.5, 0.25]);
if (!same([d.value, d.derivative], m.f64.call('rm_algebras_dual_sin', [0.5, 0.25]))) {
  fail('member dualSin differs from call');
}
if (m.f64.isCommutative([0]) !== (m.f64.call('rm_algebras_is_commutative', [1, 0])[0] !== 0)) {
  fail('member isCommutative differs from call');
}

// The group of integral octonions, zero divisors and octonion symmetries: native bits and oracle.
let octRows = 0;
if (octPath !== undefined) {
  const oracle = new Map();
  const fixture = new URL('../../tests/fixtures/oct_wasm.tsv', import.meta.url);
  for (const line of readFileSync(fixture, 'utf8').split('\n')) {
    if (line === '' || line.startsWith('#') || line.startsWith('function\t')) continue;
    const [name, id, , want] = line.split('\t');
    oracle.set(`${name} ${id}`, want);
  }
  const covered = new Set();
  let octEnd = -1;
  for (const line of readFileSync(octPath, 'utf8').split('\n')) {
    if (line === '') continue;
    if (line.startsWith('END ')) {
      octEnd = Number(line.slice(4));
      continue;
    }
    const [tag, number, name, id, args, want, status, field] = line.split('\t');
    if (tag !== 'O' || field === undefined) {
      fail(`bad octonion line: ${line.slice(0, 80)}`);
      continue;
    }
    octRows += 1;
    const full = `rm_algebras_${name}`;
    const at = `octonion ${name} ${id}`;
    if (m.octonionNames[Number(number)] !== full) {
      fail(`${at}: function number ${number} is ${m.octonionNames[Number(number)]}`);
      continue;
    }
    covered.add(full);
    let gotStatus = 0;
    let gotField = '-';
    let got = [];
    try {
      got = m.octonion.call(full, fromHex(args));
    } catch (e) {
      if (!(e instanceof AlgebrasError)) throw e;
      gotStatus = e.status;
      gotField = e.input === '' ? '-' : e.input;
    }
    if (String(gotStatus) !== status) fail(`${at}: status ${gotStatus}, native ${status}`);
    else if (gotField !== field) fail(`${at}: detail field ${gotField}, native ${field}`);
    else if (hexList(got) !== want) fail(`${at}: bits ${hexList(got)}, native ${want}`);
    const exact = oracle.get(`${name} ${id}`);
    if (exact === undefined) fail(`${at}: no fixture row`);
    else if (exact !== '-') {
      const approx = exact.startsWith('~');
      const list = exact.slice(approx ? 1 : 0).split(',').map(Number);
      const ok = got.length === list.length && list.every((w, i) =>
        (approx ? Math.abs(got[i] - w) <= 64 * Number.EPSILON * Math.max(1, Math.abs(w)) : got[i] === w));
      if (!ok) fail(`${at}: result ${got} vs oracle ${exact}`);
    }
  }
  if (octEnd !== octRows) fail(`octonion count ${octRows} differs from END ${octEnd}`);
  for (const n of m.octonionNames) {
    if (!covered.has(n)) fail(`octonion function ${n} has no replay line`);
  }
}

if (failures.length > 0) {
  for (const text of failures.slice(0, 20)) console.error(text);
  console.error(`wasm replay: ${failures.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows and ${octRows} octonion rows with equal bits`);
