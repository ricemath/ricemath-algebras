// Replays the integral, zero-divisor and octonion-symmetry calls through the module under Node,
// against exact values and the fixture of annihilator angles. Node standard library only.
// Usage: node wasm/tests/octonion.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const m = await load(readFileSync(process.argv[2]));
const o = m.octonion;
const header = readFileSync(new URL('../../capi/include/ricemath_algebras_octonion.h', import.meta.url), 'utf8');
assert.equal(m.octonionNames.length, 47);
for (const n of m.octonionNames) assert.ok(header.includes(`${n}(`), `${n} is not in the C header`);

// A division with remainder of integral octonions: a = q b + r and 2 N(r) <= N(b).
const A = [6, 2, 0, 0, 0, 0, 0, 0];
const B = [4, 2, 0, 0, 0, 0, 0, 0];
const { quotient, remainder } = o.octonionDivRemRight(1, A, B);
const back = o.integralOctonionMul(1, quotient, B).map((v, i) => v + remainder[i]);
assert.deepEqual(back, A);
assert.ok(2 * o.octonionNorm(1, remainder) <= o.octonionNorm(1, B));
const left = o.octonionDivRemLeft(1, A, B);
assert.deepEqual(o.integralOctonionMul(1, B, left.quotient).map((v, i) => v + left.remainder[i]), A);

// Hurwitz quaternions.
assert.equal(o.isHurwitz([1, 1, 1, 1]), true);
assert.equal(o.isHurwitz([1, 0, 0, 0]), false);
assert.equal(o.hurwitzCount(1), 24);
assert.equal(o.hurwitzForEach(1).length, 24);
assert.deepEqual(o.hurwitzMul([1, 1, 1, 1], [4, 0, 0, 0]), [2, 2, 2, 2]);
assert.equal(o.octonionCount(1), 240);
assert.equal(o.octonionForEach(1, 1).length, 240);
assert.deepEqual(o.hurwitzNearest([1.9, 0.1, 0, 0]), [4, 0, 0, 0]);
assert.deepEqual(o.hurwitzNearestExact([2, 0, 0, 0], [1, 1, 1, 1]), [4, 0, 0, 0]);
assert.deepEqual(o.octonionNearest(1, [3, 1, 0, 0, 0, 0, 0, 0]), [6, 2, 0, 0, 0, 0, 0, 0]);
assert.equal(o.isIntegralOctonion(1, B), true);
assert.equal(o.hurwitzUnit(0).length, 4);
assert.equal(o.octonionUnit(1, 0).length, 8);
assert.equal(o.hurwitzDivRemRight([1, 1, 1, 1], [2, 0, 0, 0]).quotient.length, 4);

// The zero divisors of dimension 32.
const sig = [-1, -1, -1, -1, -1];
const v = new Array(32).fill(0);
v[1] = 1;
v[10] = 1;
assert.equal(o.zeroDivisorWorkLen(5), 1024);
assert.equal(o.isZeroDivisorIn(sig, 0, v), true);
assert.equal(o.isZeroDivisorFloatIn(sig, 0, v), 1);
const basis = o.annihilatorIn(sig, 0, v);
assert.ok(basis.length > 0 && basis.every((w) => w.length === 32));
assert.ok(o.annihilatorFloatIn(sig, 1, v).length > 0);
assert.equal(o.isZeroDivisorIn(sig, 0, [1, ...new Array(31).fill(0)]), false);
const counts = o.twoTermZeroDivisorCount(4);
assert.equal(o.twoTermZeroDivisorPlanes(4).length, counts.planes);
assert.equal(o.zeroDivisorFromOctonions([1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]).length, 16);

// Annihilator angles: every row of the fixture, 64 eps of the oracle.
const rows = readFileSync(new URL('../../tests/fixtures/annihilator_angles.tsv', import.meta.url), 'utf8')
  .split('\n').filter((l) => l !== '' && !l.startsWith('#') && !l.startsWith('case'));
assert.equal(rows.length, 1000);
for (const row of rows) {
  const [, a, b, want] = row.split('\t');
  const got = o.annihilatorAngles(a.split(';').map(Number), b.split(';').map(Number));
  want.split(';').forEach((w, i) => assert.ok(Math.abs(got[i] - Number(w)) < 64 * Number.EPSILON));
}

// Octonion symmetries, float and exact.
const e = (i) => Array.from({ length: 8 }, (_, j) => Number(i === j));
const basisF = o.derivationBasis();
assert.equal(basisF.length, 896);
assert.equal(o.isDerivation(basisF.slice(0, 64)), true);
assert.equal(o.isDerivationI64(o.derivationBasisI64().slice(0, 64)), true);
const dm = o.derivationMatrixI64(e(1), e(2));
assert.equal(o.isDerivationI64(dm), true);
assert.ok(o.derivationDefect(dm) < 1e-12);
const { matrix, defect } = o.expDerivation(dm);
assert.ok(defect < 1e-9 && o.automorphismDefect(matrix) < 1e-9);
const triple = [...e(1), ...e(2), ...e(4)];
assert.equal(o.isAutomorphismI64(o.automorphismFromTripleI64(triple)), true);
assert.equal(o.isAutomorphism(o.automorphismFromTripleFloat(triple, 1e-9)), true);
assert.equal(o.isAutomorphism(o.automorphismFromTriple(triple)), true);
assert.equal(o.trialityMatrices(e(0)).length, 192);
assert.equal(o.trialityMatricesI64(e(0)).length, 192);
assert.equal(o.trialityIdentityHolds(e(0), e(1), e(2)), true);
assert.equal(o.trialityIdentityHoldsI64(e(0), e(1), e(2)), true);

// Errors: a core error, a bad slot count, an integer above 2^53.
assert.throws(() => o.octonionUnit(1, 10000), AlgebrasError);
assert.throws(() => o.twoTermZeroDivisorCount(7), (x) => x instanceof AlgebrasError && x.input === 'levels');
assert.throws(() => o.call('rm_algebras_hurwitz_norm', [1, 2]), (x) => x.status === 100);
assert.throws(() => o.hurwitzNorm([2 ** 60, 0, 0, 0]), (x) => x.status === 100);
console.log('wasm octonion: all checks pass');
