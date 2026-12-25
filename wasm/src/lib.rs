//! Plain C ABI for numbered f64 calls. See `docs/wasm.md` for the wire format.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_algebras::{
    Signature, cd, division, dual, exp_log, matrix, properties, split_complex, split_quaternion,
};
use ricemath_algebras_capi as capi;
mod octonion;
pub use octonion::NAMES as OCTONION_NAMES;
const MAX_VALUES: usize = 16_777_216;
/// Malformed or unavailable numbered call.
pub const RM_ALGEBRAS_WASM_BAD_CALL: i32 = 100;
/// C export names in stable function-number order, for all implemented calls.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 55] = [
    c"rm_algebras_basis_product", c"rm_algebras_cd_mul", c"rm_algebras_cd_conj", c"rm_algebras_division_inverse", c"rm_algebras_division_div_right", c"rm_algebras_division_div_left", c"rm_algebras_division_commutator", c"rm_algebras_division_associator", c"rm_algebras_division_moufang_left", c"rm_algebras_division_moufang_right", c"rm_algebras_division_moufang_middle", c"rm_algebras_cd_norm", c"rm_algebras_dual_sin", c"rm_algebras_dual_cos",
    c"rm_algebras_dual_tan", c"rm_algebras_dual_sinh", c"rm_algebras_dual_cosh", c"rm_algebras_dual_tanh", c"rm_algebras_dual_atan", c"rm_algebras_dual_sqrt", c"rm_algebras_dual_powf", c"rm_algebras_dual_asin", c"rm_algebras_dual_acos", c"rm_algebras_dual_asinh", c"rm_algebras_dual_acosh", c"rm_algebras_dual_atanh", c"rm_algebras_dual_exp_m1", c"rm_algebras_dual_ln_1p",
    c"rm_algebras_exp", c"rm_algebras_ln", c"rm_algebras_powf", c"rm_algebras_sin", c"rm_algebras_cos", c"rm_algebras_sinh", c"rm_algebras_cosh", c"rm_algebras_left_mul_matrix", c"rm_algebras_right_mul_matrix", c"rm_algebras_cross7", c"rm_algebras_two_term_zero_divisors", c"rm_algebras_is_zero_divisor_pair", c"rm_algebras_is_commutative", c"rm_algebras_is_associative",
    c"rm_algebras_is_alternative", c"rm_algebras_is_flexible", c"rm_algebras_is_composition", c"rm_algebras_split_polar", c"rm_algebras_to_null_basis", c"rm_algebras_from_null_basis", c"rm_algebras_split_sqrt", c"rm_algebras_split_sin", c"rm_algebras_split_cos", c"rm_algebras_split_quaternion_to_matrix", c"rm_algebras_split_quaternion_from_matrix", c"rm_algebras_split_from_polar", c"rm_algebras_split_quaternion_kind",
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
#[rustfmt::skip]
fn dispatch(function: u32, input: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    if function >= 55 { return Err(Fault::BadCall("unknown function")); }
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
    fn run_octonion(&mut self, function: u32) -> i32 {
        let result = call_octonion(function, &self.args, &mut self.out);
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
access!(rm_algebras_wasm_function_count,"Number of names, for all implemented calls.",|_: &State| 55);
/// Address of the NUL-terminated C export name, or zero for an unknown number.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_algebras_wasm_function_name(function: u32) -> u32 { usize::try_from(function) .ok() .and_then(|n| FUNCTION_NAMES.get(n)) .map_or(0, |s| address(s.as_ptr())) }
/// Address of the NUL-terminated status kind name.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_algebras_wasm_status_name(status: i32) -> u32 { if status == RM_ALGEBRAS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_algebras_error_kind_name(status)) } }
#[rustfmt::skip]
access!(rm_algebras_wasm_octonion_count,"Number of calls of the integral, zero-divisor and symmetry group.",|_: &State| 47);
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
    fn given_bad_calls_when_run_then_empty_results() {
        for (id,args) in [(0,vec![]),(2,vec![1.0,-1.0]),(12,vec![1.0,2.0,3.0]),(0,vec![1.0,-1.0,0.5,0.0]),(1,vec![1.0,-1.0]),(12,vec![1.0]),(20,vec![1.0,2.0]),(28,vec![]),(55,vec![]),(u32::MAX,vec![])] {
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
        assert_eq!(names.len(),FUNCTION_NAMES.len());
        for (name,actual) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(),actual.to_bytes()); }
    }
}
