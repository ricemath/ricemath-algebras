//! Numbered calls for the bracketed products and the guaranteed bounds. Same wire as
//! `docs/wasm.md`: every slot is an `f64`. A step of an expression is one slot with the code of the
//! C library: `k >= 0` is `Input(k)`, and -1 `Mul`, -2 `Add`, -3 `Sub`, -4 `Neg`, -5 `Conj`,
//! -6 `Inv`. An interval element is `2 * dim` slots (`lo`, `hi` of each coefficient). The numbers
//! are separate from the calls of the other two groups.
use super::{Cursor, Fault};
use core::ffi::CStr;
use ricemath_algebras::expression::{self, Step};
use ricemath_algebras::interval::{self, Interval};
use ricemath_algebras::{Error, Signature};
use ricemath_algebras_capi as capi;

/// C export names in call order; the call number is the index.
#[rustfmt::skip]
pub const NAMES: [&CStr; 10] = [
    c"rm_algebras_check_expression", c"rm_algebras_left_bracketing", c"rm_algebras_right_bracketing",
    c"rm_algebras_balanced_bracketing", c"rm_algebras_bracketing_count", c"rm_algebras_next_bracketing",
    c"rm_algebras_conj_interval", c"rm_algebras_associator_interval", c"rm_algebras_evaluate_interval",
    c"rm_algebras_product_all_orders_interval",
];

fn fault(e: &Error, name: &'static str) -> Fault {
    Fault::Core(capi::fault_of(e, &[&[name]]))
}

fn bad(reason: &'static str) -> Fault {
    Fault::BadCall(reason)
}

fn steps_of(slots: &[f64]) -> Result<Vec<Step>, Fault> {
    slots
        .iter()
        .map(|&v| {
            if v >= 0.0 {
                let k = v
                    .to_string()
                    .parse::<usize>()
                    .map_err(|_| bad("step code"))?;
                return Ok(Step::Input(k));
            }
            match v.to_string().as_str() {
                "-1" => Ok(Step::Mul),
                "-2" => Ok(Step::Add),
                "-3" => Ok(Step::Sub),
                "-4" => Ok(Step::Neg),
                "-5" => Ok(Step::Conj),
                "-6" => Ok(Step::Inv),
                _ => Err(bad("step code")),
            }
        })
        .collect()
}

fn code(s: Step) -> Result<f64, Fault> {
    Ok(match s {
        Step::Input(k) => k.to_string().parse::<f64>().map_err(|_| bad("step code"))?,
        Step::Mul => -1.0,
        Step::Add => -2.0,
        Step::Sub => -3.0,
        Step::Neg => -4.0,
        Step::Conj => -5.0,
        Step::Inv => -6.0,
    })
}

/// Reads `n` interval elements of `dim` coefficients each; a bad end gives the core error.
fn elements(
    c: &mut Cursor<'_>,
    n: usize,
    dim: usize,
    name: &'static str,
) -> Result<Vec<Interval<f64>>, Fault> {
    let want = n.checked_mul(2 * dim).ok_or(bad("too long"))?;
    c.take(want)?
        .chunks_exact(2)
        .map(|p| match p {
            [lo, hi] => Interval::new(*lo, *hi).map_err(|e| fault(&e, name)),
            _ => Err(bad("interval pair")),
        })
        .collect()
}

fn wire(v: &[Interval<f64>]) -> Vec<f64> {
    v.iter().flat_map(|i| [i.lo(), i.hi()]).collect()
}

fn zero() -> Interval<f64> {
    Interval::point(0.0)
}

fn bracketing(function: u32, n: usize) -> Result<Vec<f64>, Fault> {
    let len = n
        .checked_mul(2)
        .ok_or(bad("n too large"))?
        .saturating_sub(1)
        .max(1);
    if len > super::MAX_VALUES {
        return Err(bad("result list too long"));
    }
    let mut word = vec![Step::Mul; len];
    let used = match function {
        1 => expression::left_bracketing(n, &mut word),
        2 => expression::right_bracketing(n, &mut word),
        _ => expression::balanced_bracketing(n, &mut word),
    }
    .map_err(|e| {
        fault(
            &Error::InvalidInput {
                name: "n",
                reason: e.reason,
            },
            "n",
        )
    })?;
    word.iter().take(used).map(|&s| code(s)).collect()
}

pub(crate) fn dispatch(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    match function {
        0 => {
            let count = input.number()?;
            let steps = steps_of(input.slice()?)?;
            input.end()?;
            expression::check_expression(&steps, count)
                .map(|d| vec![f64::from(u32::try_from(d).unwrap_or(u32::MAX))])
                .map_err(|e| {
                    fault(
                        &Error::InvalidInput {
                            name: "steps",
                            reason: e.reason,
                        },
                        "steps",
                    )
                })
        }
        1..=3 => {
            let n = input.number()?;
            input.end()?;
            bracketing(function, n)
        }
        4 => {
            let n = input.number()?;
            input.end()?;
            match expression::bracketing_count(n) {
                Some(c) if c <= (1 << 53) => c
                    .to_string()
                    .parse::<f64>()
                    .map(|x| vec![x])
                    .map_err(|_| bad("count too large")),
                _ => Err(bad("count is 0 or larger than 2^53")),
            }
        }
        5 => {
            let mut word = steps_of(input.slice()?)?;
            input.end()?;
            let changed = expression::next_bracketing(&mut word).map_err(|e| {
                fault(
                    &Error::InvalidInput {
                        name: "word",
                        reason: e.reason,
                    },
                    "word",
                )
            })?;
            let mut out = vec![f64::from(changed)];
            for s in word {
                out.push(code(s)?);
            }
            Ok(out)
        }
        _ => intervals(function, input),
    }
}

fn intervals(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let sig: Signature = input.signature()?;
    let dim = sig.dim();
    let mut out = vec![zero(); dim];
    match function {
        6 => {
            let a = elements(input, 1, dim, "a")?;
            input.end()?;
            interval::conj_interval(&sig, &a, &mut out).map_err(|e| fault(&e, "a"))?;
        }
        7 => {
            let a = elements(input, 1, dim, "a")?;
            let b = elements(input, 1, dim, "b")?;
            let c = elements(input, 1, dim, "c")?;
            input.end()?;
            interval::associator_interval(&sig, &a, &b, &c, &mut out)
                .map_err(|e| fault(&e, "a"))?;
        }
        8 => {
            let steps = steps_of(input.slice()?)?;
            let count = input.number()?;
            let all = elements(input, count, dim, "inputs")?;
            input.end()?;
            let depth = expression::check_expression(&steps, count).map_err(|e| {
                fault(
                    &Error::InvalidInput {
                        name: "steps",
                        reason: e.reason,
                    },
                    "steps",
                )
            })?;
            let rows: Vec<&[Interval<f64>]> = all.chunks_exact(dim).collect();
            let mut stack = vec![zero(); depth * dim];
            interval::evaluate_interval(&sig, &steps, &rows, &mut stack, &mut out)
                .map_err(|e| fault(&e, "inputs"))?;
        }
        _ => {
            let count = input.number()?;
            if count == 0 {
                return Err(fault(
                    &Error::InvalidInput {
                        name: "factors",
                        reason: "at least one factor is needed",
                    },
                    "factors",
                ));
            }
            let all = elements(input, count, dim, "factors")?;
            input.end()?;
            let rows: Vec<&[Interval<f64>]> = all.chunks_exact(dim).collect();
            let mut work = vec![zero(); count * count * dim];
            interval::product_all_orders_interval(&sig, &rows, &mut work, &mut out)
                .map_err(|e| fault(&e, "factors"))?;
        }
    }
    Ok(wire(&out))
}
