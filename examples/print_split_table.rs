//! Prints the unit table of the split octonions of this crate.
use ricemath_algebras::fast;
fn main() {
    for i in 0..8 {
        let mut row = String::new();
        for j in 0..8 {
            let mut a = [0_i64; 8];
            let mut b = [0_i64; 8];
            a[i] = 1;
            b[j] = 1;
            let mut o = [0_i64; 8];
            fast::split_octonion_mul(&a, &b, &mut o).unwrap();
            let k = o.iter().position(|v| *v != 0).unwrap();
            row.push_str(&format!("({},{}) ", o[k], k));
        }
        println!("{row}");
    }
}
