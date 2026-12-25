"""Tests of tools/bibliography.py on a small sample tree: python3 -I tests/bibliography/test_check.py."""

import pathlib
import subprocess
import sys
import tempfile
import unittest

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"

RS = """/// Gives one.
///
/// # See also
///
/// [`two`] gives two.
pub fn one() -> i32 {
    1
}

/// Gives two.
///
/// # See also
///
/// [`one`] gives one.
pub fn two() -> i32 {
    2
}
"""
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHODS = "## one\n\n**Definition:** one is 1.\n\n## two\n\n**Source:** a paper.\n"
FUNCS = '["one"]\nkind = "definition"\nmethod = "docs/methods/m.md#one"\n'
TWO = '["two"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#two"\nrefs = [{work = "smith2000", locator = "p. 1", read = "direct", role = "formula"}]\n'


def sample(root: pathlib.Path, funcs: str = FUNCS + TWO, gaps: str = "", first: str = "",
           methods: str = METHODS, works: str = WORKS) -> None:
    """Write a small repository and bring its written files up to date."""
    files = {"src/m.rs": RS, "docs/bibliography/works.toml": works, "docs/bibliography/functions.toml": funcs,
             "docs/methods/m.md": methods, "docs/missing-citations.txt": gaps,
             "docs/bibliography/first-gaps.txt": first}
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    run(root, "--write")


def run(root: pathlib.Path, flag: str) -> subprocess.CompletedProcess:
    """Run the tool on a sample root."""
    return subprocess.run([sys.executable, "-I", str(TOOL), flag, "--root", str(root)],
                          capture_output=True, text=True, check=False)


class CheckTest(unittest.TestCase):
    """Each failure of --check, on a sample."""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def fails(self, *words: str) -> None:
        """Assert that --check fails and its message holds each word."""
        r = run(self.root, "--check")
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        for w in words:
            self.assertIn(w, r.stderr)

    def test_good_sample_passes(self) -> None:
        sample(self.root)
        r = run(self.root, "--check")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("2 of 2", r.stdout)

    def test_function_without_entry_fails_and_is_named(self) -> None:
        sample(self.root, funcs=FUNCS)
        self.fails("two: no entry")

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        sample(self.root, funcs=FUNCS, gaps="two\treason\n")
        self.fails("two: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt")

    def test_gap_with_first_gaps_passes(self) -> None:
        sample(self.root, funcs=FUNCS, gaps="two\treason\n", first="two\n")
        self.assertEqual(run(self.root, "--check").returncode, 0)

    def test_read_none_function_must_be_in_gap_list(self) -> None:
        none = TWO.replace('"direct"', '"none"').replace('"p. 1"', '"missing"')
        sample(self.root, funcs=FUNCS + none)
        self.fails("two: not complete")

    def test_complete_function_in_gap_list_fails(self) -> None:
        sample(self.root, gaps="two\treason\n", first="two\n")
        self.fails("two: complete but in docs/missing-citations.txt")

    def test_name_not_in_src_fails(self) -> None:
        sample(self.root, funcs=FUNCS + TWO + '["three"]\nkind = "definition"\nmethod = "docs/methods/m.md#one"\n')
        self.fails("three: not a public function of src/")

    def test_ref_with_unknown_work_fails(self) -> None:
        sample(self.root, funcs=FUNCS + TWO.replace("smith2000", "nobody1999"))
        self.fails("two: ref names the work 'nobody1999'")

    def test_via_without_via_key_fails(self) -> None:
        sample(self.root, funcs=FUNCS + TWO.replace('"direct"', '"via"'))
        self.fails("two: a via ref needs `via`")

    def test_missing_heading_fails(self) -> None:
        sample(self.root, methods="## one\n\n**Definition:** one is 1.\n")
        self.fails("two: method 'docs/methods/m.md#two' has no heading")

    def test_direct_ref_without_locator_fails(self) -> None:
        sample(self.root, funcs=FUNCS + TWO.replace('"p. 1"', '"missing"'))
        self.fails("two: a direct or via ref needs a locator")

    def test_stale_written_file_fails(self) -> None:
        sample(self.root)
        (self.root / "src" / "m.rs").write_text(RS, encoding="utf-8")
        self.fails("src/m.rs: differs from `--write`")

    def test_write_adds_references_and_is_stable(self) -> None:
        sample(self.root)
        text = (self.root / "src" / "m.rs").read_text(encoding="utf-8")
        self.assertIn("/// # References", text)
        self.assertIn("docs/methods/m.md#two", text)
        run(self.root, "--write")
        self.assertEqual((self.root / "src" / "m.rs").read_text(encoding="utf-8"), text)

    def test_spec_citation_may_not_claim_more_than_register(self) -> None:
        sample(self.root, funcs=FUNCS + TWO.replace('"direct"', '"none"').replace('"p. 1"', '"missing"'),
               gaps="two\treason\n", first="two\n")
        spec = self.root / "spec"
        spec.mkdir()
        (spec / "s.yaml").write_text('citations:\n  - source: "Smith"\n    work: smith2000\n    locator: "p. 1"\n    read: direct\n',
                                     encoding="utf-8")
        self.fails("s.yaml: citation of smith2000 says read: direct, more than the register")


if __name__ == "__main__":
    unittest.main()
