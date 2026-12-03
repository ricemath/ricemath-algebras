# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module, CD, division, dual (28 calls) | Implemented |
| 2: remaining 27 calls | Reserved |
| 3: JavaScript wrapper | Planned |
| 4: types and fixture replay gate | Planned |
| 5: wrapper guide and example | Planned |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-algebras-wasm`.
The module has no imports and uses no wasm-bindgen. All addresses are unsigned 32-bit byte offsets into exported `memory`.
Call `rm_algebras_wasm_args(count)`, refresh the memory view, fill its `count` f64 slots, then call `rm_algebras_wasm_call(function)`.
Read results only on success. Refresh views after calls because memory can grow. Copy results before the next allocation or call; error storage is valid until the next allocation or call. Names and version are static NUL-terminated strings.

| Export | Parameters | Return |
|---|---|---|
| `rm_algebras_wasm_args` | u32 count | u32 argument address; 0 if count exceeds 16777216 |
| `rm_algebras_wasm_call` | u32 function | i32 status |
| `rm_algebras_wasm_result_ptr` | none | u32 result address |
| `rm_algebras_wasm_result_len` | none | u32 f64 slot count |
| `rm_algebras_wasm_error_ptr` | none | u32 detail address |
| `rm_algebras_wasm_function_count` | none | u32 55, including reservations |
| `rm_algebras_wasm_function_name` | u32 function | u32 C export name address; 0 if unknown |
| `rm_algebras_wasm_status_name` | i32 status | u32 status kind name address |
| `rm_algebras_wasm_version` | none | u32 version string address |

Status is 0 on success, the unchanged [C error code](c-api.md#codes-and-caller-owned-details) on core failure, or 100 (`bad_call`) for malformed counts, integer slots, unknown or reserved calls, and lists above 16777216 slots. Every failed call clears the results. Argument allocation clears old results and details; an excessive count also clears arguments and sets detail code 100.
The detail record is the C library's `RmAlgebrasErrorDetail`: little-endian code i32 at byte 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field[32] at 48 and reason[128] at 80 (208 bytes, alignment 8). Text is NUL-terminated; success zeroes every field.

All call arguments/results occupy f64 slots. `sig` means `[gamma_count, gammas...]`; gammas are -1, 0 or 1 and count is at most six. `L(a)` means `[a.length, ...a]`; an unprefixed final slice consumes the rest. Each element has `2^gamma_count` coefficients. Dual `x` is two slots `[value, seeded_derivative]`. Indices and lengths use nonnegative integer-valued slots. Wider-than-53-bit integers in later calls use `f64::from_bits` transport, for a wrapper to expose as BigInt. Result records flatten fields in declaration order. The safe native entry point is `call(function, args, out)`; it uses the same format and clears `out` on failure.

| Number | C export name | Argument slots | Result slots |
|---|---|---|---|
| 0 | `rm_algebras_basis_product` | sig, i, j | sign, index |
| 1 | `rm_algebras_cd_mul` | sig, L(a), b | element |
| 2 | `rm_algebras_cd_conj` | sig, a | element |
| 3 | `rm_algebras_division_inverse` | sig, a | element |
| 4 | `rm_algebras_division_div_right` | sig, L(a), b | element |
| 5 | `rm_algebras_division_div_left` | sig, L(a), b | element |
| 6 | `rm_algebras_division_commutator` | sig, L(a), b | element |
| 7 | `rm_algebras_division_associator` | sig, L(a), L(b), c | element |
| 8 | `rm_algebras_division_moufang_left` | sig, L(a), L(b), c | element |
| 9 | `rm_algebras_division_moufang_right` | sig, L(a), L(b), c | element |
| 10 | `rm_algebras_division_moufang_middle` | sig, L(a), L(b), c | element |
| 11 | `rm_algebras_cd_norm` | sig, a | norm |
| 12 | `rm_algebras_dual_sin` | x | value, derivative |
| 13 | `rm_algebras_dual_cos` | x | value, derivative |
| 14 | `rm_algebras_dual_tan` | x | value, derivative |
| 15 | `rm_algebras_dual_sinh` | x | value, derivative |
| 16 | `rm_algebras_dual_cosh` | x | value, derivative |
| 17 | `rm_algebras_dual_tanh` | x | value, derivative |
| 18 | `rm_algebras_dual_atan` | x | value, derivative |
| 19 | `rm_algebras_dual_sqrt` | x | value, derivative |
| 20 | `rm_algebras_dual_powf` | x, p | value, derivative |
| 21 | `rm_algebras_dual_asin` | x | value, derivative |
| 22 | `rm_algebras_dual_acos` | x | value, derivative |
| 23 | `rm_algebras_dual_asinh` | x | value, derivative |
| 24 | `rm_algebras_dual_acosh` | x | value, derivative |
| 25 | `rm_algebras_dual_atanh` | x | value, derivative |
| 26 | `rm_algebras_dual_exp_m1` | x | value, derivative |
| 27 | `rm_algebras_dual_ln_1p` | x | value, derivative |
| 28 | `rm_algebras_exp` | reserved (status 100) | none |
| 29 | `rm_algebras_ln` | reserved (status 100) | none |
| 30 | `rm_algebras_powf` | reserved (status 100) | none |
| 31 | `rm_algebras_sin` | reserved (status 100) | none |
| 32 | `rm_algebras_cos` | reserved (status 100) | none |
| 33 | `rm_algebras_sinh` | reserved (status 100) | none |
| 34 | `rm_algebras_cosh` | reserved (status 100) | none |
| 35 | `rm_algebras_left_mul_matrix` | reserved (status 100) | none |
| 36 | `rm_algebras_right_mul_matrix` | reserved (status 100) | none |
| 37 | `rm_algebras_cross7` | reserved (status 100) | none |
| 38 | `rm_algebras_two_term_zero_divisors` | reserved (status 100) | none |
| 39 | `rm_algebras_is_zero_divisor_pair` | reserved (status 100) | none |
| 40 | `rm_algebras_is_commutative` | reserved (status 100) | none |
| 41 | `rm_algebras_is_associative` | reserved (status 100) | none |
| 42 | `rm_algebras_is_alternative` | reserved (status 100) | none |
| 43 | `rm_algebras_is_flexible` | reserved (status 100) | none |
| 44 | `rm_algebras_is_composition` | reserved (status 100) | none |
| 45 | `rm_algebras_split_polar` | reserved (status 100) | none |
| 46 | `rm_algebras_to_null_basis` | reserved (status 100) | none |
| 47 | `rm_algebras_from_null_basis` | reserved (status 100) | none |
| 48 | `rm_algebras_split_sqrt` | reserved (status 100) | none |
| 49 | `rm_algebras_split_sin` | reserved (status 100) | none |
| 50 | `rm_algebras_split_cos` | reserved (status 100) | none |
| 51 | `rm_algebras_split_quaternion_to_matrix` | reserved (status 100) | none |
| 52 | `rm_algebras_split_quaternion_from_matrix` | reserved (status 100) | none |
| 53 | `rm_algebras_split_from_polar` | reserved (status 100) | none |
| 54 | `rm_algebras_split_quaternion_kind` | reserved (status 100) | none |
