//! Plain C ABI for numbered f64 calls. See `docs/wasm.md` for the wire format.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_algebras::{
    Signature, cd, division, dual, exp_log, matrix, properties, rotation, split_complex,
    split_quaternion,
};
use ricemath_algebras_capi as capi;
<<<<<<< HEAD
mod exact_division;
mod large;
mod octonion;
pub use exact_division::NAMES as DIVISION_NAMES;
=======
mod bracket;
mod large;
mod octonion;
pub use bracket::NAMES as BRACKET_NAMES;
>>>>>>> origin/dev-002
pub use large::NAMES as LARGE_NAMES;
pub use octonion::NAMES as OCTONION_NAMES;
const MAX_VALUES: usize = 16_777_216;
/// Malformed or unavailable numbered call.
pub const RM_ALGEBRAS_WASM_BAD_CALL: i32 = 100;
/// C export names in stable function-number order, for all implemented calls.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 109] = [
    c"rm_algebras_basis_product", c"rm_algebras_cd_mul", c"rm_algebras_cd_conj", c"rm_algebras_division_inverse", c"rm_algebras_division_div_right", c"rm_algebras_division_div_left", c"rm_algebras_division_commutator", c"rm_algebras_division_associator", c"rm_algebras_division_moufang_left", c"rm_algebras_division_moufang_right", c"rm_algebras_division_moufang_middle", c"rm_algebras_cd_norm", c"rm_algebras_dual_sin", c"rm_algebras_dual_cos",
    c"rm_algebras_dual_tan", c"rm_algebras_dual_sinh", c"rm_algebras_dual_cosh", c"rm_algebras_dual_tanh", c"rm_algebras_dual_atan", c"rm_algebras_dual_sqrt", c"rm_algebras_dual_powf", c"rm_algebras_dual_asin", c"rm_algebras_dual_acos", c"rm_algebras_dual_asinh", c"rm_algebras_dual_acosh", c"rm_algebras_dual_atanh", c"rm_algebras_dual_exp_m1", c"rm_algebras_dual_ln_1p",
    c"rm_algebras_exp", c"rm_algebras_ln", c"rm_algebras_powf", c"rm_algebras_sin", c"rm_algebras_cos", c"rm_algebras_sinh", c"rm_algebras_cosh", c"rm_algebras_left_mul_matrix", c"rm_algebras_right_mul_matrix", c"rm_algebras_cross7", c"rm_algebras_two_term_zero_divisors", c"rm_algebras_is_zero_divisor_pair", c"rm_algebras_is_commutative", c"rm_algebras_is_associative",
    c"rm_algebras_is_alternative", c"rm_algebras_is_flexible", c"rm_algebras_is_composition", c"rm_algebras_split_polar", c"rm_algebras_to_null_basis", c"rm_algebras_from_null_basis", c"rm_algebras_split_sqrt", c"rm_algebras_split_sin", c"rm_algebras_split_cos", c"rm_algebras_split_quaternion_to_matrix", c"rm_algebras_split_quaternion_from_matrix", c"rm_algebras_split_from_polar", c"rm_algebras_split_quaternion_kind",
    c"rm_algebras_is_hurwitz", c"rm_algebras_is_integral_octonion", c"rm_algebras_hurwitz_mul", c"rm_algebras_hurwitz_norm", c"rm_algebras_integral_octonion_mul", c"rm_algebras_octonion_norm", c"rm_algebras_hurwitz_count", c"rm_algebras_octonion_count", c"rm_algebras_hurwitz_for_each", c"rm_algebras_octonion_for_each", c"rm_algebras_hurwitz_unit", c"rm_algebras_octonion_unit", c"rm_algebras_hurwitz_nearest", c"rm_algebras_hurwitz_nearest_exact", c"rm_algebras_octonion_nearest", c"rm_algebras_octonion_nearest_exact", c"rm_algebras_hurwitz_div_rem_right", c"rm_algebras_hurwitz_div_rem_left", c"rm_algebras_octonion_div_rem_right", c"rm_algebras_octonion_div_rem_left", c"rm_algebras_zero_divisor_work_len", c"rm_algebras_is_zero_divisor_in", c"rm_algebras_is_zero_divisor_float_in", c"rm_algebras_annihilator_in", c"rm_algebras_annihilator_float_in", c"rm_algebras_two_term_zero_divisor_count", c"rm_algebras_two_term_zero_divisor_planes", c"rm_algebras_annihilator_angles", c"rm_algebras_zero_divisor_from_octonions", c"rm_algebras_derivation_matrix", c"rm_algebras_is_derivation", c"rm_algebras_is_automorphism", c"rm_algebras_derivation_basis", c"rm_algebras_automorphism_from_triple", c"rm_algebras_triality_matrices", c"rm_algebras_triality_identity_holds", c"rm_algebras_derivation_matrix_i64", c"rm_algebras_is_derivation_i64", c"rm_algebras_is_automorphism_i64", c"rm_algebras_derivation_basis_i64", c"rm_algebras_automorphism_from_triple_i64", c"rm_algebras_triality_matrices_i64", c"rm_algebras_triality_identity_holds_i64", c"rm_algebras_derivation_defect", c"rm_algebras_automorphism_defect", c"rm_algebras_automorphism_from_triple_float", c"rm_algebras_exp_derivation",
    c"rm_algebras_rotation_from_matrix", c"rm_algebras_to_axis_angle", c"rm_algebras_from_rotation_vector", c"rm_algebras_to_rotation_vector", c"rm_algebras_from_euler", c"rm_algebras_to_euler", c"rm_algebras_mean_rotation",
];
/// A malformed call or an unchanged C-library fault.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The wire arguments cannot describe this call.
    BadCall(&'static str),
    /// The core error with its C argument positions.
    Core(capi::Fault),
}
#[rustfmt::skip]
const PARAMS: &[&[&str]] = &[&["sig", "gammas"], &[], &["a", "x"], &[], &["b", "y"], &[], &["c", "z"]];
fn core_fault(e: ricemath_algebras::Error) -> Fault {
    Fault::Core(capi::fault_of(&e, PARAMS))
}
#[rustfmt::skip]
fn count(value: f64) -> Result<usize, Fault> {
    value.to_string().parse::<usize>().ok().ok_or(Fault::BadCall("invalid integer slot"))
}
struct Cursor<'a>(&'a [f64]);
#[rustfmt::skip]
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [f64], Fault> {
        let head = self.0.get(..n).ok_or(Fault::BadCall("wrong argument count"))?;
        self.0 = self.0.get(n..).ok_or(Fault::BadCall("wrong argument count"))?;
        Ok(head)
    }
    fn number(&mut self) -> Result<usize, Fault> { count(*self.take(1)?.first().ok_or(Fault::BadCall("missing integer"))?) }
    fn slice(&mut self) -> Result<&'a [f64], Fault> { let n = self.number()?; self.take(n) }
    fn rest(&mut self) -> &'a [f64] { core::mem::take(&mut self.0) }
    fn signature(&mut self) -> Result<Signature, Fault> {
        let values = self.slice()?;
        let mut gammas = Vec::with_capacity(values.len().min(7));
        for v in values.iter().take(7) {
            gammas.push(match *v { -1.0 => -1, 0.0 => 0, 1.0 => 1, _ => 2 });
        }
        Signature::new(&gammas).map_err(core_fault)
    }
}
/// Dispatches one call, replacing `out` on success and clearing it on every error.
///
/// # Errors
/// Returns `BadCall` for malformed wire arguments or unavailable functions, and `Core`
/// for the original core error translated through the C library.
#[rustfmt::skip]
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES { return Err(Fault::BadCall("argument list too long")); }
    let value = dispatch(function, &mut Cursor(args))?;
    *out = value;
    Ok(())
}
/// Dispatches one numbered call of the large-product group (`large::NAMES`).
///
/// # Errors
/// As [`call`].
pub fn call_large(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("argument list too long"));
    }
    *out = large::dispatch(function, &mut Cursor(args))?;
    Ok(())
}
/// Dispatches one numbered call of the integral, zero-divisor and symmetry group (`octonion::NAMES`).
///
/// # Errors
/// As [`call`].
pub fn call_octonion(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("argument list too long"));
    }
    if usize::try_from(function).map_or(true, |n| n >= octonion::NAMES.len()) {
        return Err(Fault::BadCall("unknown function"));
    }
    *out = octonion::dispatch(function, &mut Cursor(args))?;
    Ok(())
}
<<<<<<< HEAD
/// Dispatches one numbered call of the exact division and uncertain quotient group (`exact_division::NAMES`).
///
/// # Errors
/// As [`call`].
pub fn call_division(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
=======
/// Dispatches one numbered call of the bracketed products and guaranteed bounds (`bracket::NAMES`).
///
/// # Errors
/// As [`call`].
pub fn call_bracket(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
>>>>>>> origin/dev-002
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("argument list too long"));
    }
<<<<<<< HEAD
    if usize::try_from(function).map_or(true, |n| n >= exact_division::NAMES.len()) {
        return Err(Fault::BadCall("unknown function"));
    }
    *out = exact_division::dispatch(function, &mut Cursor(args))?;
=======
    if usize::try_from(function).map_or(true, |n| n >= bracket::NAMES.len()) {
        return Err(Fault::BadCall("unknown function"));
    }
    *out = bracket::dispatch(function, &mut Cursor(args))?;
>>>>>>> origin/dev-002
    Ok(())
}
#[rustfmt::skip]
fn dispatch(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    if function >= 109 { return Err(Fault::BadCall("unknown function")); }
    if function >= 102 { return dispatch_rotation(function,input); }
    if function >= 55 { return dispatch_part_three(function,input); }
    if function >= 28 { return dispatch_part_two(function,input); }
    if function >= 12 {
        let x: &[f64; 2] = input.take(2)?.try_into().map_err(|_| Fault::BadCall("dual length"))?;
        let result = match function {
            12 => dual::dual_sin(x),
            13 => dual::dual_cos(x),
            14 => dual::dual_tan(x),
            15 => dual::dual_sinh(x),
            16 => dual::dual_cosh(x),
            17 => dual::dual_tanh(x),
            18 => dual::dual_atan(x),
            19 => dual::dual_sqrt(x),
            20 => dual::dual_powf(x, *input.take(1)?.first().ok_or(Fault::BadCall("missing power"))?),
            21 => dual::dual_asin(x),
            22 => dual::dual_acos(x),
            23 => dual::dual_asinh(x),
            24 => dual::dual_acosh(x),
            25 => dual::dual_atanh(x),
            26 => dual::dual_exp_m1(x),
            27 => dual::dual_ln_1p(x),
            _ => return Err(Fault::BadCall("unknown dual function")),
        };
        if !input.0.is_empty() { return Err(Fault::BadCall("wrong argument count")); }
        return result.map(|v| v.to_vec()).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["x"], &[], &["p"]])));
    }
    let sig = input.signature()?;
    if function == 0 {
        let (i,j) = (input.number()?,input.number()?);
        if !input.0.is_empty() { return Err(Fault::BadCall("wrong argument count")); }
        let (sign,index) = cd::basis_product(&sig,i,j).map_err(|e| Fault::Core(capi::fault_of(&e,&[&["gammas"],&[],&["i"],&["j"]])))?;
        return Ok(vec![f64::from(sign),f64::from(u32::try_from(index).map_err(|_| Fault::BadCall("index too large"))?)]);
    }
    let a = if matches!(function,2|3|11) { input.rest() } else { input.slice()? };
    let b = if matches!(function,1|4..=6) { input.rest() } else if (7..=10).contains(&function) { input.slice()? } else { &[] };
    let c = input.rest();
    if a.len() != sig.dim() || (!matches!(function,2|3|11) && b.len() != sig.dim()) || ((7..=10).contains(&function) && c.len() != sig.dim()) { return Err(Fault::BadCall("wrong argument count")); }
    if function == 11 { return cd::norm(&sig,a).map(|v| vec![v]).map_err(core_fault); }
    let mut out = vec![0.0;sig.dim()];
    match function {
        1 => cd::mul(&sig,a,b,&mut out),
        2 => cd::conj(&sig,a,&mut out),
        3 => division::inverse(&sig,a,&mut out),
        4 => division::div_right(&sig,a,b,&mut out),
        5 => division::div_left(&sig,a,b,&mut out),
        6 => division::commutator(&sig,a,b,&mut out),
        7 => division::associator(&sig,a,b,c,&mut out),
        8 => division::moufang_left(&sig,a,b,c,&mut out),
        9 => division::moufang_right(&sig,a,b,c,&mut out),
        10 => division::moufang_middle(&sig,a,b,c,&mut out),
        _ => return Err(Fault::BadCall("unknown element function")),
    }.map_err(core_fault)?;
    Ok(out)
}
// Fixed-size wire values and all trailing slots are checked before the core call.
impl<'a> Cursor<'a> {
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Fault::BadCall("wrong argument count"))
        }
    }
    fn array<const N: usize>(&mut self) -> Result<&'a [f64; N], Fault> {
        self.take(N)?
            .try_into()
            .map_err(|_| Fault::BadCall("wrong argument count"))
    }
}
#[rustfmt::skip]
fn dispatch_part_two(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    if function == 37 {
        let u = input.array::<7>()?; let v = input.array::<7>()?; input.end()?;
        return matrix::cross7(u,v).map(|v| v.to_vec()).map_err(|e| Fault::Core(capi::fault_of(&e,&[&["u"],&["v"]])));
    }
    if function >= 45 {
        if function == 53 {
            let &[rho,phi] = input.array::<2>()?; input.end()?;
            return split_complex::split_from_polar(rho,phi).map(|v| v.to_vec()).map_err(|e| Fault::Core(capi::fault_of(&e,&[&["rho"],&["phi"]])));
        }
        if matches!(function,51|52|54) {
            let a = input.array::<4>()?; input.end()?;
            let result = match function {
                51 => split_quaternion::split_quaternion_to_matrix(a).map(|v| v.to_vec()),
                52 => split_quaternion::split_quaternion_from_matrix(a).map(|v| v.to_vec()),
                _ => split_quaternion::split_quaternion_kind(a).map(|v| vec![f64::from(v)]),
            };
            let field = if function == 52 { "m" } else { "q" };
            return result.map_err(|e| Fault::Core(capi::fault_of(&e,&[&[field]])));
        }
        let a = input.array::<2>()?; input.end()?;
        let result = match function {
            45 => split_complex::split_polar(a),
            46 => split_complex::to_null_basis(a),
            47 => split_complex::from_null_basis(a),
            48 => split_complex::split_sqrt(a),
            49 => split_complex::split_sin(a),
            50 => split_complex::split_cos(a),
            _ => return Err(Fault::BadCall("unknown split function")),
        };
        let field = if function == 47 { "p" } else { "z" };
        return result.map(|v| v.to_vec()).map_err(|e| Fault::Core(capi::fault_of(&e,&[&[field]])));
    }
    let sig = input.signature()?;
    if (40..=44).contains(&function) {
        input.end()?;
        let value = match function {
            40 => properties::is_commutative(&sig),
            41 => properties::is_associative(&sig),
            42 => properties::is_alternative(&sig),
            43 => properties::is_flexible(&sig),
            _ => properties::is_composition(&sig),
        };
        return Ok(vec![f64::from(value)]);
    }
    if function == 38 {
        let capacity = input.number()?; input.end()?;
        if capacity > (MAX_VALUES-1)/6 { return Err(Fault::BadCall("result list too long")); }
        let mut pairs = vec![[0;6];capacity];
        let total = matrix::two_term_zero_divisors(&sig,&mut pairs);
        let mut out = vec![f64::from(u32::try_from(total).map_err(|_| Fault::BadCall("count too large"))?)];
        out.extend(pairs.iter().take(total).flatten().map(|&v| f64::from(v)));
        return Ok(out);
    }
    let a = if matches!(function,30|39) { input.slice()? } else { input.take(sig.dim())? };
    if a.len() != sig.dim() { return Err(Fault::BadCall("wrong argument count")); }
    if function == 39 {
        let b = input.take(sig.dim())?; input.end()?;
        return matrix::is_zero_divisor_pair(&sig,a,b).map(|v| vec![f64::from(v)]).map_err(core_fault);
    }
    let power = if function == 30 { *input.array::<1>()?.first().ok_or(Fault::BadCall("missing power"))? } else { 0.0 };
    input.end()?;
    let mut out = vec![0.0; if matches!(function,35|36) { sig.dim()*sig.dim() } else { sig.dim() }];
    match function {
        28 => exp_log::exp(&sig,a,&mut out),
        29 => exp_log::ln(&sig,a,&mut out),
        30 => exp_log::powf(&sig,a,power,&mut out),
        31 => exp_log::sin(&sig,a,&mut out),
        32 => exp_log::cos(&sig,a,&mut out),
        33 => exp_log::sinh(&sig,a,&mut out),
        34 => exp_log::cosh(&sig,a,&mut out),
        35 => matrix::left_mul_matrix(&sig,a,&mut out),
        36 => matrix::right_mul_matrix(&sig,a,&mut out),
        _ => return Err(Fault::BadCall("unknown element function")),
    }.map_err(|e| Fault::Core(capi::fault_of(&e,&[&["sig","gammas"],&[],&["a"],&[],&["p"]])))?;
    Ok(out)
}
// Part three: integral octonions, zero divisors and octonion symmetries (numbers 55 to 101).
// Integers cross the wire as f64 and must be exact (at most 2^53 in size); the result of an
// integer function that is larger is a bad call, never a rounded value.
const EXACT_LIMIT: u64 = 1 << 53;
#[rustfmt::skip]
trait Wire: ricemath_algebras::Scalar + Default {
    fn from_wire(v: f64) -> Result<Self, Fault>;
    fn to_wire(self) -> Result<f64, Fault>;
}
#[rustfmt::skip]
impl Wire for f64 {
    fn from_wire(v: f64) -> Result<Self, Fault> { Ok(v) }
    fn to_wire(self) -> Result<f64, Fault> { Ok(self) }
}
#[rustfmt::skip]
impl Wire for i64 {
    fn from_wire(v: f64) -> Result<Self, Fault> { int(v) }
    fn to_wire(self) -> Result<f64, Fault> { exact(self) }
}
#[rustfmt::skip]
fn int(v: f64) -> Result<i64, Fault> {
    let n = v.to_string().parse::<i64>().map_err(|_| Fault::BadCall("invalid integer slot"))?;
    if n.unsigned_abs() > EXACT_LIMIT { return Err(Fault::BadCall("integer beyond 2^53")); }
    Ok(n)
}
#[rustfmt::skip]
fn exact(n: i64) -> Result<f64, Fault> {
    if n.unsigned_abs() > EXACT_LIMIT { return Err(Fault::BadCall("result beyond 2^53")); }
    n.to_string().parse::<f64>().map_err(|_| Fault::BadCall("result beyond 2^53"))
}
#[rustfmt::skip]
fn ints<const N: usize>(input: &mut Cursor<'_>) -> Result<[i64; N], Fault> {
    let mut out = [0_i64; N];
    for (slot,v) in out.iter_mut().zip(input.take(N)?) { *slot = int(*v)?; }
    Ok(out)
}
#[rustfmt::skip]
fn vals<T: Wire, const N: usize>(input: &mut Cursor<'_>) -> Result<[T; N], Fault> {
    let mut out = [T::default(); N];
    for (slot,v) in out.iter_mut().zip(input.take(N)?) { *slot = T::from_wire(*v)?; }
    Ok(out)
}
#[rustfmt::skip]
fn ratios<const N: usize>(input: &mut Cursor<'_>) -> Result<[ricemath_algebras::Ratio; N], Fault> {
    let num = ints::<N>(input)?; let den = ints::<N>(input)?;
    let mut out = [ricemath_algebras::Ratio::new(0,1).map_err(core_fault)?; N];
    for ((slot,n),d) in out.iter_mut().zip(num).zip(den) { *slot = ricemath_algebras::Ratio::new(i128::from(n),i128::from(d)).map_err(core_fault)?; }
    Ok(out)
}
#[rustfmt::skip]
fn wire_ints(values: &[i64]) -> Result<Vec<f64>, Fault> { values.iter().map(|&n| exact(n)).collect() }
#[rustfmt::skip]
fn wire_all<T: Wire>(values: impl IntoIterator<Item = T>) -> Result<Vec<f64>, Fault> { values.into_iter().map(Wire::to_wire).collect() }
#[rustfmt::skip]
fn flat<T: Wire, I: IntoIterator<Item = [T; 8]>>(rows: I) -> Result<Vec<f64>, Fault> { wire_all(rows.into_iter().flatten()) }
#[rustfmt::skip]
fn side(code: f64) -> Result<ricemath_algebras::zero_divisors::Side, Fault> {
    match code.to_string().as_str() { "0" => Ok(ricemath_algebras::zero_divisors::Side::Left), "1" => Ok(ricemath_algebras::zero_divisors::Side::Right), _ => Err(Fault::BadCall("side must be 0 or 1")) }
}
#[rustfmt::skip]
fn order(input: &mut Cursor<'_>) -> Result<usize, Fault> { input.number() }
#[rustfmt::skip]
fn symmetry<T: Wire>(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    use ricemath_algebras::octonion_symmetry as o;
    let m = |input: &mut Cursor<'_>| -> Result<o::Matrix8<T>, Fault> {
        let v = vals::<T,64>(input)?; let mut m = [[T::default(); 8]; 8];
        for (row,chunk) in m.iter_mut().zip(v.chunks_exact(8)) { row.copy_from_slice(chunk); }
        Ok(m)
    };
    let matrix_out = |m: o::Matrix8<T>| flat(m);
    let result = match function {
        0 => { let a = vals::<T,8>(input)?; let b = vals::<T,8>(input)?; input.end()?; o::derivation_matrix(&a,&b).map_err(core_fault).and_then(matrix_out)? }
        1 => { let d = m(input)?; input.end()?; vec![f64::from(o::is_derivation(&d).map_err(core_fault)?)] }
        2 => { let d = m(input)?; input.end()?; vec![f64::from(o::is_automorphism(&d).map_err(core_fault)?)] }
        3 => { input.end()?; flat(o::derivation_basis::<T>().map_err(core_fault)?.into_iter().flatten())? }
        4 => { let u = vals::<T,24>(input)?; input.end()?; let t = triple(&u); o::automorphism_from_triple(&t).map_err(core_fault).and_then(matrix_out)? }
        5 => { let u = vals::<T,8>(input)?; input.end()?; flat(o::triality_matrices(&u).map_err(core_fault)?.into_iter().flatten())? }
        _ => { let u = vals::<T,8>(input)?; let x = vals::<T,8>(input)?; let y = vals::<T,8>(input)?; input.end()?; vec![f64::from(o::triality_identity_holds(&u,&x,&y).map_err(core_fault)?)] }
    };
    Ok(result)
}
#[rustfmt::skip]
fn triple<T: Copy + Default>(u: &[T; 24]) -> [[T; 8]; 3] {
    let mut t = [[T::default(); 8]; 3];
    for (row,chunk) in t.iter_mut().zip(u.chunks_exact(8)) { row.copy_from_slice(chunk); }
    t
}
// Rotation conversions (numbers 102 to 108). Quaternions are w, x, y, z; a matrix has 9 values by row;
// the Euler order is the index 0 to 11 of the enum (xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz).
#[rustfmt::skip]
fn euler_order(index: usize) -> Result<rotation::EulerOrder, ricemath_algebras::Error> {
    use rotation::EulerOrder as E;
    [E::Xyz,E::Xzy,E::Yxz,E::Yzx,E::Zxy,E::Zyx,E::Xyx,E::Xzx,E::Yxy,E::Yzy,E::Zxz,E::Zyz].get(index).copied()
        .ok_or(ricemath_algebras::Error::InvalidInput { name: "order", reason: "must be 0 to 11" })
}
#[rustfmt::skip]
fn dispatch_rotation(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let fail = |e: ricemath_algebras::Error, params: &[&[&str]]| Fault::Core(capi::fault_of(&e,params));
    match function {
        102 => { let m = input.array::<9>()?; input.end()?; rotation::rotation_from_matrix(m).map(|v| v.to_vec()).map_err(|e| fail(e,&[&["matrix"]])) }
        103 => { let q = input.array::<4>()?; input.end()?; rotation::to_axis_angle(q).map(|(a,t)| vec![a[0],a[1],a[2],t]).map_err(|e| fail(e,&[&["q"]])) }
        104 => { let v = input.array::<3>()?; input.end()?; rotation::from_rotation_vector(v).map(|v| v.to_vec()).map_err(|e| fail(e,&[&["vector"]])) }
        105 => { let q = input.array::<4>()?; input.end()?; rotation::to_rotation_vector(q).map(|v| v.to_vec()).map_err(|e| fail(e,&[&["q"]])) }
        106 => {
            let a = input.array::<3>()?; let n = input.number()?; input.end()?;
            let p: &[&[&str]] = &[&["angles"],&["order"]];
            euler_order(n).and_then(|o| rotation::from_euler(a,o)).map(|v| v.to_vec()).map_err(|e| fail(e,p))
        }
        107 => {
            let q = input.array::<4>()?; let n = input.number()?; input.end()?;
            let p: &[&[&str]] = &[&["q"],&["order"]];
            euler_order(n).and_then(|o| rotation::to_euler(q,o)).map(|(a,g)| vec![a[0],a[1],a[2],f64::from(g)]).map_err(|e| fail(e,p))
        }
        _ => {
            let q = input.slice()?; let w = input.rest();
            if q.len() % 4 != 0 { return Err(Fault::BadCall("quaternion list is not a multiple of 4")); }
            let list: Vec<[f64; 4]> = q.chunks_exact(4).filter_map(|c| <[f64; 4]>::try_from(c).ok()).collect();
            rotation::mean_rotation(&list,w).map(|v| v.to_vec()).map_err(|e| fail(e,&[&["quaternions"],&["weights"]]))
        }
    }
}
#[rustfmt::skip]
fn dispatch_part_three(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    use ricemath_algebras::{integral as g, zero_divisors as z};
    let flag = |v: bool| vec![f64::from(v)];
    match function {
        55 => { let x = ints::<4>(input)?; input.end()?; Ok(flag(g::is_hurwitz(&x))) }
        56 => { let n = order(input)?; let x = ints::<8>(input)?; input.end()?; g::is_integral_octonion(n,&x).map(flag).map_err(core_fault) }
        57 => { let a = ints::<4>(input)?; let b = ints::<4>(input)?; input.end()?; wire_ints(&g::hurwitz_mul(&a,&b).map_err(core_fault)?) }
        58 => { let a = ints::<4>(input)?; input.end()?; Ok(vec![exact(g::hurwitz_norm(&a).map_err(core_fault)?)?]) }
        59 => { let n = order(input)?; let a = ints::<8>(input)?; let b = ints::<8>(input)?; input.end()?; wire_ints(&g::integral_octonion_mul(n,&a,&b).map_err(core_fault)?) }
        60 => { let n = order(input)?; let a = ints::<8>(input)?; input.end()?; Ok(vec![exact(g::octonion_norm(n,&a).map_err(core_fault)?)?]) }
        61 | 62 => {
            let n = u64::try_from(int(*input.take(1)?.first().ok_or(Fault::BadCall("missing integer"))?)?).map_err(|_| Fault::BadCall("negative count"))?; input.end()?;
            let c = if function == 61 { g::hurwitz_count(n) } else { g::octonion_count(n) }.map_err(core_fault)?;
            Ok(vec![exact(i64::try_from(c).map_err(|_| Fault::BadCall("result beyond 2^53"))?)?])
        }
        63 | 64 => {
            let n_order = if function == 64 { order(input)? } else { 0 };
            let n = u64::try_from(int(*input.take(1)?.first().ok_or(Fault::BadCall("missing integer"))?)?).map_err(|_| Fault::BadCall("negative count"))?; input.end()?;
            let mut out = Vec::new(); let mut fault = None;
            let mut push = |e: &[i64]| { if out.len() + e.len() > MAX_VALUES { fault = Some(Fault::BadCall("result list too long")); } else { out.extend(e.iter().copied()); } };
            if function == 63 { g::hurwitz_for_each(n,&mut |e| push(e)) } else { g::octonion_for_each(n_order,n,&mut |e| push(e)) }.map_err(core_fault)?;
            if let Some(f) = fault { return Err(f); }
            wire_ints(&out)
        }
        65 => { let i = input.number()?; input.end()?; wire_ints(&g::hurwitz_unit(i).map_err(core_fault)?) }
        66 => { let n = order(input)?; let i = input.number()?; input.end()?; wire_ints(&g::octonion_unit(n,i).map_err(core_fault)?) }
        67 => { let p = input.array::<4>()?; input.end()?; wire_ints(&g::hurwitz_nearest(p).map_err(core_fault)?) }
        68 => { let p = ratios::<4>(input)?; input.end()?; wire_ints(&g::hurwitz_nearest_exact(&p).map_err(core_fault)?) }
        69 => { let n = order(input)?; let p = input.array::<8>()?; input.end()?; wire_ints(&g::octonion_nearest(n,p).map_err(core_fault)?) }
        70 => { let n = order(input)?; let p = ratios::<8>(input)?; input.end()?; wire_ints(&g::octonion_nearest_exact(n,&p).map_err(core_fault)?) }
        71 | 72 => {
            let a = ints::<4>(input)?; let b = ints::<4>(input)?; input.end()?;
            let (q,r) = if function == 71 { g::hurwitz_div_rem_right(&a,&b) } else { g::hurwitz_div_rem_left(&a,&b) }.map_err(core_fault)?;
            wire_ints(&[q.as_slice(),r.as_slice()].concat())
        }
        73 | 74 => {
            let n = order(input)?; let a = ints::<8>(input)?; let b = ints::<8>(input)?; input.end()?;
            let (q,r) = if function == 73 { g::octonion_div_rem_right(n,&a,&b) } else { g::octonion_div_rem_left(n,&a,&b) }.map_err(core_fault)?;
            wire_ints(&[q.as_slice(),r.as_slice()].concat())
        }
        75 => { let n = input.number()?; input.end()?; Ok(vec![f64::from(u32::try_from(z::zero_divisor_work_len(n.min(8))).map_err(|_| Fault::BadCall("count too large"))?)]) }
        76..=79 => {
            let sig = input.signature()?; let side = side(*input.take(1)?.first().ok_or(Fault::BadCall("missing side"))?)?;
            let v = input.take(sig.dim())?; input.end()?; let work_len = sig.dim()*sig.dim();
            match function {
                76 => { let v: Vec<i64> = v.iter().map(|&x| int(x)).collect::<Result<_,_>>()?; let mut w = vec![0_i64; work_len]; z::is_zero_divisor_in(&sig,side,&v,&mut w).map(flag).map_err(core_fault) }
                77 => { let mut w = vec![0.0; work_len]; z::is_zero_divisor_float_in(&sig,side,v,&mut w).map(|r| vec![match r { z::ZeroDivisorTest::Yes => 1.0, z::ZeroDivisorTest::No => 0.0, z::ZeroDivisorTest::Unknown => 2.0 }]).map_err(core_fault) }
                78 => {
                    let v: Vec<i64> = v.iter().map(|&x| int(x)).collect::<Result<_,_>>()?; let mut w = vec![0_i64; work_len]; let mut out = vec![0_i64; work_len];
                    let n = z::annihilator_in(&sig,side,&v,&mut w,&mut out).map_err(core_fault)?;
                    let mut r = vec![f64::from(u32::try_from(n).map_err(|_| Fault::BadCall("count too large"))?)];
                    r.extend(wire_ints(out.get(..n*sig.dim()).ok_or(Fault::BadCall("count too large"))?)?); Ok(r)
                }
                _ => {
                    let mut w = vec![0.0; work_len]; let mut out = vec![0.0; work_len];
                    let n = z::annihilator_float_in(&sig,side,v,&mut w,&mut out).map_err(core_fault)?;
                    let mut r = vec![f64::from(u32::try_from(n).map_err(|_| Fault::BadCall("count too large"))?)];
                    r.extend_from_slice(out.get(..n*sig.dim()).ok_or(Fault::BadCall("count too large"))?); Ok(r)
                }
            }
        }
        80 => { let n = input.number()?; input.end()?; let (e,p) = z::two_term_zero_divisor_count(n).map_err(core_fault)?; Ok(vec![f64::from(u32::try_from(e).map_err(|_| Fault::BadCall("count too large"))?), f64::from(u32::try_from(p).map_err(|_| Fault::BadCall("count too large"))?)]) }
        81 => {
            let n = input.number()?; input.end()?; let (_,p) = z::two_term_zero_divisor_count(n).map_err(core_fault)?;
            let mut planes = vec![[0_u8; 2]; p]; let count = z::two_term_zero_divisor_planes(n,&mut planes).map_err(core_fault)?;
            let mut r = vec![f64::from(u32::try_from(count).map_err(|_| Fault::BadCall("count too large"))?)];
            r.extend(planes.iter().take(count).flatten().map(|&v| f64::from(v))); Ok(r)
        }
        82 => { let v = input.array::<16>()?; let u = input.array::<16>()?; input.end()?; let mut out = [0.0; 4]; z::annihilator_angles(v,u,&mut out).map_err(core_fault)?; Ok(out.to_vec()) }
        83 => { let a = input.array::<7>()?; let b = input.array::<7>()?; input.end()?; let mut out = [0.0; 16]; z::zero_divisor_from_octonions(a,b,&mut out).map_err(core_fault)?; Ok(out.to_vec()) }
        84..=90 => symmetry::<f64>(function-84,input),
        91..=97 => symmetry::<i64>(function-91,input),
        _ => float_symmetry(function,input),
    }
}
#[rustfmt::skip]
fn float_symmetry(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    use ricemath_algebras::octonion_symmetry as o;
    if function == 100 {
        let u = vals::<f64,24>(input)?; let tol = *input.take(1)?.first().ok_or(Fault::BadCall("missing tolerance"))?; input.end()?;
        return o::automorphism_from_triple_float(&triple(&u),tol).map_err(core_fault).and_then(flat);
    }
    let v = vals::<f64,64>(input)?; input.end()?; let mut d = [[0.0; 8]; 8];
    for (row,chunk) in d.iter_mut().zip(v.chunks_exact(8)) { row.copy_from_slice(chunk); }
    match function {
        98 => o::derivation_defect(&d).map(|r| vec![r]).map_err(core_fault),
        99 => o::automorphism_defect(&d).map(|r| vec![r]).map_err(core_fault),
        _ => { let (m,defect) = o::exp_derivation(&d).map_err(core_fault)?; let mut r = flat(m)?; r.push(defect); Ok(r) }
    }
}
#[rustfmt::skip]
fn zero_detail() -> capi::RmAlgebrasErrorDetail {
    capi::RmAlgebrasErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0;32], reason: [0;128] }
}
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: capi::RmAlgebrasErrorDetail }
#[rustfmt::skip]
impl Default for State {
    fn default() -> Self { Self { args: Vec::new(), out: Vec::new(), detail: zero_detail() } }
}
#[rustfmt::skip]
impl State {
    fn run(&mut self, function: u32) -> i32 {
        let result = call(function, &self.args, &mut self.out);
        self.settle(result)
    }
    fn run_large(&mut self, function: u32) -> i32 {
        let result = call_large(function, &self.args, &mut self.out);
        self.settle(result)
    }
    fn run_octonion(&mut self, function: u32) -> i32 {
        let result = call_octonion(function, &self.args, &mut self.out);
        self.settle(result)
    }
<<<<<<< HEAD
    fn run_division(&mut self, function: u32) -> i32 {
        let result = call_division(function, &self.args, &mut self.out);
=======
    fn run_bracket(&mut self, function: u32) -> i32 {
        let result = call_bracket(function, &self.args, &mut self.out);
>>>>>>> origin/dev-002
        self.settle(result)
    }
    fn settle(&mut self, result: Result<(), Fault>) -> i32 {
        self.detail = match result {
            Ok(()) => zero_detail(),
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => {
                let mut d = zero_detail(); d.code = RM_ALGEBRAS_WASM_BAD_CALL;
                for (slot,byte) in d.reason.iter_mut().take(127).zip(reason.bytes()) { *slot = core::ffi::c_char::from_ne_bytes([byte]); }
                d
            }
        };
        self.detail.code
    }
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}
/// Allocates zeroed argument slots; returns their address, or zero for an excessive count.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_algebras_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut(); s.out.clear(); s.detail = zero_detail(); s.args.clear();
        let Ok(n) = usize::try_from(count) else { return 0; };
        if n > MAX_VALUES { s.detail.code = RM_ALGEBRAS_WASM_BAD_CALL; return 0; }
        s.args.resize(n,0.0); address(s.args.as_ptr())
    })
}
/// Runs the prepared call and returns zero, a C error code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_call(function: u32) -> i32 {
    STATE.with(|s| s.borrow_mut().run(function))
}
/// Runs the prepared call of the large-product group; returns zero, a C error code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_large_call(function: u32) -> i32 {
    STATE.with(|s| s.borrow_mut().run_large(function))
}
/// Address of the NUL-terminated name of a call of the large-product group, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_large_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| large::NAMES.get(n))
        .map_or(0, |s| address(s.as_ptr()))
}
/// Runs the prepared call of the integral, zero-divisor and symmetry group; returns zero, a C error code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_octonion_call(function: u32) -> i32 {
    STATE.with(|s| s.borrow_mut().run_octonion(function))
}
/// Address of the NUL-terminated C export name of a call of that group, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_octonion_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| octonion::NAMES.get(n))
        .map_or(0, |s| address(s.as_ptr()))
}
<<<<<<< HEAD
/// Runs the prepared call of the exact division group; returns zero, a C error code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_division_call(function: u32) -> i32 {
    STATE.with(|s| s.borrow_mut().run_division(function))
}
/// Address of the NUL-terminated C export name of a call of the exact division group, or zero.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_division_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| exact_division::NAMES.get(n))
=======
/// Runs the prepared call of the bracket and interval group; returns zero, a C error code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_bracket_call(function: u32) -> i32 {
    STATE.with(|s| s.borrow_mut().run_bracket(function))
}
/// Address of the NUL-terminated C export name of a call of that group, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_wasm_bracket_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| bracket::NAMES.get(n))
>>>>>>> origin/dev-002
        .map_or(0, |s| address(s.as_ptr()))
}
macro_rules! access {
    ($name:ident,$doc:literal,$body:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> u32 {
            STATE.with(|s| $body(&s.borrow()))
        }
    };
}
#[rustfmt::skip]
access!(rm_algebras_wasm_result_ptr,"Address of the result slots.",|s: &State| address(s.out.as_ptr()));
#[rustfmt::skip]
access!(rm_algebras_wasm_result_len,"Number of result slots.",|s: &State| u32::try_from(s.out.len()).unwrap_or(0));
#[rustfmt::skip]
access!(rm_algebras_wasm_error_ptr,"Address of the C-layout error detail.",|s: &State| address(core::ptr::from_ref(&s.detail)));
#[rustfmt::skip]
access!(rm_algebras_wasm_function_count,"Number of names, for all implemented calls.",|_: &State| 109);
/// Address of the NUL-terminated C export name, or zero for an unknown number.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_algebras_wasm_function_name(function: u32) -> u32 { usize::try_from(function) .ok() .and_then(|n| FUNCTION_NAMES.get(n)) .map_or(0, |s| address(s.as_ptr())) }
/// Address of the NUL-terminated status kind name.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_algebras_wasm_status_name(status: i32) -> u32 { if status == RM_ALGEBRAS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_algebras_error_kind_name(status)) } }
#[rustfmt::skip]
access!(rm_algebras_wasm_large_count,"Number of calls of the large-product group.",|_: &State| 8);
#[rustfmt::skip]
access!(rm_algebras_wasm_octonion_count,"Number of calls of the integral, zero-divisor and symmetry group.",|_: &State| 47);
#[rustfmt::skip]
<<<<<<< HEAD
access!(rm_algebras_wasm_division_count,"Number of calls of the exact division group.",|_: &State| 9);
=======
access!(rm_algebras_wasm_bracket_count,"Number of calls of the bracket and interval group.",|_: &State| 10);
>>>>>>> origin/dev-002
#[rustfmt::skip]
access!(rm_algebras_wasm_version,"Address of the NUL-terminated package version.",|_: &State| address(capi::rm_algebras_version()));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    type ElementFn = fn(&Signature,&[f64],&mut [f64])->Result<(),ricemath_algebras::Error>;
    type PropertyFn = fn(&Signature)->bool;
    type PairFn = fn(&[f64;2])->Result<[f64;2],ricemath_algebras::Error>;
    fn check(id: u32, args: &[f64], want: &[f64]) {
        let mut out = vec![99.0]; assert!(call(id, args, &mut out).is_ok());
        assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    }
    #[test]
    fn given_valid_calls_when_dispatched_then_core_bits() {
        let s = Signature::SEDENION;
        let a: [f64;16] = core::array::from_fn(|i| f64::from(u32::try_from(i+1).unwrap()) / 8.0);
        let b = a.map(|x| x + 0.25); let c = a.map(|x| 1.0 - x); let sig = [4.0,-1.0,-1.0,-1.0,-1.0];
        let (sign,index) = cd::basis_product(&s,1,1).unwrap(); check(0, &[sig.as_slice(), &[1.0,1.0]].concat(), &[f64::from(sign), f64::from(u32::try_from(index).unwrap())]);
        let mut out = [0.0;16]; cd::mul(&s, &a, &b, &mut out).unwrap(); check(1, &[sig.as_slice(), &[16.0], &a, &b].concat(), &out);
        let mut out = [0.0;16]; cd::conj(&s, &a, &mut out).unwrap(); check(2, &[sig.as_slice(), &a].concat(), &out);
        let mut out = [0.0;16]; division::inverse(&s, &a, &mut out).unwrap(); check(3, &[sig.as_slice(), &a].concat(), &out);
        let mut out = [0.0;16]; division::div_right(&s, &a, &b, &mut out).unwrap(); check(4, &[sig.as_slice(), &[16.0], &a, &b].concat(), &out);
        let mut out = [0.0;16]; division::div_left(&s, &a, &b, &mut out).unwrap(); check(5, &[sig.as_slice(), &[16.0], &a, &b].concat(), &out);
        let mut out = [0.0;16]; division::commutator(&s, &a, &b, &mut out).unwrap(); check(6, &[sig.as_slice(), &[16.0], &a, &b].concat(), &out);
        let mut out = [0.0;16]; division::associator(&s, &a, &b, &c, &mut out).unwrap(); check(7, &[sig.as_slice(), &[16.0], &a, &[16.0], &b, &c].concat(), &out);
        let mut out = [0.0;16]; division::moufang_left(&s, &a, &b, &c, &mut out).unwrap(); check(8, &[sig.as_slice(), &[16.0], &a, &[16.0], &b, &c].concat(), &out);
        let mut out = [0.0;16]; division::moufang_right(&s, &a, &b, &c, &mut out).unwrap(); check(9, &[sig.as_slice(), &[16.0], &a, &[16.0], &b, &c].concat(), &out);
        let mut out = [0.0;16]; division::moufang_middle(&s, &a, &b, &c, &mut out).unwrap(); check(10, &[sig.as_slice(), &[16.0], &a, &[16.0], &b, &c].concat(), &out);
        check(11, &[sig.as_slice(), &a].concat(), &[cd::norm(&s,&a).unwrap()]); check(12, &[0.5,0.25], &dual::dual_sin(&[0.5,0.25]).unwrap());
        check(13, &[0.5,0.25], &dual::dual_cos(&[0.5,0.25]).unwrap()); check(14, &[0.5,0.25], &dual::dual_tan(&[0.5,0.25]).unwrap()); check(15, &[0.5,0.25], &dual::dual_sinh(&[0.5,0.25]).unwrap());
        check(16, &[0.5,0.25], &dual::dual_cosh(&[0.5,0.25]).unwrap()); check(17, &[0.5,0.25], &dual::dual_tanh(&[0.5,0.25]).unwrap()); check(18, &[0.5,0.25], &dual::dual_atan(&[0.5,0.25]).unwrap());
        check(19, &[0.5,0.25], &dual::dual_sqrt(&[0.5,0.25]).unwrap()); check(20, &[0.5,0.25,1.5], &dual::dual_powf(&[0.5,0.25],1.5).unwrap());
        check(21, &[0.5,0.25], &dual::dual_asin(&[0.5,0.25]).unwrap()); check(22, &[0.5,0.25], &dual::dual_acos(&[0.5,0.25]).unwrap()); check(23, &[0.5,0.25], &dual::dual_asinh(&[0.5,0.25]).unwrap());
        check(24, &[2.0,0.25], &dual::dual_acosh(&[2.0,0.25]).unwrap()); check(25, &[0.5,0.25], &dual::dual_atanh(&[0.5,0.25]).unwrap()); check(26, &[0.5,0.25], &dual::dual_exp_m1(&[0.5,0.25]).unwrap());
        check(27, &[0.5,0.25], &dual::dual_ln_1p(&[0.5,0.25]).unwrap());
    }
    #[test]
    fn given_part_two_calls_when_dispatched_then_core_bits() {
        use ricemath_algebras::{exp_log as e, matrix as m, properties as p, split_complex as z, split_quaternion as q};
        let sig = Signature::COMPLEX; let a = [2.0,0.25]; let wire = [1.0,-1.0,2.0,0.25];
        let functions: [(u32, ElementFn);6] = [(28,e::exp), (29,e::ln), (31,e::sin), (32,e::cos), (33,e::sinh), (34,e::cosh)];
        for (id,f) in functions {
            let mut out = [0.0;2]; f(&sig,&a,&mut out).unwrap(); check(id,&wire,&out);
        }
        let mut out = [0.0;2]; e::powf(&sig,&a,1.5,&mut out).unwrap(); check(30,&[1.0,-1.0,2.0,2.0,0.25,1.5],&out);
        let functions: [(u32, ElementFn);2] = [(35,m::left_mul_matrix), (36,m::right_mul_matrix)];
        for (id,f) in functions {
            let mut out = [0.0;4]; f(&sig,&a,&mut out).unwrap(); check(id,&wire,&out);
        }
        let u = [1.0,2.0,3.0,4.0,5.0,6.0,7.0]; let v = u.map(|x| x/2.0+1.0);
        check(37,&[u.as_slice(),&v].concat(),&m::cross7(&u,&v).unwrap());
        for capacity in [0,1,4] {
            let mut pairs = vec![[0;6];capacity]; let total = m::two_term_zero_divisors(&Signature::SPLIT_COMPLEX,&mut pairs);
            let mut want = vec![f64::from(u32::try_from(total).unwrap())];
            want.extend(pairs.iter().take(total).flatten().map(|&x| f64::from(x)));
            check(38,&[1.0,1.0,f64::from(u32::try_from(capacity).unwrap())],&want);
        }
        let a = [1.0,1.0]; let b = [1.0,-1.0];
        check(39,&[1.0,1.0,2.0,1.0,1.0,1.0,-1.0],&[f64::from(m::is_zero_divisor_pair(&Signature::SPLIT_COMPLEX,&a,&b).unwrap())]);
        for sig in [Signature::REAL,Signature::COMPLEX,Signature::QUATERNION,Signature::OCTONION,Signature::SEDENION] {
            let mut wire = vec![f64::from(u32::try_from(sig.levels()).unwrap())]; wire.extend(sig.gammas().iter().map(|&g| f64::from(g)));
            let functions: [(u32, PropertyFn);5] = [(40,p::is_commutative),(41,p::is_associative),(42,p::is_alternative),(43,p::is_flexible),(44,p::is_composition)];
            for (id,f) in functions { check(id,&wire,&[f64::from(f(&sig))]); }
        }
        let a = [2.0,0.25];
        let functions: [(u32, PairFn);6] = [(45,z::split_polar),(46,z::to_null_basis),(47,z::from_null_basis),(48,z::split_sqrt),(49,z::split_sin),(50,z::split_cos)];
        for (id,f) in functions { check(id,&a,&f(&a).unwrap()); }
        check(53,&a,&z::split_from_polar(2.0,0.25).unwrap());
        let a = [2.0,0.25,0.5,0.75];
        check(51,&a,&q::split_quaternion_to_matrix(&a).unwrap()); check(52,&a,&q::split_quaternion_from_matrix(&a).unwrap());
        check(54,&a,&[f64::from(q::split_quaternion_kind(&a).unwrap())]);
    }
    #[test]
    fn given_part_two_core_errors_when_run_then_c_code_and_field() {
        use ricemath_algebras::{exp_log as e, matrix as m, split_complex as z, split_quaternion as q};
        for (id,args,error,params) in [
            (30,vec![1.0,-1.0,2.0,2.0,0.25,f64::NAN],e::powf(&Signature::COMPLEX,&[2.0,0.25],f64::NAN,&mut [0.0;2]).unwrap_err(),vec![&["sig"][..],&[],&["a"],&[],&["p"]]),
            (37,vec![f64::NAN;14],m::cross7(&[f64::NAN;7],&[0.0;7]).unwrap_err(),vec![&["u"][..],&["v"]]),
            (40,vec![1.0,2.0],Signature::new(&[2]).unwrap_err(),vec![&["gammas"][..]]),
            (45,vec![f64::NAN,0.0],z::split_polar(&[f64::NAN,0.0]).unwrap_err(),vec![&["z"][..]]),
            (52,vec![f64::NAN;4],q::split_quaternion_from_matrix(&[f64::NAN;4]).unwrap_err(),vec![&["m"][..]]),
            (53,vec![-1.0,0.0],z::split_from_polar(-1.0,0.0).unwrap_err(),vec![&["rho"][..],&["phi"]]),
        ] {
            let mut state = State { args, ..State::default() }; state.out.push(1.0);
            let want = capi::fault_of(&error,&params).detail();
            assert_eq!(state.run(id),want.code); assert_eq!(state.detail.field,want.field); assert_eq!(state.detail.reason,want.reason); assert_eq!(state.out.len(),0);
        }
    }
    #[test]
    fn given_part_two_wrong_counts_when_run_then_bad_call_and_empty_results() {
        for id in 28..55 {
            for args in [vec![],vec![0.0;20]] {
                let mut state = State { args, ..State::default() }; state.out.push(1.0);
                assert_eq!(state.run(id),100); assert_eq!(state.out.len(),0);
            }
        }
    }
    #[test]
    fn given_part_three_wrong_counts_when_run_then_bad_call_and_empty_results() {
        for id in 55..102 {
            let mut state = State { args: vec![0.5; 3], ..State::default() }; state.out.push(1.0);
            assert_eq!(state.run(id),100,"function {id}"); assert_eq!(state.out.len(),0);
        }
    }
    #[test]
    fn given_part_three_calls_when_dispatched_then_core_bits() {
        use ricemath_algebras::{integral as g, octonion_symmetry as o, zero_divisors as z};
        check(55, &[1.0,1.0,1.0,1.0], &[f64::from(g::is_hurwitz(&[1,1,1,1]))]);
        check(57, &[2.0,0.0,0.0,0.0,1.0,1.0,1.0,1.0], &g::hurwitz_mul(&[2,0,0,0],&[1,1,1,1]).unwrap().map(|v| f64::from(i32::try_from(v).unwrap())));
        check(58, &[1.0,1.0,1.0,1.0], &[f64::from(i32::try_from(g::hurwitz_norm(&[1,1,1,1]).unwrap()).unwrap())]);
        let (q,r) = g::hurwitz_div_rem_right(&[9,5,3,7],&[2,2,0,0]).unwrap();
        check(71, &[9.0,5.0,3.0,7.0,2.0,2.0,0.0,0.0], &[q,r].concat().iter().map(|&v| f64::from(i32::try_from(v).unwrap())).collect::<Vec<_>>());
        let id: Vec<f64> = (0..64).map(|i| f64::from(u8::from(i/8==i%8))).collect();
        check(86, &id, &[1.0]);
        let mut basis = vec![]; assert!(call(87,&[],&mut basis).is_ok()); assert_eq!(basis.len(),14*64);
        let want = o::derivation_basis::<f64>().unwrap(); assert_eq!(basis.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().flatten().flatten().map(|x| x.to_bits()).collect::<Vec<_>>());
        let sig = [4.0,-1.0,-1.0,-1.0,-1.0]; let v: Vec<f64> = (0..16).map(|i| f64::from(u8::from(i==1||i==10))).collect();
        let s = Signature::SEDENION; let vi: Vec<i64> = (0..16).map(|i| i64::from(i==1||i==10)).collect(); let mut w = vec![0_i64;256];
        check(76, &[sig.as_slice(),&[0.0],&v].concat(), &[f64::from(z::is_zero_divisor_in(&s,z::Side::Left,&vi,&mut w).unwrap())]);
        let mut out = vec![]; assert!(matches!(call(76,&[sig.as_slice(),&[3.0],&v].concat(),&mut out),Err(Fault::BadCall(_))));
        assert!(matches!(call(61,&[0.5],&mut out),Err(Fault::BadCall(_)))); assert!(matches!(call(55,&[9_007_199_254_740_994.0,0.0,0.0,0.0],&mut out),Err(Fault::BadCall(_))));
    }
    #[test]
    fn given_rotation_calls_when_dispatched_then_core_bits() {
        use ricemath_algebras::rotation as r;
        let q = [0.5,0.5,0.5,0.5]; let m = r::rotation_to_matrix(&q).unwrap();
        check(102,&m,&r::rotation_from_matrix(&m).unwrap());
        let (a,t) = r::to_axis_angle(&q).unwrap(); check(103,&q,&[a[0],a[1],a[2],t]);
        check(104,&[0.1,0.2,0.3],&r::from_rotation_vector(&[0.1,0.2,0.3]).unwrap());
        check(105,&q,&r::to_rotation_vector(&q).unwrap());
        check(106,&[0.3,0.7,-1.2,4.0],&r::from_euler(&[0.3,0.7,-1.2],r::EulerOrder::Zxy).unwrap());
        let (e,g) = r::to_euler(&q,r::EulerOrder::Yzx).unwrap(); check(107,&[0.5,0.5,0.5,0.5,3.0],&[e[0],e[1],e[2],f64::from(g)]);
        let p = [1.0,0.0,0.0,0.0,0.0,0.0,0.0,1.0];
        check(108,&[&[8.0],p.as_slice(),&[1.0,3.0]].concat(),&r::mean_rotation(&[[1.0,0.0,0.0,0.0],[0.0,0.0,0.0,1.0]],&[1.0,3.0]).unwrap());
    }
    #[test]
    fn given_rotation_errors_when_run_then_c_code_and_field() {
        for (id,args,field) in [(102,vec![2.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0],"matrix"),(103,vec![0.0;4],"q"),(104,vec![f64::NAN,0.0,0.0],"vector"),
            (105,vec![0.0;4],"q"),(106,vec![0.0,0.0,0.0,12.0],"order"),(107,vec![1.0,0.0,0.0,0.0,12.0],"order"),(108,vec![4.0,1.0,0.0,0.0,0.0,-1.0],"weights")] {
            let mut state = State { args, ..State::default() }; state.out.push(1.0);
            assert_eq!(state.run(id) & 255,1,"function {id}"); assert_eq!(state.detail.field.iter().take_while(|&&c| c != 0).map(|&c| char::from(c.cast_unsigned())).collect::<String>(),field,"function {id}"); assert_eq!(state.out.len(),0);
        }
        for id in 102..109 {
            let mut state = State { args: vec![0.5; 2], ..State::default() }; state.out.push(1.0);
            assert_eq!(state.run(id),100,"function {id}"); assert_eq!(state.out.len(),0);
        }
    }
    #[test]
    fn given_bad_calls_when_run_then_empty_results() {
        for (id,args) in [(0,vec![]),(2,vec![1.0,-1.0]),(12,vec![1.0,2.0,3.0]),(0,vec![1.0,-1.0,0.5,0.0]),(1,vec![1.0,-1.0]),(12,vec![1.0]),(20,vec![1.0,2.0]),(28,vec![]),(109,vec![]),(u32::MAX,vec![])] {
            let mut state = State { args, ..State::default() }; state.out.push(1.0);
            assert_eq!(state.run(id),100); assert_eq!(state.out.len(),0);
        }
        let mut out = vec![1.0];
        assert!(matches!(call(12,&vec![0.0;MAX_VALUES+1],&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0);
        STATE.with(|s| s.borrow_mut().out.push(1.0));
        assert_eq!(rm_algebras_wasm_args(16_777_217),0); assert_eq!(rm_algebras_wasm_result_len(),0);
    }
    #[test]
    fn given_core_errors_when_run_then_c_code_and_field() {
        for (id,args,error,params) in [
            (0,vec![1.0,-1.0,2.0,0.0],cd::basis_product(&Signature::COMPLEX,2,0).unwrap_err(),vec![&["gammas"][..],&[],&["i"],&["j"]]),
            (3,vec![1.0,-1.0,f64::NAN,0.0],division::inverse(&Signature::COMPLEX,&[f64::NAN,0.0],&mut [0.0;2]).unwrap_err(),vec![&["sig","gammas"][..],&[],&["a"]]),
            (12,vec![f64::NAN,1.0],dual::dual_sin(&[f64::NAN,1.0]).unwrap_err(),vec![&["x"][..]]),
        ] {
            let mut state = State { args, ..State::default() };
            let want = capi::fault_of(&error,&params).detail();
            assert_eq!(state.run(id),want.code); assert_eq!(state.detail.field,want.field); assert_eq!(state.detail.reason,want.reason); assert_eq!(state.out.len(),0);
        }
    }
    #[test]
    fn given_octonion_calls_when_dispatched_then_core_bits() {
        use ricemath_algebras::{integral as ig, octonion_symmetry as sym, zero_divisors as zd};
        let (a, b) = ([6_i64, 2, 0, 0, 0, 0, 0, 0], [4_i64, 2, 0, 0, 0, 0, 0, 0]);
        let (q, r) = ig::octonion_div_rem_right(1, &a, &b).unwrap();
        let wire: Vec<f64> = [1_i64].iter().chain(&a).chain(&b).map(|&x| f64::from(i32::try_from(x).unwrap())).collect();
        let mut out = vec![];
        call_octonion(18, &wire, &mut out).unwrap();
        let want: Vec<f64> = q.iter().chain(&r).map(|&x| f64::from(i32::try_from(x).unwrap())).collect();
        assert_eq!(out, want);
        let mut v = [0_i64; 32]; v[1] = 1; v[10] = 1;
        let mut work = [0_i64; 1024];
        assert!(zd::is_zero_divisor_in(&Signature::standard(5).unwrap(), zd::Side::Left, &v, &mut work).unwrap());
        let mut wire = vec![5.0, -1.0, -1.0, -1.0, -1.0, -1.0, 0.0];
        wire.extend(v.iter().map(|&x| f64::from(i32::try_from(x).unwrap())));
        call_octonion(21, &wire, &mut out).unwrap();
        assert_eq!(out, vec![1.0]);
        let basis = sym::derivation_basis::<f64>().unwrap();
        call_octonion(32, &[], &mut out).unwrap();
        assert_eq!(out.len(), 896); assert_eq!(out.first(), basis.first().and_then(|m| m.first()).and_then(|r| r.first()));
        for id in 0..47 { assert!(call_octonion(id, &[1.0e300], &mut out).is_err()); assert_eq!(out.len(),0); }
        assert!(matches!(call_octonion(47, &[], &mut out), Err(Fault::BadCall(_))));
    }
    #[test]
    fn given_c_exports_when_named_then_same_order_and_count() {
        let source = include_str!("../../capi/src/lib.rs").split("#[cfg(test)]").next().unwrap();
        let names: Vec<_> = source.lines().enumerate().filter(|(_,line)| ["export!(","vec_fn!(","property_fn!(","array_fn!("].iter().any(|prefix| line.starts_with(prefix))).filter_map(|(i,_)| {
            let declaration = source.lines().skip(i).take(8).collect::<Vec<_>>().join("\n");
            let (_,rest) = declaration.split_once("rm_algebras_")?;
            let name = rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next()?;
            Some(format!("rm_algebras_{name}"))
        }).collect();
        assert_eq!(names.len(),55);
        for (name,actual) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(),actual.to_bytes()); }
    }
    #[test]
    fn large_calls_give_the_product_and_reject_bad_input() {
        let mut out = vec![];
        let wire = [2.0, -1.0, -1.0, 4.0, 3.0, 9.0, -7.0, 4.0, 4.0, -8.0, -7.0, 2.0, -2.0];
        for id in 1..=3 { call_large(id, &wire, &mut out).unwrap(); assert_eq!(out, [61.0, -87.0, 52.0, -69.0]); }
        assert!(call_large(1, &[2.0, -1.0, 0.0, 4.0, 1.0, 1.0, 1.0, 1.0, 4.0, 1.0, 1.0, 1.0, 1.0], &mut out).is_err());
        assert_eq!(out.len(), 0);
        assert!(matches!(call_large(8, &[], &mut out), Err(Fault::BadCall(_))));
    }
}
