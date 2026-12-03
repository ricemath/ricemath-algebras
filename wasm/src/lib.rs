//! Numbered WebAssembly calls.
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn check(id: u32, args: &[f64], want: &[f64]) {
        let mut out = vec![99.0];
        assert!(call(id, args, &mut out).is_ok());
        assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    }
    #[test]
    fn given_valid_calls_when_dispatched_then_core_bits() {
        let s = Signature::COMPLEX;
        let (a,b,c) = ([0.5,0.25], [1.5,-0.5], [2.0,0.75]);
        let (sign,index) = cd::basis_product(&s,1,1).unwrap();
        check(0, &[1.0,-1.0,1.0,1.0], &[f64::from(sign), f64::from(u32::try_from(index).unwrap())]);
        let mut out = [0.0;2]; cd::mul(&s, &a, &b, &mut out).unwrap(); check(1, &[1.0,-1.0,2.0,0.5,0.25,1.5,-0.5], &out);
        let mut out = [0.0;2]; cd::conj(&s, &a, &mut out).unwrap(); check(2, &[1.0,-1.0,0.5,0.25], &out);
        let mut out = [0.0;2]; division::inverse(&s, &a, &mut out).unwrap(); check(3, &[1.0,-1.0,0.5,0.25], &out);
        let mut out = [0.0;2]; division::div_right(&s, &a, &b, &mut out).unwrap(); check(4, &[1.0,-1.0,2.0,0.5,0.25,1.5,-0.5], &out);
        let mut out = [0.0;2]; division::div_left(&s, &a, &b, &mut out).unwrap(); check(5, &[1.0,-1.0,2.0,0.5,0.25,1.5,-0.5], &out);
        let mut out = [0.0;2]; division::commutator(&s, &a, &b, &mut out).unwrap(); check(6, &[1.0,-1.0,2.0,0.5,0.25,1.5,-0.5], &out);
        let mut out = [0.0;2]; division::associator(&s, &a, &b, &c, &mut out).unwrap(); check(7, &[1.0,-1.0,2.0,0.5,0.25,2.0,1.5,-0.5,2.0,0.75], &out);
        let mut out = [0.0;2]; division::moufang_left(&s, &a, &b, &c, &mut out).unwrap(); check(8, &[1.0,-1.0,2.0,0.5,0.25,2.0,1.5,-0.5,2.0,0.75], &out);
        let mut out = [0.0;2]; division::moufang_right(&s, &a, &b, &c, &mut out).unwrap(); check(9, &[1.0,-1.0,2.0,0.5,0.25,2.0,1.5,-0.5,2.0,0.75], &out);
        let mut out = [0.0;2]; division::moufang_middle(&s, &a, &b, &c, &mut out).unwrap(); check(10, &[1.0,-1.0,2.0,0.5,0.25,2.0,1.5,-0.5,2.0,0.75], &out);
        check(11, &[1.0,-1.0,0.5,0.25], &[cd::norm(&s,&a).unwrap()]);
        check(12, &[0.5,0.25], &dual::dual_sin(&[0.5,0.25]).unwrap());
        check(13, &[0.5,0.25], &dual::dual_cos(&[0.5,0.25]).unwrap());
        check(14, &[0.5,0.25], &dual::dual_tan(&[0.5,0.25]).unwrap());
        check(15, &[0.5,0.25], &dual::dual_sinh(&[0.5,0.25]).unwrap());
        check(16, &[0.5,0.25], &dual::dual_cosh(&[0.5,0.25]).unwrap());
        check(17, &[0.5,0.25], &dual::dual_tanh(&[0.5,0.25]).unwrap());
        check(18, &[0.5,0.25], &dual::dual_atan(&[0.5,0.25]).unwrap());
        check(19, &[0.5,0.25], &dual::dual_sqrt(&[0.5,0.25]).unwrap());
        check(20, &[0.5,0.25,1.5], &dual::dual_powf(&[0.5,0.25],1.5).unwrap());
        check(21, &[0.5,0.25], &dual::dual_asin(&[0.5,0.25]).unwrap());
        check(22, &[0.5,0.25], &dual::dual_acos(&[0.5,0.25]).unwrap());
        check(23, &[0.5,0.25], &dual::dual_asinh(&[0.5,0.25]).unwrap());
        check(24, &[2.0,0.25], &dual::dual_acosh(&[2.0,0.25]).unwrap());
        check(25, &[0.5,0.25], &dual::dual_atanh(&[0.5,0.25]).unwrap());
        check(26, &[0.5,0.25], &dual::dual_exp_m1(&[0.5,0.25]).unwrap());
        check(27, &[0.5,0.25], &dual::dual_ln_1p(&[0.5,0.25]).unwrap());
    }
    #[test]
    fn given_bad_calls_when_run_then_empty_results() {
        for (id,args) in [(0,vec![]),(1,vec![1.0,-1.0]),(12,vec![1.0]),(20,vec![1.0,2.0]),(28,vec![]),(55,vec![]),(u32::MAX,vec![])] {
            let mut state = State { args, ..State::default() }; state.out.push(1.0);
            assert_eq!(state.run(id),100); assert!(state.out.is_empty());
        }
        let mut out = vec![1.0];
        assert!(matches!(call(12,&vec![0.0;MAX_VALUES+1],&mut out),Err(Fault::BadCall(_)))); assert!(out.is_empty());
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
            assert_eq!(state.run(id),want.code); assert_eq!(state.detail.field,want.field); assert_eq!(state.detail.reason,want.reason); assert!(state.out.is_empty());
        }
    }
    #[test]
    fn given_c_exports_when_named_then_same_order_and_count() {
        let source = include_str!("../../capi/src/lib.rs").split("#[cfg(test)]").next().unwrap();
        let names: Vec<_> = source.lines().filter(|line| !line.trim_start().starts_with("//")).flat_map(|line| line.split("rm_algebras_").skip(1)).filter_map(|tail| {
            let name = tail.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next()?;
            if ["error_kind","error_kind_name","version"].contains(&name) { None } else { Some(format!("rm_algebras_{name}")) }
        }).collect();
        assert_eq!(names.len(),FUNCTION_NAMES.len());
        for (name,actual) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(),actual.to_bytes()); }
    }
}
