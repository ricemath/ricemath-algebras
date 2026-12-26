//! Numbered calls for integral quaternions and octonions, zero divisors to dimension 64 and
//! octonion symmetries. Same wire as `docs/wasm.md`: every slot is an `f64`; an integer slot
//! holds an integer of at most 2^53 in size. A list of integers is exact, so an integer result
//! that is larger gives `BadCall`. The numbers are separate from the calls 0 to 54.
use super::{Cursor, Fault, MAX_VALUES};
use core::ffi::CStr;
use ricemath_algebras::exact::Fraction;
use ricemath_algebras::zero_divisors::Side;
use ricemath_algebras::{
    Error, Scalar, integral as ig, octonion_symmetry as sym, zero_divisors as zd,
};
use ricemath_algebras_capi as capi;

/// C export names in call order; the call number is the index.
#[rustfmt::skip]
pub const NAMES: [&CStr; 47] = [
    c"rm_algebras_is_hurwitz", c"rm_algebras_is_integral_octonion", c"rm_algebras_hurwitz_mul", c"rm_algebras_hurwitz_norm",
    c"rm_algebras_integral_octonion_mul", c"rm_algebras_octonion_norm", c"rm_algebras_hurwitz_count", c"rm_algebras_octonion_count",
    c"rm_algebras_hurwitz_for_each", c"rm_algebras_octonion_for_each", c"rm_algebras_hurwitz_unit", c"rm_algebras_octonion_unit",
    c"rm_algebras_hurwitz_nearest", c"rm_algebras_hurwitz_nearest_exact", c"rm_algebras_octonion_nearest", c"rm_algebras_octonion_nearest_exact",
    c"rm_algebras_hurwitz_div_rem_right", c"rm_algebras_hurwitz_div_rem_left", c"rm_algebras_octonion_div_rem_right", c"rm_algebras_octonion_div_rem_left",
    c"rm_algebras_zero_divisor_work_len", c"rm_algebras_is_zero_divisor_in", c"rm_algebras_is_zero_divisor_float_in", c"rm_algebras_annihilator_in",
    c"rm_algebras_annihilator_float_in", c"rm_algebras_two_term_zero_divisor_count", c"rm_algebras_two_term_zero_divisor_planes", c"rm_algebras_annihilator_angles",
    c"rm_algebras_zero_divisor_from_octonions",
    c"rm_algebras_derivation_matrix", c"rm_algebras_is_derivation", c"rm_algebras_is_automorphism", c"rm_algebras_derivation_basis",
    c"rm_algebras_automorphism_from_triple", c"rm_algebras_triality_matrices", c"rm_algebras_triality_identity_holds",
    c"rm_algebras_derivation_matrix_i64", c"rm_algebras_is_derivation_i64", c"rm_algebras_is_automorphism_i64", c"rm_algebras_derivation_basis_i64",
    c"rm_algebras_automorphism_from_triple_i64", c"rm_algebras_triality_matrices_i64", c"rm_algebras_triality_identity_holds_i64",
    c"rm_algebras_derivation_defect", c"rm_algebras_automorphism_defect", c"rm_algebras_automorphism_from_triple_float", c"rm_algebras_exp_derivation",
];

/// The largest integer that an `f64` holds exactly.
const EXACT: i64 = 1 << 53;

fn int(v: f64) -> Result<i64, Fault> {
    let n = v
        .to_string()
        .parse::<i64>()
        .map_err(|_| Fault::BadCall("integer slot"))?;
    if n.abs() > EXACT {
        return Err(Fault::BadCall("integer slot"));
    }
    Ok(n)
}

fn num(n: i64) -> Result<f64, Fault> {
    if n.abs() > EXACT {
        return Err(Fault::BadCall("integer result larger than 2^53"));
    }
    n.to_string()
        .parse::<f64>()
        .map_err(|_| Fault::BadCall("integer result"))
}

fn unum(n: usize) -> Result<f64, Fault> {
    num(i64::try_from(n).map_err(|_| Fault::BadCall("count too large"))?)
}

/// An element type of the wire: `f64` as is, `i64` as an exact integer.
trait Elem: Scalar + Copy + Default {
    fn read(v: f64) -> Result<Self, Fault>;
    fn write(self) -> Result<f64, Fault>;
}
impl Elem for f64 {
    fn read(v: f64) -> Result<Self, Fault> {
        Ok(v)
    }
    fn write(self) -> Result<f64, Fault> {
        Ok(self)
    }
}
impl Elem for i64 {
    fn read(v: f64) -> Result<Self, Fault> {
        int(v)
    }
    fn write(self) -> Result<f64, Fault> {
        num(self)
    }
}

fn list<T: Elem>(c: &mut Cursor<'_>, n: usize) -> Result<Vec<T>, Fault> {
    c.take(n)?.iter().map(|&v| T::read(v)).collect()
}

fn fixed<T: Elem, const N: usize>(c: &mut Cursor<'_>) -> Result<[T; N], Fault> {
    let mut a = [T::default(); N];
    for (slot, &v) in a.iter_mut().zip(c.take(N)?) {
        *slot = T::read(v)?;
    }
    Ok(a)
}

fn matrix<T: Elem>(c: &mut Cursor<'_>) -> Result<[[T; 8]; 8], Fault> {
    let mut m = [[T::default(); 8]; 8];
    for row in &mut m {
        *row = fixed::<T, 8>(c)?;
    }
    Ok(m)
}

fn triple<T: Elem>(c: &mut Cursor<'_>) -> Result<[[T; 8]; 3], Fault> {
    let mut t = [[T::default(); 8]; 3];
    for row in &mut t {
        *row = fixed::<T, 8>(c)?;
    }
    Ok(t)
}

fn out<T: Elem>(values: impl IntoIterator<Item = T>) -> Result<Vec<f64>, Fault> {
    values.into_iter().map(Elem::write).collect()
}

fn flag(b: bool) -> Vec<f64> {
    vec![f64::from(b)]
}

fn order(c: &mut Cursor<'_>) -> Result<usize, Fault> {
    c.number()
}

fn count(c: &mut Cursor<'_>) -> Result<u64, Fault> {
    u64::try_from(c.number()?).map_err(|_| Fault::BadCall("integer slot"))
}

fn side(c: &mut Cursor<'_>) -> Result<Side, Fault> {
    match c.number()? {
        0 => Ok(Side::Left),
        1 => Ok(Side::Right),
        _ => Err(Fault::BadCall("side is 0 or 1")),
    }
}

fn ratios<const N: usize>(c: &mut Cursor<'_>) -> Result<[Fraction; N], Fault> {
    let num = list::<i64>(c, N)?;
    let den = list::<i64>(c, N)?;
    let mut v = Vec::with_capacity(N);
    for (n, d) in num.iter().zip(&den) {
        v.push(
            ricemath_algebras::exact::fraction(i128::from(*n), i128::from(*d))
                .map_err(|e| fault(&e, &["num", "den"]))?,
        );
    }
    v.try_into()
        .map_err(|_| Fault::BadCall("wrong argument count"))
}

fn fault(e: &Error, names: &[&str]) -> Fault {
    let params: Vec<&[&str]> = names.iter().map(core::slice::from_ref).collect();
    Fault::Core(capi::fault_of(e, &params))
}

fn flat<T: Copy, const N: usize>(m: &[[T; N]]) -> Vec<T> {
    m.iter().flatten().copied().collect()
}

/// Runs call `function` (an index of `NAMES`).
///
/// # Errors
/// `BadCall` for malformed slots and `Core` for a core error.
#[rustfmt::skip]
pub(crate) fn dispatch(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let result = match function {
        0..=28 => integral(function, c)?,
        29..=35 => symmetry::<f64>(function - 29, c)?,
        36..=42 => symmetry::<i64>(function - 36, c)?,
        _ => defects(function, c)?,
    };
    c.end()?;
    Ok(result)
}

#[rustfmt::skip]
fn integral(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let e = |e: Error| fault(&e, &["order", "x"]);
    Ok(match function {
        0 => flag(ig::is_hurwitz(&fixed::<i64, 4>(c)?)),
        1 => { let o = order(c)?; flag(ig::is_integral_octonion(o, &fixed::<i64, 8>(c)?).map_err(e)?) }
        2 => { let (a, b) = (fixed::<i64, 4>(c)?, fixed::<i64, 4>(c)?); out(ig::hurwitz_mul(&a, &b).map_err(e)?)? }
        3 => out([ig::hurwitz_norm(&fixed::<i64, 4>(c)?).map_err(e)?])?,
        4 => { let o = order(c)?; let (a, b) = (fixed::<i64, 8>(c)?, fixed::<i64, 8>(c)?); out(ig::integral_octonion_mul(o, &a, &b).map_err(e)?)? }
        5 => { let o = order(c)?; out([ig::octonion_norm(o, &fixed::<i64, 8>(c)?).map_err(e)?])? }
        6 => vec![unum(usize::try_from(ig::hurwitz_count(count(c)?).map_err(e)?).map_err(|_| Fault::BadCall("count too large"))?)?],
        7 => vec![unum(usize::try_from(ig::octonion_count(count(c)?).map_err(e)?).map_err(|_| Fault::BadCall("count too large"))?)?],
        8 => {
            let n = count(c)?;
            let total = usize::try_from(ig::hurwitz_count(n).map_err(e)?).map_err(|_| Fault::BadCall("result list too long"))?;
            if total > MAX_VALUES / 4 { return Err(Fault::BadCall("result list too long")); }
            let mut all = Vec::new();
            ig::hurwitz_for_each(n, &mut |x| all.extend_from_slice(x)).map_err(e)?;
            out(all)?
        }
        9 => {
            let (o, n) = (order(c)?, count(c)?);
            let total = usize::try_from(ig::octonion_count(n).map_err(e)?).map_err(|_| Fault::BadCall("result list too long"))?;
            if total > MAX_VALUES / 8 { return Err(Fault::BadCall("result list too long")); }
            let mut all = Vec::new();
            ig::octonion_for_each(o, n, &mut |x| all.extend_from_slice(x)).map_err(e)?;
            out(all)?
        }
        10 => out(ig::hurwitz_unit(c.number()?).map_err(|e| fault(&e, &["index"]))?)?,
        11 => { let (o, i) = (order(c)?, c.number()?); out(ig::octonion_unit(o, i).map_err(|e| fault(&e, &["order", "index"]))?)? }
        12 => out(ig::hurwitz_nearest(&fixed::<f64, 4>(c)?).map_err(|e| fault(&e, &["p"]))?)?,
        13 => out(ig::hurwitz_nearest_exact(&ratios::<4>(c)?).map_err(|e| fault(&e, &["num", "den"]))?)?,
        14 => { let o = order(c)?; out(ig::octonion_nearest(o, &fixed::<f64, 8>(c)?).map_err(|e| fault(&e, &["order", "p"]))?)? }
        15 => { let o = order(c)?; out(ig::octonion_nearest_exact(o, &ratios::<8>(c)?).map_err(|e| fault(&e, &["order", "num", "den"]))?)? }
        16 | 17 => {
            let (a, b) = (fixed::<i64, 4>(c)?, fixed::<i64, 4>(c)?);
            let (q, r) = if function == 16 { ig::hurwitz_div_rem_right(&a, &b) } else { ig::hurwitz_div_rem_left(&a, &b) }.map_err(|e| fault(&e, &["a", "b"]))?;
            out(q.into_iter().chain(r))?
        }
        18 | 19 => {
            let o = order(c)?;
            let (a, b) = (fixed::<i64, 8>(c)?, fixed::<i64, 8>(c)?);
            let (q, r) = if function == 18 { ig::octonion_div_rem_right(o, &a, &b) } else { ig::octonion_div_rem_left(o, &a, &b) }.map_err(|e| fault(&e, &["order", "a", "b"]))?;
            out(q.into_iter().chain(r))?
        }
        20 => vec![unum(zd::zero_divisor_work_len(order(c)?))?],
        21..=24 => zero_divisor(function, c)?,
        25 => { let (e, p) = zd::two_term_zero_divisor_count(order(c)?).map_err(|e| fault(&e, &["levels"]))?; vec![unum(e)?, unum(p)?] }
        26 => {
            let levels = order(c)?;
            let (_, planes) = zd::two_term_zero_divisor_count(levels).map_err(|e| fault(&e, &["levels"]))?;
            let mut buffer = vec![[0_u8; 2]; planes];
            let total = zd::two_term_zero_divisor_planes(levels, &mut buffer).map_err(|e| fault(&e, &["levels"]))?;
            let mut v = vec![unum(total)?];
            for plane in buffer.iter().take(total) { for &x in plane { v.push(f64::from(x)); } }
            v
        }
        27 => {
            let (v, u) = (c.take(16)?.to_vec(), c.take(16)?.to_vec());
            let mut o = [0.0_f64; 4];
            zd::annihilator_angles(&v, &u, &mut o).map_err(|e| fault(&e, &["v", "u"]))?;
            o.to_vec()
        }
        _ => {
            let (a, b) = (c.take(7)?.to_vec(), c.take(7)?.to_vec());
            let mut o = [0.0_f64; 16];
            zd::zero_divisor_from_octonions(&a, &b, &mut o).map_err(|e| fault(&e, &["a", "b"]))?;
            o.to_vec()
        }
    })
}

/// Calls 21 to 24: the signature, the side, then the vector of `dim` values.
fn zero_divisor(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let names = ["sig", "side", "v"];
    let sig = c.signature()?;
    let side = side(c)?;
    let (levels, dim) = (sig.levels(), sig.dim());
    let work_len = zd::zero_divisor_work_len(levels);
    let e = |e: Error| fault(&e, &names);
    if function == 21 || function == 23 {
        let v = list::<i64>(c, dim)?;
        let mut work = vec![0_i64; work_len];
        if function == 21 {
            return Ok(flag(
                zd::is_zero_divisor_in(&sig, side, &v, &mut work).map_err(e)?,
            ));
        }
        let mut basis = vec![0_i64; dim * dim];
        let n = zd::annihilator_in(&sig, side, &v, &mut work, &mut basis).map_err(e)?;
        let mut v = vec![unum(n)?];
        v.extend(out(basis.into_iter().take(n * dim))?);
        return Ok(v);
    }
    let v = list::<f64>(c, dim)?;
    let mut work = vec![0.0_f64; work_len];
    if function == 22 {
        let code = match zd::is_zero_divisor_float_in(&sig, side, &v, &mut work).map_err(e)? {
            zd::ZeroDivisorTest::Yes => 1.0,
            zd::ZeroDivisorTest::No => 0.0,
            zd::ZeroDivisorTest::Unknown => 2.0,
        };
        return Ok(vec![code]);
    }
    let mut basis = vec![0.0_f64; dim * dim];
    let n = zd::annihilator_float_in(&sig, side, &v, &mut work, &mut basis).map_err(e)?;
    let mut v = vec![unum(n)?];
    v.extend(basis.into_iter().take(n * dim));
    Ok(v)
}

/// The seven calls of one element type, numbered 0 to 6.
fn symmetry<T: Elem>(k: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let e = |e: Error| fault(&e, &["a", "b"]);
    match k {
        0 => {
            let (a, b) = (fixed::<T, 8>(c)?, fixed::<T, 8>(c)?);
            out(flat(&sym::derivation_matrix(&a, &b).map_err(e)?))
        }
        1 => Ok(flag(sym::is_derivation(&matrix::<T>(c)?).map_err(e)?)),
        2 => Ok(flag(sym::is_automorphism(&matrix::<T>(c)?).map_err(e)?)),
        3 => out(sym::derivation_basis::<T>()
            .map_err(e)?
            .iter()
            .flat_map(|m| flat(m))),
        4 => out(flat(
            &sym::automorphism_from_triple(&triple::<T>(c)?).map_err(e)?,
        )),
        5 => out(sym::triality_matrices(&fixed::<T, 8>(c)?)
            .map_err(e)?
            .iter()
            .flat_map(|m| flat(m))),
        _ => {
            let (u, x, y) = (fixed::<T, 8>(c)?, fixed::<T, 8>(c)?, fixed::<T, 8>(c)?);
            Ok(flag(sym::triality_identity_holds(&u, &x, &y).map_err(e)?))
        }
    }
}

/// Calls 43 to 46: float defects, the float triple and the exponential of a derivation.
fn defects(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let e = |e: Error| fault(&e, &["m", "tol"]);
    match function {
        43 => Ok(vec![sym::derivation_defect(&matrix::<f64>(c)?).map_err(e)?]),
        44 => Ok(vec![
            sym::automorphism_defect(&matrix::<f64>(c)?).map_err(e)?,
        ]),
        45 => {
            let u = triple::<f64>(c)?;
            let tol = fixed::<f64, 1>(c)?;
            out(flat(
                &sym::automorphism_from_triple_float(&u, tol.first().copied().unwrap_or(0.0))
                    .map_err(e)?,
            ))
        }
        46 => {
            let (m, d) = sym::exp_derivation(&matrix::<f64>(c)?).map_err(e)?;
            let mut v = flat(&m);
            v.push(d);
            Ok(v)
        }
        _ => Err(Fault::BadCall("unknown function")),
    }
}
