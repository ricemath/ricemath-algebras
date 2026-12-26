//! Prints the multiplication tables of the page `docs/guide/multiplication-tables.md`.
//!
//! `cargo run --example tables` prints the Markdown tables. The argument `triples` prints the
//! oriented triples of the two octonion tables (one line per triple). The argument `convert`
//! prints the table conversion example and one pair of zero divisors. `tools/gate.sh` compares
//! each output with the text between the marker lines of the page.
use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_algebras::matrix::two_term_zero_divisors;
use ricemath_algebras::octonion_table::OctonionTable;
use ricemath_algebras::{Signature, basis_product, mul};

/// A cell: `1`, `-1`, `e3`, `-e3` (or `0` for a zero sign).
fn cell(sign: i8, index: usize) -> String {
    match (sign, index) {
        (0, _) => "0".to_owned(),
        (s, 0) => if s < 0 { "-1" } else { "1" }.to_owned(),
        (s, k) => format!("{}e{k}", if s < 0 { "-" } else { "" }),
    }
}

fn head(n: usize) -> String {
    let mut s = String::from("| × |");
    for j in 0..n {
        let _ = write!(s, " {} |", cell(1, j));
    }
    s.push('\n');
    s.push_str("|---|");
    for _ in 0..n {
        s.push_str("---|");
    }
    s.push('\n');
    s
}

fn table(title: &str, n: usize, f: &dyn Fn(usize, usize) -> (i8, usize)) -> String {
    let mut s = format!("#### {title}\n\n{}", head(n));
    for i in 0..n {
        let _ = write!(s, "| **{}** |", cell(1, i));
        for j in 0..n {
            let (sign, k) = f(i, j);
            let _ = write!(s, " {} |", cell(sign, k));
        }
        s.push('\n');
    }
    s.push('\n');
    s
}

fn crate_table(title: &str, sig: &Signature) -> String {
    table(title, sig.dim(), &|i, j| {
        basis_product(sig, i, j).unwrap_or((0, 0))
    })
}

fn triples() -> String {
    let mut s = String::new();
    for (name, t) in [
        ("DOUBLING", OctonionTable::DOUBLING),
        ("CYCLING", OctonionTable::CYCLING),
    ] {
        for [a, b, c] in t.triples() {
            let _ = writeln!(s, "{name} {a} {b} {c}");
        }
    }
    s
}

fn tables() -> String {
    let mut s = String::new();
    s.push_str(&crate_table("Complex numbers", &Signature::COMPLEX));
    s.push_str(&crate_table(
        "Split-complex numbers",
        &Signature::SPLIT_COMPLEX,
    ));
    s.push_str(&crate_table("Quaternions", &Signature::QUATERNION));
    s.push_str(&crate_table(
        "Split quaternions",
        &Signature::SPLIT_QUATERNION,
    ));
    s.push_str(&crate_table("Octonions (this crate)", &Signature::OCTONION));
    s.push_str(&crate_table(
        "Split octonions (signature -1, -1, +1)",
        &Signature::SPLIT_OCTONION,
    ));
    let c = OctonionTable::CYCLING;
    s.push_str(&table(
        "Octonions in the table `OctonionTable::CYCLING`",
        8,
        &|i, j| c.product(i, j).unwrap_or((0, 0)),
    ));
    s.push_str(&crate_table("Sedenions", &Signature::SEDENION));
    s
}

fn list(x: &[i64]) -> String {
    let mut s = String::from("[");
    for (i, v) in x.iter().enumerate() {
        let _ = write!(s, "{}{v}", if i > 0 { ", " } else { "" });
    }
    s.push(']');
    s
}

fn convert() -> Result<String, ricemath_algebras::Error> {
    let t = OctonionTable::CYCLING;
    let sig = Signature::OCTONION;
    let a = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    let b = [8_i64, 7, 6, 5, 4, 3, 2, 1];
    let (mut ca, mut cb, mut cp, mut back) = ([0_i64; 8], [0_i64; 8], [0_i64; 8], [0_i64; 8]);
    t.to_crate(&a, &mut ca)?;
    t.to_crate(&b, &mut cb)?;
    mul(&sig, &ca, &cb, &mut cp)?;
    t.from_crate(&cp, &mut back)?;
    // The same product, computed with the table `CYCLING` directly.
    let mut direct = [0_i64; 8];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let (sign, k) = t.product(i, j)?;
            if let Some(slot) = direct.get_mut(k) {
                *slot += i64::from(sign) * x * y;
            }
        }
    }
    let mut s = String::new();
    let _ = writeln!(s, "a (CYCLING table)      = {}", list(&a));
    let _ = writeln!(s, "b (CYCLING table)      = {}", list(&b));
    let _ = writeln!(s, "to_crate(a)            = {}", list(&ca));
    let _ = writeln!(s, "to_crate(b)            = {}", list(&cb));
    let _ = writeln!(s, "mul in this crate      = {}", list(&cp));
    let _ = writeln!(s, "from_crate(product)    = {}", list(&back));
    let _ = writeln!(s, "product by the table   = {}", list(&direct));
    let _ = writeln!(s, "equal                  = {}", back == direct);
    let mut pairs = [[0_i8; 6]; 1];
    let count = two_term_zero_divisors(&Signature::SEDENION, &mut pairs);
    let [i, j, p, k, l, q] = pairs.first().copied().unwrap_or([0; 6]);
    let (mut x, mut y, mut z) = ([0_i64; 16], [0_i64; 16], [0_i64; 16]);
    for (slot, value) in [(i, 1_i64), (j, i64::from(p))] {
        if let Some(c) = x.get_mut(usize::try_from(slot).unwrap_or(0)) {
            *c = value;
        }
    }
    for (slot, value) in [(k, 1_i64), (l, i64::from(q))] {
        if let Some(c) = y.get_mut(usize::try_from(slot).unwrap_or(0)) {
            *c = value;
        }
    }
    mul(&Signature::SEDENION, &x, &y, &mut z)?;
    let _ = writeln!(s, "sedenion pairs found   = {count}");
    let _ = writeln!(
        s,
        "first pair [i, j, s, k, l, t] = {}",
        list(&[i, j, p, k, l, q].map(i64::from))
    );
    let _ = writeln!(s, "x                      = {}", list(&x));
    let _ = writeln!(s, "y                      = {}", list(&y));
    let _ = writeln!(s, "x * y                  = {}", list(&z));
    Ok(s)
}

fn main() -> ExitCode {
    let out = match std::env::args().nth(1).as_deref() {
        None => tables(),
        Some("triples") => triples(),
        Some("convert") => match convert() {
            Ok(s) => s,
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "error: {e:?}");
                return ExitCode::FAILURE;
            }
        },
        Some(_) => {
            let _ = writeln!(std::io::stderr(), "usage: tables [triples|convert]");
            return ExitCode::FAILURE;
        }
    };
    if std::io::stdout().write_all(out.as_bytes()).is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
