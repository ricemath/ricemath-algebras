//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the fixtures are consistent with the helpers, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::Table;
use ricemath_algebras::cd::{mul, norm};
use ricemath_algebras::{Error, Float, Signature};

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_a_value_off_by_a_small_factor() {
    common::replay_float::<f64, _>("mul", |s, a| {
        let v = common::binary(s, &a[0], &a[1], mul::<f64>)?;
        Ok(v.iter().map(|x| x * (1.0 + 1e-12) + 1e-300).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn f32_replay_rejects_a_value_off_by_a_small_factor() {
    common::replay_float::<f32, _>("norm", |s, a| {
        norm(s, &a[0]).map(|v| vec![v * (1.0 + 1e-5) + 1e-30])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_a_missing_error() {
    common::replay_float::<f64, _>("mul", |s, _| Ok(vec![0.0; s.dim()]));
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_an_integer_off_by_one() {
    common::replay_exact("mul", |s, a| {
        let mut v = common::wide(&common::binary(s, &a[0], &a[1], mul::<i64>)?);
        v[0] += 1;
        Ok(v)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_a_wrong_error_name() {
    common::replay_exact("mul", |s, a| {
        common::binary(s, &a[0], &a[1], mul::<i64>)
            .map(|v| common::wide(&v))
            .map_err(|_| Error::InvalidInput {
                name: "zz",
                reason: "x",
            })
    });
}

/// The error of a fixture error field.
fn error_of(field: &str) -> Error {
    match field.strip_prefix("InvalidInput:") {
        Some(name) => Error::InvalidInput {
            name: Box::leak(name.to_string().into_boxed_str()),
            reason: "fixture",
        },
        None => Error::NoValue { reason: "fixture" },
    }
}

/// The key of a row: the signature and the arguments as the helpers parse them.
fn key<V: core::fmt::Debug>(s: &Signature, a: &[Vec<V>]) -> String {
    format!("{s:?}|{a:?}")
}

/// The function names of a fixture file.
fn functions(t: &Table) -> Vec<String> {
    let c = t.col("function");
    let mut f: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    f.sort();
    f.dedup();
    f
}

#[test]
fn exact_fixtures_replay_through_the_helper() {
    let t = Table::read_file("exact.tsv");
    let (cf, cs, ca, ce, co) = (
        t.col("function"),
        t.col("sig"),
        t.col("args"),
        t.col("error"),
        t.col("o"),
    );
    let names = functions(&t);
    assert_eq!(names.len(), 17);
    for f in &names {
        let mut map: HashMap<String, Result<Vec<i128>, Error>> = HashMap::new();
        for r in t.rows.iter().filter(|r| &r[cf] == f) {
            let k = key(&common::sig(&r[cs]), &common::int_args(&r[ca]));
            let v = if r[ce] == "-" {
                Ok(common::exact(&r[co]))
            } else {
                Err(error_of(&r[ce]))
            };
            map.insert(k, v);
        }
        let rep = common::replay_exact(f, |s, a| map[&key(s, a)].clone());
        assert!(rep.rows > 0);
    }
}

fn float_fixtures_replay<T: Float>() -> usize {
    let t = Table::read::<T>();
    let (cf, cs, ca, ce, co) = (
        t.col("function"),
        t.col("sig"),
        t.col("args"),
        t.col("error"),
        t.col("o"),
    );
    let names = functions(&t);
    for f in &names {
        let mut map: HashMap<String, Result<Vec<T>, Error>> = HashMap::new();
        for r in t.rows.iter().filter(|r| &r[cf] == f) {
            let k = key(&common::sig(&r[cs]), &common::float_args::<T>(&r[ca]));
            let v = if r[ce] == "-" {
                Ok(common::nums(&r[co]).into_iter().map(T::from_f64).collect())
            } else {
                Err(error_of(&r[ce]))
            };
            map.insert(k, v);
        }
        let rep = common::replay_float::<T, _>(f, |s, a| map[&key(s, a)].clone());
        assert!(rep.rows > 0);
    }
    names.len()
}

#[test]
fn f64_fixtures_replay_through_the_helper() {
    assert_eq!(float_fixtures_replay::<f64>(), 27);
}

#[test]
fn f32_fixtures_replay_through_the_helper() {
    assert_eq!(float_fixtures_replay::<f32>(), 27);
}
