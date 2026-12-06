//! probe
use ricemath_algebras::*;
#[test]
fn probe() {
    let mut all = vec![];
    for l in 0..=4usize {
        let tot = 3usize.pow(l as u32);
        for c in 0..tot {
            let mut g = vec![]; let mut x = c;
            for _ in 0..l { g.push([-1i8,0,1][x%3]); x/=3; }
            all.push(g);
        }
    }
    for g in all {
        let s = Signature::new(&g).unwrap();
        println!("P {:?} alt={} flex={} comp={}", g, is_alternative(&s), is_flexible(&s), is_composition(&s));
    }
}
