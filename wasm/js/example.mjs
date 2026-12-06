// Example for docs/wasm.md: node wasm/js/example.mjs <path to the .wasm file>
import { readFile } from 'node:fs/promises';
import { load, AlgebrasError } from './algebras.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const quat = [-1, -1];

console.log('version', m.version);
console.log('basisProduct', JSON.stringify(f.basisProduct(quat, 1, 2)));
console.log('cdMul', JSON.stringify(f.cdMul(quat, [1, 2, 3, 4], [5, 6, 7, 8])));
console.log('cdNorm', f.cdNorm(quat, [1, 2, 3, 4]));
console.log('dualSin', JSON.stringify(f.dualSin([0.5, 1])));
console.log('isCommutative', f.isCommutative(quat), f.isCommutative([-1]));
try {
  f.divisionInverse(quat, [0, 0, 0, 0]);
} catch (e) {
  if (!(e instanceof AlgebrasError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
