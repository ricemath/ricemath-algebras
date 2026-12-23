//! Expressions with brackets: steps, evaluation, bracketings and the text form.

use ricemath_algebras::expression::{
    Step, balanced_bracketing, bracketing_count, check_expression, evaluate, left_bracketing,
    next_bracketing, parse_expression, right_bracketing, write_expression,
};
use ricemath_algebras::{Error, Ratio, Signature};

const TABLE: &str = include_str!("../docs/expressions-for-hand-check.tsv");

fn text_of(steps: &[Step]) -> String {
    let mut s = String::new();
    write_expression(steps, &mut s).unwrap();
    s
}

fn parse(text: &str) -> Vec<Step> {
    let mut buf = [Step::Mul; 64];
    let n = parse_expression(text, &mut buf).unwrap();
    buf[..n].to_vec()
}

#[test]
fn catalan_walk_n1_to_8() {
    let expected = [1u64, 1, 2, 5, 14, 42, 132, 429];
    for n in 1..=8usize {
        let mut word = [Step::Mul; 15];
        let len = right_bracketing(n, &mut word).unwrap();
        let word = &mut word[..len];
        let mut seen: Vec<Vec<Step>> = vec![word.to_vec()];
        while next_bracketing(word).unwrap() {
            assert!(check_expression(word, n).is_ok());
            seen.push(word.to_vec());
        }
        // The last word is the left bracketing, and the order is strictly increasing.
        let mut left = [Step::Mul; 15];
        let l = left_bracketing(n, &mut left).unwrap();
        assert_eq!(word, &left[..l]);
        let count = u64::try_from(seen.len()).unwrap();
        assert_eq!(count, expected[n - 1]);
        assert_eq!(bracketing_count(n), Some(count));
        let mut texts: Vec<String> = seen.iter().map(|w| text_of(w)).collect();
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), seen.len(), "each bracketing occurs once");
    }
}

#[test]
fn bracketing_count_edges() {
    assert_eq!(bracketing_count(0), None);
    assert_eq!(bracketing_count(1), Some(1));
    assert_eq!(bracketing_count(20), Some(1_767_263_190));
    assert_eq!(bracketing_count(1000), None);
}

#[test]
fn shapes_of_the_fixed_bracketings() {
    let mut b = [Step::Mul; 16];
    let n = left_bracketing(4, &mut b).unwrap();
    assert_eq!(text_of(&b[..n]), "((x0*x1)*x2)*x3");
    let n = right_bracketing(4, &mut b).unwrap();
    assert_eq!(text_of(&b[..n]), "x0*(x1*(x2*x3))");
    let n = balanced_bracketing(4, &mut b).unwrap();
    assert_eq!(text_of(&b[..n]), "(x0*x1)*(x2*x3)");
    let n = balanced_bracketing(5, &mut b).unwrap();
    assert_eq!(check_expression(&b[..n], 5).unwrap(), 4);
    assert!(left_bracketing(0, &mut b).is_err());
    assert!(left_bracketing(9, &mut b).is_err());
}

#[test]
fn check_expression_reports_the_bad_step() {
    let steps = [Step::Input(0), Step::Mul];
    assert_eq!(check_expression(&steps, 1).unwrap_err().position, 1);
    let steps = [Step::Input(0), Step::Input(2), Step::Mul];
    assert_eq!(check_expression(&steps, 2).unwrap_err().position, 1);
    let steps = [Step::Input(0), Step::Input(1)];
    assert_eq!(check_expression(&steps, 2).unwrap_err().position, 2);
    assert!(check_expression(&[], 1).is_err());
    let steps = [
        Step::Input(0),
        Step::Input(1),
        Step::Input(2),
        Step::Mul,
        Step::Mul,
    ];
    assert_eq!(check_expression(&steps, 3), Ok(3));
}

#[test]
fn write_then_parse_gives_the_same_steps() {
    let texts = [
        "x0",
        "(x0*x1)*x2",
        "x0*(x1*x2)",
        "-(x0*x1)+conj(x2)",
        "inv(x0-x1)*x2",
        "--x0",
        "(x0+x1)-(x2-x3)",
    ];
    for t in texts {
        let steps = parse(t);
        assert_eq!(text_of(&steps), t);
        assert_eq!(parse(&text_of(&steps)), steps);
    }
    for n in 1..=6usize {
        let mut word = [Step::Mul; 15];
        let len = right_bracketing(n, &mut word).unwrap();
        let word = &mut word[..len];
        loop {
            assert_eq!(parse(&text_of(word)), word.to_vec());
            if !next_bracketing(word).unwrap() {
                break;
            }
        }
    }
}

#[test]
fn three_factors_without_brackets_is_an_error() {
    let mut buf = [Step::Mul; 16];
    let e = parse_expression("x0*x1*x2", &mut buf).unwrap_err();
    assert!(e.reason.contains("brackets"));
    assert_eq!(e.position, 5);
    assert!(parse_expression("x0*x1+", &mut buf).is_err());
    assert!(parse_expression("(x0", &mut buf).is_err());
    assert!(parse_expression("x", &mut buf).is_err());
    assert!(parse_expression("x0 x1", &mut buf).is_err());
    assert!(parse_expression("x0*x1", &mut buf[..2]).is_err());
    let deep = "(".repeat(100) + "x0" + &")".repeat(100);
    assert!(parse_expression(&deep, &mut buf).is_err());
}

fn ratio_vec(text: &str) -> Vec<Ratio> {
    text.split(',')
        .map(|t| {
            let (n, d) = t.split_once('/').unwrap_or((t, "1"));
            Ratio::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
        })
        .collect()
}

fn run_ratio(steps: &[Step], xs: &[Vec<Ratio>]) -> Result<Vec<Ratio>, Error> {
    let sig = Signature::standard(3).unwrap();
    let depth = check_expression(steps, xs.len()).unwrap();
    let mut stack = vec![Ratio::default(); depth * 8];
    let mut out = vec![Ratio::default(); 8];
    let refs: Vec<&[Ratio]> = xs.iter().map(Vec::as_slice).collect();
    evaluate(&sig, steps, &refs, &mut stack, &mut out)?;
    Ok(out)
}

#[test]
fn hand_check_table_matches_ratio_and_i64() {
    let sig = Signature::standard(3).unwrap();
    let mut rows = 0;
    for line in TABLE.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let steps = parse(f[1]);
        let xs: Vec<Vec<Ratio>> = f[2..5].iter().map(|t| ratio_vec(t)).collect();
        let want = ratio_vec(f[5]);
        assert_eq!(run_ratio(&steps, &xs).unwrap(), want, "{}", f[0]);
        if !f[1].contains("inv") {
            let xi: Vec<Vec<i64>> = f[2..5]
                .iter()
                .map(|t| t.split(',').map(|v| v.parse().unwrap()).collect())
                .collect();
            let refs: Vec<&[i64]> = xi.iter().map(Vec::as_slice).collect();
            let depth = check_expression(&steps, 3).unwrap();
            let mut stack = vec![0i64; depth * 8];
            let mut out = [0i64; 8];
            evaluate(&sig, &steps, &refs, &mut stack, &mut out).unwrap();
            let got: Vec<Ratio> = out
                .iter()
                .map(|&v| Ratio::new(v.into(), 1).unwrap())
                .collect();
            assert_eq!(got, want, "{}", f[0]);
        }
        rows += 1;
    }
    assert_eq!(rows, 30);
}

#[test]
fn floats_agree_on_small_integers() {
    let sig = Signature::standard(3).unwrap();
    let steps = parse("(x0*x1)*x2-x0*(x1*x2)");
    let a = [1.0f64, 2.0, 0.0, -1.0, 0.0, 3.0, 1.0, 0.0];
    let b = [0.0f64, 1.0, 1.0, 0.0, 2.0, 0.0, -1.0, 1.0];
    let c = [2.0f64, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, -2.0];
    let mut stack = [0.0f64; 8 * 4];
    let mut out = [0.0f64; 8];
    evaluate(&sig, &steps, &[&a, &b, &c], &mut stack, &mut out).unwrap();
    let ai: Vec<i64> = a.iter().map(|&v| v as i64).collect();
    let bi: Vec<i64> = b.iter().map(|&v| v as i64).collect();
    let ci: Vec<i64> = c.iter().map(|&v| v as i64).collect();
    let mut stack = [0i64; 8 * 4];
    let mut oi = [0i64; 8];
    evaluate(&sig, &steps, &[&ai, &bi, &ci], &mut stack, &mut oi).unwrap();
    for (f, i) in out.iter().zip(oi) {
        assert_eq!(f.to_bits(), (i as f64).to_bits());
    }
    assert!(oi.iter().any(|&v| v != 0), "octonions are not associative");
}

#[test]
fn evaluate_errors() {
    let sig = Signature::standard(3).unwrap();
    let a = [0i64; 8];
    let mut stack = [0i64; 16];
    let mut out = [0i64; 8];
    let inv = [Step::Input(0), Step::Inv];
    assert!(matches!(
        evaluate(&sig, &inv, &[&a], &mut stack, &mut out),
        Err(Error::NoValue { .. })
    ));
    let bad = [Step::Mul];
    assert!(matches!(
        evaluate(&sig, &bad, &[&a], &mut stack, &mut out),
        Err(Error::InvalidInput { .. })
    ));
    let mul = [Step::Input(0), Step::Input(0), Step::Mul];
    assert!(evaluate(&sig, &mul, &[&a], &mut stack[..8], &mut out).is_err());
    let big = [i64::MAX; 8];
    assert!(matches!(
        evaluate(&sig, &mul, &[&big], &mut stack, &mut out),
        Err(Error::NoValue { .. })
    ));
}

#[cfg(feature = "exact")]
#[test]
fn big_ratio_agrees_with_ratio() {
    use ricemath_algebras::BigRatio;
    let sig = Signature::standard(3).unwrap();
    let steps = parse("inv(x0)*(x1*x2)");
    let xs: Vec<Vec<Ratio>> = ["1,2,0,1,0,0,3,1", "2,1,1,0,0,-1,0,1", "0,1,1,1,1,0,2,0"]
        .iter()
        .map(|t| ratio_vec(t))
        .collect();
    let want = run_ratio(&steps, &xs).unwrap();
    let xb: Vec<Vec<BigRatio>> = xs
        .iter()
        .map(|v| v.iter().map(|r| BigRatio::from_ratio(*r)).collect())
        .collect();
    let refs: Vec<&[BigRatio]> = xb.iter().map(Vec::as_slice).collect();
    let mut stack = vec![BigRatio::default(); 8 * 4];
    let mut out = vec![BigRatio::default(); 8];
    evaluate(&sig, &steps, &refs, &mut stack, &mut out).unwrap();
    let got: Vec<Ratio> = out.iter().map(|b| b.to_ratio().unwrap()).collect();
    assert_eq!(got, want);
}
