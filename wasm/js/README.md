# @ricemath/algebras

WebAssembly build of `ricemath-algebras` (Cayley-Dickson, division, dual-number and Clifford
functions) with a small JavaScript wrapper for Node 22 and browsers. The package holds the
`algebras.wasm` module; the wrapper computes nothing, every number comes from the module.

## Install

```sh
npm install @ricemath/algebras
```

## Example (Node 22)

```js
import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load(); // loads algebras.wasm packaged with this module
console.log(m.version);
// Product of two real numbers (signature with no generators).
console.log(m.f64.cdMul([], [-5], [-2])); // [ 10 ]
try {
  m.f64.cdMul([], [1, 2, 3], [1]);
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.code, e.input);
}
```

`load(bytes)` still accepts the module bytes or a compiled `WebAssembly.Module`, for a module
served from another place. In a browser, `load()` fetches `algebras.wasm` next to `algebras.js`.

The module ABI, the status codes and the full function list are in
[docs/wasm.md](https://github.com/ricemath/ricemath-algebras-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
