// Replays the exact division, determinant and uncertain quotient calls through the module under
// Node, against the reference rows of tests/fixtures (read in place; no value is typed here).
// Node standard library only. Usage: node wasm/tests/division.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const m = await load(readFileSync(process.argv[2]));
const d = m.division;
const header = readFileSync(new URL('../../capi/include/ricemath_algebras_exact.h', import.meta.url), 'utf8');
assert.equal(m.divisionNames.length, 9);
for (const n of m.divisionNames) assert.ok(header.includes(`${n}(`), `${n} is not in the C header`);

const rows = (file) => readFileSync(new URL(`../../tests/fixtures/${file}`, import.meta.url), 'utf8')
  .split('\n').filter((l) => l !== '' && !l.startsWith('#')).slice(1).map((l) => l.split('\t'));
const LIMIT = 2n ** 53n;
// One fraction text "n/d" of a part (the part after a comma is not read, as in the Python tests).
const frac = (part) => part.split(',')[0].split('/').map((x) => BigInt(x));
const vec = (text) => text.split(';').map(frac);
const fits = (v) => v.every(([n, den]) => n.valueOf() <= LIMIT && -n <= LIMIT && den <= LIMIT);
const text = (r) => r.num.map((n, i) => `${n}/${r.den[i]}`).join(';');
const showExpected = (v) => v.map(([n, den]) => `${n}/${den}`).join(';');

const calls = {
  inverse_exact: (sig, a, b) => d.inverseExact(sig, b.map((x) => Number(x[0])), b.map((x) => Number(x[1]))),
  div_right_exact: (sig, a, b) => d.divRightExact(sig, a.map((x) => Number(x[0])), a.map((x) => Number(x[1])), b.map((x) => Number(x[0])), b.map((x) => Number(x[1]))),
  div_left_exact: (sig, a, b) => d.divLeftExact(sig, a.map((x) => Number(x[0])), a.map((x) => Number(x[1])), b.map((x) => Number(x[0])), b.map((x) => Number(x[1]))),
};
let count = 0;
let noValue = 0;
for (const row of rows('coefficients.tsv')) {
  if (row[1] !== '0' || !(row[0] in calls)) continue;
  const sig = row[2] === '-' ? [] : row[2].split(',').map(Number);
  const a = vec(row[3]);
  const b = vec(row[4]);
  if (!fits(a) || !fits(b)) continue;
  if (row[5] === 'NoValue') {
    assert.throws(() => calls[row[0]](sig, a, b), (e) => e instanceof AlgebrasError && e.kind === 'no_value', row.join(' '));
    noValue += 1;
  } else {
    const want = vec(row[5]);
    if (!fits(want)) continue;
    assert.equal(text(calls[row[0]](sig, a, b)), showExpected(want), row.join(' '));
  }
  count += 1;
}
assert.ok(count > 20, `only ${count} coefficient rows`);
assert.ok(noValue > 0);

let sed = 0;
for (const row of rows('sedenion.tsv')) {
  if (row[0] !== 'zero_divisor_quartic' && row[0] !== 'left_determinant') continue;
  const v = row[3].split(';').map(Number);
  if (BigInt(row[5]) > LIMIT || -BigInt(row[5]) > LIMIT) {
    assert.throws(() => (row[0] === 'left_determinant' ? d.leftDeterminant(v) : d.zeroDivisorQuartic(v)), AlgebrasError);
    continue;
  }
  const got = row[0] === 'left_determinant' ? d.leftDeterminant(v) : d.zeroDivisorQuartic(v);
  assert.equal(String(got), row[5], row.join(' '));
  sed += 1;
}
assert.ok(sed > 10, `only ${sed} sedenion rows`);

// The associator of a commutative algebra is zero.
const z = d.associatorExact([-1], [1, 2], [1, 1], [3, 4], [1, 1], [5, 6], [1, 1]);
assert.deepEqual([...z.num], [0, 0]);

// Zero covariance gives zero covariance; the value is the same for both sides of the quotient.
const sig = [-1, -1];
const a = [1, 2, 3, 4];
const b = [0.5, -1, 2, 0.25];
const zero = new Array(16).fill(0);
for (const f of [d.divRightU, d.divLeftU]) {
  const r = f.call(d, sig, a, b, zero, zero);
  assert.equal(r.value.length, 4);
  assert.ok(r.cov.every((c) => c === 0));
}
// x * x with x = 2 and variance 0.25 has variance 4 (steps: input 0, input 0, mul).
const e = d.evaluateU([], [0, 0, -1], 1, [2], [0.25]);
assert.deepEqual([...e.value], [4]);
assert.ok(Math.abs(e.cov[0] - 4) < 1e-12);

// Invalid input.
assert.throws(() => d.leftDeterminant([1, 2, 3]), AlgebrasError);
assert.throws(() => d.zeroDivisorQuartic([1]), AlgebrasError);
assert.throws(() => d.inverseExact([-1], [0, 0], [1, 1]), (x) => x instanceof AlgebrasError && x.kind === 'no_value');
assert.throws(() => d.evaluateU([], [-9], 1, [2], [0.25]), AlgebrasError);
assert.throws(() => d.divRightU(sig, a, [1], zero, zero), AlgebrasError);
console.log(`division.mjs: ${count} coefficient rows, ${sed} sedenion rows, all calls ok`);
