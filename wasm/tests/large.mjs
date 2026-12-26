// Replays tests/fixtures/large.tsv (read in place) through the large-product calls of the module under
// Node, with exact equality (the values are whole numbers below 2^53), and tests invalid input.
// Node standard library only. Usage: node wasm/tests/large.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const m = await load(readFileSync(process.argv[2]));
const l = m.large;
assert.equal(m.largeNames.length, 8);
const nums = (s) => s.split(' ').map(Number);
const lines = readFileSync(new URL('../../tests/fixtures/large.tsv', import.meta.url), 'utf8')
  .split('\n').filter((x) => x !== '' && !x.startsWith('#'));
let rows = 0;
for (const line of lines.slice(1)) {
  const f = line.split('\t');
  const want = nums(f[6]);
  if (f[0] === 'large_work_len') {
    assert.equal(l.largeWorkLen(2 ** Number(f[1])), want[0], line);
    rows += 1;
    continue;
  }
  const g = nums(f[3]);
  const member = {
    mul_large: () => l.mulLarge(g, nums(f[4]), nums(f[5])),
    mul_large_fast: () => l.mulLargeFast(g, nums(f[4]), nums(f[5])),
    mul_large_direct: () => l.mulLargeDirect(g, nums(f[4]), nums(f[5])),
    conj_large: () => l.conjLarge(g, nums(f[4])),
    norm_large: () => l.normLarge(g, nums(f[4])),
    large_fast_multiplication_count: () => l.largeFastMultiplicationCount(g),
    large_multiplication_count: () => l.largeMultiplicationCount(g),
  }[f[0]];
  assert.ok(member, f[0]);
  const got = member();
  const plain = (Array.isArray(got) ? got : [got]).map((v) => v + 0); // -0 equals 0
  assert.deepEqual(plain, want, `${f[0]} ${f[1]} ${f[2]}`);
  rows += 1;
}
assert.equal(rows, 162);

// Invalid input: a gamma of 0 is an InvalidInput error that names `gammas`; an overflow is NoValue.
assert.throws(() => l.mulLarge([-1, 0], [1, 2, 3, 4], [1, 2, 3, 4]), (e) => e instanceof AlgebrasError);
assert.throws(() => l.mulLarge([-1], [1, 2, 3], [1, 2]), (e) => e instanceof AlgebrasError);
assert.throws(() => l.mulLarge([-1], [1e300, 1], [1e300, 1]), (e) => e instanceof AlgebrasError);
assert.equal(l.largeWorkLen(3), 0);
console.log(`large: ${rows} rows ok`);
