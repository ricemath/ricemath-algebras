// Number forms cover the shared index and reject lossy integer conversion.
import { EXAMPLES } from './number-examples.mjs';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { NUMBER_FORMS } from '../js/number-forms.js';
import { load } from '../js/algebras.js';
const m = await load(readFileSync(process.argv[2] ?? process.env.RICEMATH_ALGEBRAS_WASM ?? new URL('../../target/wasm/ricemath_algebras_wasm.wasm', import.meta.url)));
assert.equal(m.f64.cdNormF32([-1], [2, 0.5]), 4.25);
assert.equal(m.f64.cdNormRatio([-1], [2n, { num: 1n, den: 2n }]), 4.25);
assert.throws(() => m.f64.cdNormRatio([-1], [9007199254740993n, 0n]));
assert.throws(() => m.f64.cdNormRatio([-1], [{ num: 1n, den: 0n }, 0n]));
assert.throws(() => m.f64.cdNormF32([-1], [1e40, 0]));
assert.throws(() => m.f64.cdNormF32([-1], [1e20, 0]));
assert.throws(() => m.f64.cdNormRatio([-1], [1n << 63n, 0n]));
assert.throws(() => m.f64.cdNormRatio([-1], [-(1n << 63n) - 1n, 0n]));
assert.throws(() => m.f64.cdNormRatio([-1], [{ num: 1n, den: 1n << 63n }, 0n]));
assert.throws(() => m.f64.cdNormRatio([-1], [1, 0n]));
assert.equal(m.f64.cdNormRatio([-1], [{ num: 2n, den: -2n }, 0n]), 1);
assert.equal(m.f64.cdNormRatio([-1], [{ num: 9007199254740993n, den: 9007199254740993n }, 0n]), 1);
assert.equal(m.f64.cdNormRatio([-1], [-(1n << 63n), 0n]), 2 ** 126);
console.log('number forms: conversion edge cases pass');

// Read executable documentation examples to reuse the plain API's established calls.
const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const samples = new Map();
const groups = { TABLE: 'f64', OCTONION_TABLE: 'octonion', DIVISION_TABLE: 'division', BRACKET_TABLE: 'bracket', LARGE_TABLE: 'large' };
const traced = { ...m };
for (const [table, group] of Object.entries(groups)) {
  traced[group] = new Proxy({}, {
    get(target, member) {
      const fn = m[group][member];
      if (typeof fn !== 'function') return fn;
      return (...args) => {
        const result = fn.apply(m[group], args);
        samples.set(`${table}:${String(member)}`, args);
        return result;
      };
    },
  });
}
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
for (const match of page.matchAll(/```js\n([\s\S]*?)```/g)) {
  if (/import |await load|fetch\(/.test(match[1])) continue;
  await new AsyncFunction('m', 'console', match[1])(traced, { log() {} });
}
const unit = (n, i = 0) => Array.from({ length: n }, (_, k) => Number(k === i));
const identity = Array.from({ length: 64 }, (_, k) => Number(k % 9 === 0));
const triple = [...unit(8, 1), ...unit(8, 2), ...unit(8, 4)];
const angleRow = readFileSync(new URL('../../tests/fixtures/annihilator_angles.tsv', import.meta.url), 'utf8').split('\n').find((l) => l && !l.startsWith('#') && !l.startsWith('case')).split('\t');
const extra = {
  annihilatorAngles: [angleRow[1].split(';').map(Number), angleRow[2].split(';').map(Number)],
  zeroDivisorFromOctonions: [unit(7), unit(7, 1)],
  derivationMatrix: [unit(8, 1), unit(8, 2)],
  isDerivation: [Array(64).fill(0)], isAutomorphism: [identity],
  derivationDefect: [Array(64).fill(0)], automorphismDefect: [identity],
  derivationBasis: [], automorphismFromTriple: [triple],
  automorphismFromTripleFloat: [triple, 1e-12], trialityMatrices: [unit(8)],
  trialityIdentityHolds: [unit(8), unit(8, 1), unit(8, 2)], expDerivation: [Array(64).fill(0)],
  rotationFromMatrix: [[1, 0, 0, 0, 1, 0, 0, 0, 1]], toAxisAngle: [unit(4)],
  fromRotationVector: [[0.2, 0, 0]], toRotationVector: [unit(4)],
  fromEuler: [[0.2, 0.1, 0.3], 0], toEuler: [unit(4), 0],
  meanRotation: [[...unit(4), ...unit(4)], [1, 1]],
  isZeroDivisorFloatIn: [[-1], 0, [1, 0]], annihilatorFloatIn: [[-1], 1, [0, 0]],
};
const roundResult = (v) => typeof v === 'number' ? Math.fround(v) : Array.isArray(v)
  ? v.map(roundResult) : v && typeof v === 'object'
    ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, roundResult(x)])) : v;
const asRatio = (v) => Number.isInteger(v) ? BigInt(v) : { num: BigInt(Math.round(v * 1e12)), den: 1000000000000n };
const ratioPlain = (v) => typeof v === 'bigint' ? Number(v) : Number(v.num) / Number(v.den);
const index = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8').trim().split('\n').slice(1).map((line) => line.split('\t'));
const wrapper = readFileSync(new URL('../js/algebras.js', import.meta.url), 'utf8');
const exceptions = readFileSync(new URL('../../docs/number-forms-wasm.md', import.meta.url), 'utf8');
assert.ok(page.includes(exceptions.slice(exceptions.indexOf('| Function |')).trim()), 'README names each wire exception');
const apiBindings = new Map();
for (const [table] of Object.entries(groups)) {
  const body = wrapper.match(new RegExp(`const ${table} = \\[([\\s\\S]*?)\n\\];`))[1];
  for (const [, member, name] of body.matchAll(/\['(\w+)', '(\w+)'/g)) apiBindings.set(`${table}:${member}`, name);
}
for (const [module, fn, , f32, , ratio, integer] of index) {
  const keys = [...apiBindings].filter(([, name]) => name === `${module}_${fn}` || name === fn).map(([key]) => key);
  for (const [form, availability] of [['F32', f32], ['Ratio', ratio], ['Ratio', integer === '-' ? ratio : integer]]) {
    const present = keys.some((key) => NUMBER_FORMS[key]?.[1].includes(form));
    if (availability === '-') assert.equal(present, false, `${module}::${fn} has no ${form}`);
    else assert.ok(present || exceptions.includes(`| \`${module}::${fn}\` | \`${form === 'F32' ? 'f32' : 'ratio'}\` |`), `missing form and reason: ${module}::${fn} ${form}`);
  }
}
let indexed = 0;
let checked = 0;
for (const [key, [indices, forms]] of Object.entries(NUMBER_FORMS)) {
  const [table, member] = key.split(':');
  const api = m[groups[table]];
  const name = apiBindings.get(key);
  const row = index.find(([module, fn]) => name === `${module}_${fn}` || name === fn);
  const example = EXAMPLES[`${row[0]}::${row[1]}`];
  const fallback = samples.get(key) ?? extra[member];
  const args = example?.length === fallback?.length ? example : fallback;
  if (args === example) indexed += 1;
  assert.ok(args, `missing example for ${key}`);
  for (const form of forms) {
    assert.equal(typeof api[member + form], 'function', key + form);
    const convert = form === 'F32' ? Math.fround : asRatio;
    const inputs = args.map((v, i) => !indices.includes(i) ? v : Array.isArray(v) ? v.map(convert) : convert(v));
    const plain = form === 'F32' ? inputs : inputs.map((v, i) => !indices.includes(i) ? v : Array.isArray(v) ? v.map(ratioPlain) : ratioPlain(v));
    const expected = api[member](...plain);
    assert.deepEqual(api[member + form](...inputs), form === 'F32' ? roundResult(expected) : expected, key + form);
    if (form === 'Ratio' && indices.length) {
      for (const invalid of [9007199254740993n, { num: 1n, den: 0n }, 1n << 63n]) {
        const invalidInputs = inputs.map((v, i) => i !== indices[0] ? v : Array.isArray(v) ? [invalid, ...v.slice(1)] : invalid);
        assert.throws(() => api[member + form](...invalidInputs), undefined, key + ' rejects invalid ratio');
      }
    }
    checked += 1;
  }
}
console.log(`number forms: ${checked} generated calls agree with plain functions (${indexed} indexed examples)`);
