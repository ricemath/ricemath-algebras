//! Repository-only audit records and oracle-generator regression checks.

// Given the repair record, when its dispositions are checked, then every
// formerly unchecked statement has evidence and the added guides resolve.
#[test]
fn repair_documentation_is_accounted_for() {
    let report = include_str!("../../docs/sverif/report.md");
    let followups = include_str!("../../docs/sverif/followups.md");
    for prefix in [
        "D2.28", "D2.29", "D2.30", "D2.31", "D2.32", "D2.33", "D2.34", "D2.35", "D3.20", "D3.21",
        "D3.22", "D3.23", "D3.24", "D3.25", "D4.26", "D4.27", "D4.28", "D4.29", "D5.15", "D5.16",
        "D6.9", "D6.10", "D6.11", "D7.9",
    ] {
        let row = report
            .lines()
            .find(|line| line.starts_with(&format!("| `{prefix}` |")))
            .unwrap();
        assert!(!row.contains("SKIPPED"), "{row}");
        let evidence = row.split('|').nth(3).unwrap().trim();
        assert!(evidence.len() > 20, "missing evidence {prefix}");
    }
    assert!(report.contains("F5 —"));
    assert!(report.contains("F6 —"));
    assert!(followups.contains("F5"));
    let index = include_str!("../../docs/guide/index.md");
    for name in [
        "rotation",
        "integral",
        "uncertainty",
        "interval",
        "expression",
        "big",
        "large",
        "fast",
        "octonion_symmetry",
        "zero_divisors",
    ] {
        assert!(index.contains(&format!("`{name}`:")), "{name}");
    }
    for page in [
        "rotation.md",
        "methods/ratio.md",
        "expansion/algebraic-number-coefficients.md",
        "methods/integral.md",
        "methods/uncertainty.md",
        "methods/interval.md",
        "methods/expression.md",
        "methods/large.md",
        "methods/fast.md",
        "methods/octonion_symmetry.md",
        "methods/zero_divisors.md",
    ] {
        assert!(std::path::Path::new("docs").join(page).is_file(), "{page}");
    }
}

// Given independently rechecked findings, when the final grade is read, then
// it is the lowest open grade and every closed finding names executable evidence.
#[test]
fn final_grade_matches_open_findings() {
    let report = include_str!("../../docs/sverif/report.md");
    let followups = include_str!("../../docs/sverif/followups.md");
    let mut lowest = "A";
    let mut findings = 0;
    for row in report.lines().filter(|line| {
        line.strip_prefix("| ")
            .and_then(|tail| tail.as_bytes().get(1))
            .is_some_and(u8::is_ascii_digit)
    }) {
        let columns: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(columns.len(), 7, "{row}");
        let grade = columns[2];
        assert!(["A", "B", "C", "D", "F"].contains(&grade), "{row}");
        match columns[3] {
            "open" | "limit" => {
                lowest = lowest.max(grade);
                assert!(followups.contains(columns[1]), "missing followup: {row}");
            }
            "closed" => {
                assert!(columns[4].contains('`'), "missing command: {row}");
                assert!(columns[4].contains("passed"), "missing result: {row}");
            }
            _ => panic!("unknown finding status: {row}"),
        }
        findings += 1;
    }
    assert!(findings >= 6);
    let line = report.lines().last().unwrap();
    let fields: Vec<_> = line.split_whitespace().collect();
    assert_eq!(fields.len(), 4, "{line}");
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], lowest);
    assert_eq!(fields[2].len(), 10);
    assert_eq!(fields[3].len(), 40);
    assert!(fields[3].bytes().all(|b| b.is_ascii_hexdigit()));
}

// Given numeric and tagged oracle rows, when novelty keys are built, then typed
// fields survive and the caller's rounding still determines numeric equality (F6).
#[test]
fn generator_keys_accept_tagged_arguments() {
    let code = r"
import ast, pathlib, struct
source = pathlib.Path('tools/sverif/fresh_points.py').read_text()
node = next(n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef) and n.name == 'key')
namespace = {}
exec(compile(ast.Module(body=[node], type_ignores=[]), '<novelty-key>', 'exec'), namespace)
key = namespace['key']
a = ['evaluate', 'case', '-', 'angles|1;2', '-']
b = ['evaluate', 'case', '-', 'angles|1.0;2.0', '-']
assert key(a, float) == key(b, float)
b[3] = 'matrix|1;2'
assert key(a, float) != key(b, float)
a[3], b[3] = 'angles|1.00000001', 'angles|1.0'
def f32(v):
    return struct.unpack('f', struct.pack('f', float(v)))[0]
assert key(a, f32) == key(b, f32)
assert key(a, float) != key(b, float)
count = 0
for path in pathlib.Path('tests/fixtures').glob('*.tsv'):
    for line in path.read_text().splitlines():
        if line and not line.startswith(('#', 'function')):
            key(line.split('\t'), float)
            count += 1
assert count > 1000
seen = set()
for path in pathlib.Path('tests/fixtures').glob('*.tsv'):
    lines = [line.split('\t') for line in path.read_text().splitlines() if line and not line.startswith('#')]
    header = lines[0]
    fn = 'function' if 'function' in header else 'fn'
    if fn not in header or 'args' not in header:
        continue
    for row in lines[1:]:
        name, packed = row[header.index(fn)], row[header.index('args')]
        if name == 'hurwitz_mul' and len(packed.split('|')) == 3:
            packed = packed.split('|', 1)[1]
        seen.add((name, key([name, '-', '-', packed], float)[2]))
added = 0
for line in pathlib.Path('tests/sverif/generated/fresh_points.tsv').read_text().splitlines():
    row = line.split('\t')
    if row[0] not in ('family', 'added'):
        continue
    added += 1
    name = {'exact_mul': 'mul_exact', 'interval_mul': 'mul_interval',
            'expression_count': 'bracketing_count', 'big_quotient': 'quotient'}.get(row[1], row[1])
    if name == 'euler_all':
        name = 'from_euler_' + row[2]
    packed = '|'.join(v for v in row[4:19] if v != '-')
    identity = (name, key([name, '-', '-', packed], float)[2])
    assert identity not in seen, identity
    seen.add(identity)
assert added <= 400
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", code])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
