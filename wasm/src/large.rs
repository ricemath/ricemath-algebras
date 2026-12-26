//! Numbered calls for the products of elements with 2 to 4096 parts (module `large`). Same wire as
//! `docs/wasm.md`: every slot is an `f64`; a list has its length first. The calls of this group are
//! numbered apart from the calls 0 to 101 and the octonion group. Only `f64` is offered: a wire slot
//! is an `f64`, and the exact `i64` form of the core is not reachable from it without a loss.
use super::{Cursor, Fault, core_fault};
use core::ffi::CStr;
use ricemath_algebras::large;

/// Names in call order; the call number is the index.
pub const NAMES: [&CStr; 8] = [
    c"large_work_len",
    c"mul_large",
    c"mul_large_fast",
    c"mul_large_direct",
    c"conj_large",
    c"norm_large",
    c"large_fast_multiplication_count",
    c"large_multiplication_count",
];

/// Gammas from slots: -1 and +1 as is; any other value becomes 0, which the core rejects.
fn gammas(c: &mut Cursor<'_>) -> Result<Vec<i8>, Fault> {
    Ok(c.slice()?
        .iter()
        .map(|v| match *v {
            -1.0 => -1,
            1.0 => 1,
            _ => 0,
        })
        .collect())
}

fn count_slot(n: u64) -> Result<f64, Fault> {
    if n > (1_u64 << 53) {
        return Err(Fault::BadCall("count larger than 2^53"));
    }
    n.to_string()
        .parse::<f64>()
        .map_err(|_| Fault::BadCall("count"))
}

/// Runs one call of the group and returns the result slots.
pub(crate) fn dispatch(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let result = match function {
        0 => {
            let n = c.number()?;
            vec![count_slot(
                u64::try_from(large::large_work_len(n)).unwrap_or(0),
            )?]
        }
        1..=3 => {
            let g = gammas(c)?;
            let (a, b) = (c.slice()?, c.slice()?);
            let mut out = vec![0.0; a.len()];
            let mut work = vec![0.0; large::large_work_len(a.len())];
            match function {
                1 => large::mul_large(&g, a, b, &mut out, &mut work),
                2 => large::mul_large_fast(&g, a, b, &mut out, &mut work),
                _ => large::mul_large_direct(&g, a, b, &mut out),
            }
            .map_err(core_fault)?;
            out
        }
        4 => {
            let g = gammas(c)?;
            let a = c.slice()?;
            let mut out = vec![0.0; a.len()];
            large::conj_large(&g, a, &mut out).map_err(core_fault)?;
            out
        }
        5 => {
            let g = gammas(c)?;
            vec![large::norm_large(&g, c.slice()?).map_err(core_fault)?]
        }
        6 | 7 => {
            let g = gammas(c)?;
            let n = if function == 6 {
                large::large_fast_multiplication_count(&g)
            } else {
                large::large_multiplication_count(&g)
            }
            .map_err(core_fault)?;
            vec![count_slot(n)?]
        }
        _ => return Err(Fault::BadCall("unknown function")),
    };
    c.end()?;
    Ok(result)
}
