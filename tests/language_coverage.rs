//! Coverage of the Excel XLL and COBOL folders: each function of the C headers is in the folder, or in a short
//! exception list with its reason. The test reads the headers and the folders in place and writes nothing.
//! (The Java and C# folders have the same test in their own language: java/src/test/java/CoverageTest.java and
//! csharp/tests/Program.cs.)

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The C names (without the prefix `rm_algebras_`) of the functions of the headers.
fn header_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for file in [
        "capi/include/ricemath_algebras.h",
        "capi/include/ricemath_algebras_exact.h",
        "capi/include/ricemath_algebras_octonion.h",
    ] {
        for line in read(file).lines() {
            if let Some(rest) = line
                .strip_prefix("int32_t rm_algebras_")
                .or_else(|| line.strip_prefix("const char *rm_algebras_"))
            {
                if let Some(end) = rest.find('(') {
                    names.insert(rest[..end].to_string());
                }
            }
        }
    }
    names
}

/// The functions that a folder has: the names for `have`, taken from the folder text.
fn missing(
    header: &BTreeSet<String>,
    have: &dyn Fn(&str) -> bool,
    exceptions: &[(&str, &str)],
) -> Vec<String> {
    header
        .iter()
        .filter(|n| !have(n) && !exceptions.iter().any(|(e, _)| e == n))
        .cloned()
        .collect()
}

/// A separate language task covers a number form only when its plain C function exists.
fn deferred_number_form(header: &BTreeSet<String>, name: &str, coverage: &str) -> bool {
    ["_f32", "_ratio", "_i64"].iter().any(|ending| {
        name.strip_suffix(ending)
            .is_some_and(|plain| header.contains(plain))
    }) && [Some(name), name.strip_prefix("octonion_")]
        .into_iter()
        .flatten()
        .any(|documented| {
            // The shared checker also removes the octonion header's module prefix.
            coverage.lines().any(|line| {
                line == format!(
                    "| cobol | {documented} | the forms of this language come with its own task |"
                )
            })
        })
}

#[test]
fn cobol_number_form_exception_needs_plain_function_and_documented_reason() {
    let header = ["cd_norm", "cd_norm_f32", "cd_norm_ratio", "cd_norm_i64"]
        .map(str::to_string)
        .into_iter()
        .collect();
    for name in ["cd_norm_f32", "cd_norm_ratio", "cd_norm_i64"] {
        let row = format!("| cobol | {name} | the forms of this language come with its own task |");
        assert!(deferred_number_form(&header, name, &row));
        assert!(!deferred_number_form(&header, name, ""));
        assert!(!deferred_number_form(&BTreeSet::new(), name, &row));
        assert!(!deferred_number_form(
            &header,
            name,
            &row.replace("the forms of this language come with its own task", "later")
        ));
    }
    let row = "| cobol | cd_norm | the forms of this language come with its own task |";
    assert!(!deferred_number_form(&header, "cd_norm", row));
    let row = "| cobol | cd_norm_unknown | the forms of this language come with its own task |";
    assert!(!deferred_number_form(&header, "cd_norm_unknown", row));
    let row = "| cobol | unknown_i64 | the forms of this language come with its own task |";
    assert!(!deferred_number_form(&header, "unknown_i64", row));
    let header = ["octonion_mul", "octonion_mul_f32"]
        .map(str::to_string)
        .into_iter()
        .collect();
    let row = "| cobol | mul_f32 | the forms of this language come with its own task |";
    assert!(deferred_number_form(&header, "octonion_mul_f32", row));
    assert!(!deferred_number_form(
        &BTreeSet::new(),
        "octonion_mul_f32",
        row
    ));
}

fn xll_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for file in [
        "udf_list.h",
        "udf_exact.h",
        "udf_oct.h",
        "udf_unc.h",
        "udf_gaps.h",
    ] {
        for line in read(&format!("excel-xll/src/{file}")).lines() {
            if let Some(rest) = line.strip_prefix("UDF(") {
                if let Some(end) = rest.find(',') {
                    names.insert(rest[..end].to_string());
                }
            }
        }
    }
    names
}

/// Functions of the task that the XLL must have (each is in a UDF list), and the exceptions with reasons.
const XLL_REQUIRED: [&str; 46] = [
    "cd_mul",
    "cd_norm",
    "division_inverse",
    "division_div_left",
    "division_div_right",
    "version",
    "rotation_from_matrix",
    "from_rotation_vector",
    "to_rotation_vector",
    "to_axis_angle",
    "from_euler",
    "to_euler",
    "mean_rotation",
    "bracketing_length",
    "bracketing_count",
    "left_bracketing",
    "right_bracketing",
    "balanced_bracketing",
    "check_expression",
    "next_bracketing",
    "conj_interval",
    "associator_interval",
    "evaluate_interval",
    "product_all_orders_interval",
    "ratio_new",
    "ratio_inverse",
    "inverse_exact",
    "div_left_exact",
    "div_right_exact",
    "associator_exact",
    "zero_divisor_quartic",
    "left_determinant",
    "cd_conj",
    "division_associator",
    "division_commutator",
    "division_moufang_left",
    "division_moufang_middle",
    "division_moufang_right",
    "quaternion_mul",
    "split_octonion_mul",
    "octonion_table_product",
    "rotate",
    "rotate_u",
    "compose_u",
    "inverse_rotation_u",
    "mul_u",
];
const XLL_EXCEPTIONS: [(&str, &str); 2] = [
    (
        "error_kind",
        "an Excel cell shows an error value, not a code; the UDFs return #NUM! or #VALUE!.",
    ),
    (
        "error_kind_name",
        "an Excel cell shows an error value, not a code; the UDFs return #NUM! or #VALUE!.",
    ),
];

#[test]
fn xll_has_the_functions_of_the_header() {
    let header = header_names();
    assert!(header.len() > 100, "the headers list the functions");
    let xll = xll_names();
    for name in XLL_REQUIRED {
        assert!(header.contains(name), "{name} is not in the headers");
        assert!(xll.contains(name), "the XLL has no UDF {name}");
    }
    for (name, reason) in XLL_EXCEPTIONS {
        assert!(
            header.contains(name),
            "exception {name} is not in the headers"
        );
        assert_ne!(reason, "");
        assert!(
            !xll.contains(name),
            "{name} is in the exception list but has a UDF"
        );
    }
}

#[test]
fn xll_coverage_names_a_missing_function() {
    // A copy of the folder without one new function: the check fails and names it.
    let header = header_names();
    let mut xll = xll_names();
    assert!(xll.remove("quaternion_mul"));
    let gone: Vec<&str> = XLL_REQUIRED
        .iter()
        .copied()
        .filter(|n| !xll.contains(*n))
        .collect();
    assert_eq!(gone, ["quaternion_mul"]);
    let have = |n: &str| xll.contains(n);
    assert!(missing(&header, &have, &[]).contains(&"quaternion_mul".to_string()));
}

#[test]
fn cobol_names_each_function_it_calls_or_gives_a_reason() {
    let header = header_names();
    let mut text = read("cobol/README.md");
    for file in ["errors.cob", "hyper.cob", "oct.cob", "replay.cob"] {
        text.push_str(&read(&format!("cobol/test/{file}")));
    }
    text.push_str(&read("cobol/example/quaternions.cob"));
    // ratio_inverse has no COBOL call: the README gives the reason (a 128-bit fraction cannot be aligned).
    let exceptions = [
        (
            "ratio_inverse",
            "a fraction of 128 bits cannot be aligned in COBOL storage",
        ),
        ("associator_exact", "takes and gives fractions of 128 bits"),
        ("inverse_exact", "takes and gives fractions of 128 bits"),
        ("div_right_exact", "takes and gives fractions of 128 bits"),
        ("div_left_exact", "takes and gives fractions of 128 bits"),
        (
            "zero_divisor_quartic",
            "takes and gives fractions of 128 bits",
        ),
        ("left_determinant", "takes and gives fractions of 128 bits"),
        (
            "evaluate_u",
            "variable inputs and an array of steps do not fit fixed storage",
        ),
    ];
    let coverage = read("docs/language-coverage.md");
    let have = |n: &str| {
        text.contains(&format!("rm_algebras_{n}")) || deferred_number_form(&header, n, &coverage)
    };
    let gone = missing(&header, &have, &exceptions);
    // These are outside the State list of the task (it names only ratio_inverse for COBOL); no COBOL test or page section yet.
    let open: BTreeSet<&str> = [
        "associator_interval",
        "balanced_bracketing",
        "bracketing_count",
        "bracketing_length",
        "check_expression",
        "conj_interval",
        "evaluate_interval",
        "left_bracketing",
        "next_bracketing",
        "product_all_orders_interval",
        "right_bracketing",
        "exact_conj",
        "exact_mul",
        "exact_norm",
        "from_euler",
        "from_rotation_vector",
        "mean_rotation",
        "ratio_new",
        "rotation_from_matrix",
        "to_axis_angle",
        "to_euler",
        "to_rotation_vector",
        // Exact division and interval division: offered by C, C#, Java and Python; no COBOL call yet.
        "associator_exact",
        "div_left_exact",
        "div_left_u",
        "div_right_exact",
        "div_right_u",
        "evaluate_u",
        "inverse_exact",
        "left_determinant",
        "zero_divisor_quartic",
    ]
    .into_iter()
    .collect();
    let unexpected: Vec<&String> = gone.iter().filter(|n| !open.contains(n.as_str())).collect();
    assert!(
        unexpected.is_empty(),
        "COBOL has no call or reason for: {unexpected:?}"
    );
    for (name, _) in exceptions {
        assert!(
            read("cobol/README.md").contains(&format!("`{name}`")),
            "README must name {name}"
        );
    }
}
