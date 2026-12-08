//! Scratch search (not kept): does a gamma list separate is_alternative from its col 45 mutant?
use ricemath_algebras::{Signature, cd};

fn assoc(sig: &Signature, i: usize, j: usize, k: usize) -> i32 {
    let (s1, ij) = cd::basis_product(sig, i, j).unwrap();
    let (s2, _) = cd::basis_product(sig, ij, k).unwrap();
    let (s3, jk) = cd::basis_product(sig, j, k).unwrap();
    let (s4, _) = cd::basis_product(sig, i, jk).unwrap();
    i32::from(s1) * i32::from(s2) - i32::from(s3) * i32::from(s4)
}

#[test]
fn scratch_search() {
    for levels in [4_usize, 5, 6] {
        let total = 3_usize.pow(levels as u32);
        for code in 0..total {
            let mut c = code;
            let gammas: Vec<i8> = (0..levels)
                .map(|_| {
                    let g = (c % 3) as i8 - 1;
                    c /= 3;
                    g
                })
                .collect();
            let sig = Signature::new(&gammas).unwrap();
            let n = sig.dim();
            let (mut real, mut mutant) = (true, true);
            'outer: for i in 0..n {
                for j in 0..n {
                    for k in 0..n {
                        let x = assoc(&sig, i, j, k);
                        let y = assoc(&sig, j, i, k);
                        let r = assoc(&sig, k, i, j) + assoc(&sig, k, j, i);
                        if x + y != 0 && r != 0 {
                            real = false;
                        }
                        if x - y != 0 && r != 0 {
                            mutant = false;
                        }
                        if !real && !mutant {
                            break 'outer;
                        }
                    }
                }
            }
            if real != mutant {
                println!("DIFF levels {levels} gammas {gammas:?} real {real} mutant {mutant}");
            }
        }
        println!("done levels {levels}");
    }
}
