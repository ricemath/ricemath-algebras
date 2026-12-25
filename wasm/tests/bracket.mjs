// Replays the bracketed products and the guaranteed bounds through the module under Node: the
// hand-check table of docs/expressions-for-hand-check.tsv (every exact value must lie in the
// interval result), the walk over all bracketings, and the usual errors. Node standard library only.
// Usage: node wasm/tests/bracket.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { AlgebrasError, load } from '../js/algebras.js';

const m = await load(readFileSync(process.argv[2]));
const b = m.bracket;
const header = readFileSync(new URL('../../capi/include/ricemath_algebras_exact.h', import.meta.url), 'utf8');
assert.equal(m.bracketNames.length, 10);
for (const n of m.bracketNames) assert.ok(header.includes(`${n}(`), `${n} is not in the C header`);

const [MUL, ADD, SUB, NEG, CONJ, INV] = [-1, -2, -3, -4, -5, -6];

// Given the rows of the hand-check table, when each expression is evaluated on point intervals,
// then every exact value lies inside the result.
const parse = (text) => {
  let p = 0;
  const steps = [];
  const peek = () => text[p];
  const expr = () => {
    term();
    while (peek() === '+' || peek() === '-') {
      const k = text[p] === '+' ? ADD : SUB;
      p += 1;
      term();
      steps.push(k);
    }
  };
  const term = () => {
    atom();
    while (peek() === '*') { p += 1; atom(); steps.push(MUL); }
  };
  const atom = () => {
    if (peek() === '-') { p += 1; atom(); steps.push(NEG); }
    else if (peek() === '(') { p += 1; expr(); p += 1; }
    else if (text.startsWith('conj(', p) || text.startsWith('inv(', p)) {
      const k = text[p] === 'c' ? CONJ : INV;
      p = text.indexOf('(', p) + 1;
      expr();
      p += 1;
      steps.push(k);
    } else {
      p += 1;
      const q = p;
      while (/[0-9]/.test(peek() ?? '')) p += 1;
      steps.push(Number(text.slice(q, p)));
    }
  };
  expr();
  return steps;
};
const points = (field) => field.split(',').flatMap((v) => [Number(v), Number(v)]);
const OCT = [-1, -1, -1];
let rows = 0;
for (const line of readFileSync(new URL('../../docs/expressions-for-hand-check.tsv', import.meta.url), 'utf8').split('\n')) {
  if (line === '' || line.startsWith('#') || line.startsWith('id\t')) continue;
  const f = line.split('\t');
  const steps = parse(f[1]);
  assert.ok(b.checkExpression(3, steps) >= 1, f[0]);
  const inputs = [...points(f[2]), ...points(f[3]), ...points(f[4])];
  const got = b.evaluateInterval(OCT, steps, 3, inputs);
  f[5].split(',').forEach((v, i) => {
    assert.ok(got[2 * i] <= Number(v) && Number(v) <= got[2 * i + 1], `${f[0]} component ${i}`);
  });
  rows += 1;
}
assert.ok(rows >= 10);

// Given n from 1 to 8, when the words are walked from the right to the left bracketing, then there
// are Catalan(n - 1) of them, each one is valid, and the last one is the left bracketing.
const catalan = [1, 1, 2, 5, 14, 42, 132, 429];
for (let n = 1; n <= 8; n += 1) {
  let word = b.rightBracketing(n);
  assert.equal(b.bracketingCount(n), catalan[n - 1]);
  assert.equal(b.checkExpression(n, b.balancedBracketing(n)) >= 1, true);
  let seen = 1;
  for (;;) {
    const next = b.nextBracketing(word);
    if (!next.changed) break;
    word = [...next.word];
    seen += 1;
    assert.ok(b.checkExpression(n, word) >= 1);
  }
  assert.equal(seen, catalan[n - 1]);
  assert.deepEqual([...word], [...b.leftBracketing(n)]);
}

// Given octonion point intervals, the conjugate flips signs and the associator and all-orders
// bounds hold the point values.
const pt = (v) => v.flatMap((x) => [x, x]);
const pa = [1, 2, -1, 0, 3, 1, -2, 1];
const pb = [0, 1, 2, -1, 1, 1, 0, 2];
const pc = [2, -1, 1, 1, 0, -2, 1, 1];
const conj = b.conjInterval(OCT, pt(pa));
assert.deepEqual([conj[0], conj[2], conj[3]], [1, -2, -2]);
const asc = b.associatorInterval(OCT, pt(pa), pt(pb), pt(pc));
const left = b.evaluateInterval(OCT, [0, 1, MUL, 2, MUL], 3, [...pt(pa), ...pt(pb), ...pt(pc)]);
const right = b.evaluateInterval(OCT, [0, 1, 2, MUL, MUL], 3, [...pt(pa), ...pt(pb), ...pt(pc)]);
const all = b.productAllOrdersInterval(OCT, 3, [...pt(pa), ...pt(pb), ...pt(pc)]);
for (let i = 0; i < 8; i += 1) {
  const d = (left[2 * i] + left[2 * i + 1]) / 2 - (right[2 * i] + right[2 * i + 1]) / 2;
  assert.ok(asc[2 * i] <= d && d <= asc[2 * i + 1], `associator ${i}`);
  for (const v of [left, right]) assert.ok(all[2 * i] <= v[2 * i] && v[2 * i + 1] <= all[2 * i + 1]);
}

// Given invalid input, then the usual error comes back.
const throws = (fn, kind) => assert.throws(fn, (e) => e instanceof AlgebrasError && e.code === kind);
throws(() => b.leftBracketing(0), 'invalid_input');
throws(() => b.checkExpression(2, [0, MUL]), 'invalid_input');
throws(() => b.checkExpression(1, [0, 3, MUL]), 'invalid_input');
throws(() => b.nextBracketing([0, NEG, MUL]), 'invalid_input');
throws(() => b.conjInterval([-1], [1, 1]), 'bad_call'); // a wrong length is a bad wire call
throws(() => b.conjInterval([-1], [2, 1, 0, 0]), 'invalid_input'); // lo above hi
throws(() => b.productAllOrdersInterval([-1], 0, []), 'invalid_input');
throws(() => b.evaluateInterval([-1], [0, INV], 1, [-1, 1, 0, 0]), 'no_value');
assert.throws(() => b.bracketingCount(0), (e) => e instanceof AlgebrasError && e.code === 'bad_call');
console.log(`bracket: ${rows} table rows, all bracketings of 1 to 8 factors, errors`);
