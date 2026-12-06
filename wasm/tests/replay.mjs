// Replays the fixture rows of the native build (wasm/examples/fixture_results.rs) under Node
// and compares status, bits and detail field. Node standard library only.
// Usage: node wasm/tests/replay.mjs <module.wasm> <fixture_results.tsv>
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error('usage: replay.mjs <module.wasm> <fixture_results.tsv>');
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
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (line === '') continue;
  if (line.startsWith('END ')) {
    end = Number(line.slice(4));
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
for (let n = 0; n < m.functionNames.length; n += 1) {
  if (!seen.has(n)) fail(`function number ${n} (${m.functionNames[n]}) has no line`);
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

if (failures.length > 0) {
  for (const text of failures.slice(0, 20)) console.error(text);
  console.error(`wasm replay: ${failures.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
