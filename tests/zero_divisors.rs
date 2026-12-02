//! Exact oracle replay and independent properties of zero-divisor searches.
#[cfg(test)]
mod common;

use ricemath_algebras::matrix::{is_zero_divisor_pair, two_term_zero_divisors};
use ricemath_algebras::{Error, Float, Signature, cd};

#[test]
fn oracle_rows() {
    let table = common::Table::read_file("../data/zero_divisors.tsv");
    for row in &table.rows {
        let s = common::sig(&row[table.col("sig")]);
        let args = common::int_args(&row[table.col("args")]);
        let result = if row[table.col("function")] == "two_term_zero_divisors" {
            let mut out = [[0_i8; 6]; 4];
            let count = two_term_zero_divisors(&s, &mut out);
            let mut values = vec![i128::try_from(count).unwrap()];
            values.extend(
                out.iter()
                    .take(count.min(4))
                    .flatten()
                    .map(|&x| i128::from(x)),
            );
            Ok(values)
        } else {
            is_zero_divisor_pair(&s, &args[0], &args[1]).map(common::flag)
        };
        let error = &row[table.col("error")];
        match result {
            Ok(values) => {
                assert_eq!(error, "-", "{row:?}");
                for column in ["o", "x"] {
                    assert_eq!(values, common::exact(&row[table.col(column)]), "{row:?}");
                }
            }
            Err(Error::InvalidInput { name, .. }) => {
                assert_eq!(*error, format!("InvalidInput:{name}"));
            }
            Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    assert!(table.rows.len() >= 30);
}

fn elements(s: &Signature, tuple: [i8; 6]) -> (Vec<i64>, Vec<i64>) {
    let [i, j, sign, k, l, t] = tuple;
    let mut a = vec![0; s.dim()];
    let mut b = a.clone();
    a[usize::try_from(i).unwrap()] = 1;
    a[usize::try_from(j).unwrap()] = i64::from(sign);
    b[usize::try_from(k).unwrap()] = 1;
    b[usize::try_from(l).unwrap()] = i64::from(t);
    (a, b)
}

#[test]
fn search_counts_and_every_tuple() {
    for s in [
        Signature::REAL,
        Signature::COMPLEX,
        Signature::QUATERNION,
        Signature::OCTONION,
    ] {
        assert_eq!(two_term_zero_divisors(&s, &mut []), 0);
    }
    let mut previous = 0;
    for s in [
        Signature::SPLIT_COMPLEX,
        Signature::SEDENION,
        Signature::standard(5).unwrap(),
    ] {
        let count = two_term_zero_divisors(&s, &mut []);
        assert!(count > 0);
        assert!(count >= previous);
        previous = count;
        let mut first = [[0; 6]; 4];
        assert_eq!(two_term_zero_divisors(&s, &mut first), count);
        let mut all = vec![[0; 6]; count + 1];
        assert_eq!(two_term_zero_divisors(&s, &mut all), count);
        assert_eq!(&first[..count.min(4)], &all[..count.min(4)]);
        assert_eq!(all[count], [0; 6]);
        assert!(count > 0 && count >= previous);
        previous = count;
        let mut prefix = [[99; 6]; 4];
        assert_eq!(two_term_zero_divisors(&s, &mut prefix), count);
        let mut all = vec![[99; 6]; count + 1];
        assert_eq!(two_term_zero_divisors(&s, &mut all), count);
        assert_eq!(all[count], [99; 6]);
        assert_eq!(&prefix[..count.min(4)], &all[..count.min(4)]);
        for &tuple in all.iter().take(count) {
            let (a, b) = elements(&s, tuple);
            let mut product = vec![0; s.dim()];
            cd::mul(&s, &a, &b, &mut product).unwrap();
            assert!(product.iter().all(|&x| x == 0));
            assert_eq!(is_zero_divisor_pair(&s, &a, &b), Ok(true));
        }
    }
}

fn float_pairs<T: Float>() {
    let s = Signature::SPLIT_COMPLEX;
    let one = T::ONE;
    let minus = -one;
    assert_eq!(
        is_zero_divisor_pair(&s, &[one, one], &[one, minus]),
        Ok(true)
    );
    assert_eq!(
        is_zero_divisor_pair(&s, &[one, one], &[one, one]),
        Ok(false)
    );
    assert_eq!(
        is_zero_divisor_pair(&s, &[T::ZERO; 2], &[one, minus]),
        Ok(false)
    );
    assert!(matches!(
        is_zero_divisor_pair(&s, &[T::MAX; 2], &[T::MAX; 2]),
        Err(Error::NoValue { .. })
    ));
    for (a, b, expected) in [
        ([T::from_f64(f64::NAN), one], [one; 2], "a"),
        ([one; 2], [one, T::from_f64(f64::INFINITY)], "b"),
    ] {
        assert!(
            matches!(is_zero_divisor_pair(&s, &a, &b), Err(Error::InvalidInput { name, .. }) if name == expected)
        );
    }
}

#[test]
fn float_validation_and_pairs() {
    float_pairs::<f32>();
    float_pairs::<f64>();
}
