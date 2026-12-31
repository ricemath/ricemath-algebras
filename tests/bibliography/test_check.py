"""Tests of tools/bibliography.py on a sample: python3 -I tests/bibliography/test_check.py."""

import contextlib
import importlib.util
import io
import pathlib
import tempfile
import unittest
from typing import NamedTuple

SPEC = importlib.util.spec_from_file_location(
    "bibliography", pathlib.Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
)
assert SPEC is not None
assert SPEC.loader is not None
TOOL = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(TOOL)


class Result(NamedTuple):
    """Exit code and the two streams of one run."""

    returncode: int
    stdout: str
    stderr: str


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
WORKS = (
    '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\n'
    'title = "T"\nyear = 2000\nchecked = "no"\n'
)
METHODS = "## one\n\n**Definition:** one is 1.\n\n## two\n\n**Source:** a paper.\n"
FUNCS = '["one"]\nkind = "definition"\nmethod = "docs/methods/m.md#one"\n'
TWO = (
    '["two"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#two"\n'
    'refs = [{work = "smith2000", locator = "p. 1", read = "direct", role = "formula"}]\n'
)


def sample(root: pathlib.Path, **changes: str) -> None:
    """Write a small repository and bring its written files up to date."""
    given = {"funcs": FUNCS + TWO, "gaps": "", "first": "", "methods": METHODS, "works": WORKS}
    given.update(changes)
    files = {
        "src/m.rs": RS,
        "docs/bibliography/works.toml": given["works"],
        "docs/bibliography/functions.toml": given["funcs"],
        "docs/methods/m.md": given["methods"],
        "docs/missing-citations.txt": given["gaps"],
        "docs/bibliography/first-gaps.txt": given["first"],
    }
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    run(root, "--write")


def run(root: pathlib.Path, flag: str) -> Result:
    """Run the tool on a sample root, in this process."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = TOOL.main([flag, "--root", str(root)])
    return Result(code, out.getvalue(), err.getvalue())


class CheckTest(unittest.TestCase):
    """Each failure of --check, on a sample."""

    def setUp(self) -> None:
        """Make an empty sample folder."""
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self) -> None:
        """Remove the sample folder."""
        self.tmp.cleanup()

    def fails(self, *words: str) -> None:
        """Assert that --check fails and its message holds each word."""
        r = run(self.root, "--check")
        assert r.returncode == 1, r.stdout + r.stderr
        for w in words:
            assert w in r.stderr

    def test_good_sample_passes(self) -> None:
        """Case: good sample passes."""
        sample(self.root)
        r = run(self.root, "--check")
        assert r.returncode == 0, r.stderr
        assert "2 of 2" in r.stdout

    def test_generated_forms_inherit_plain_citations(self) -> None:
        """Generated forms need no duplicate entry; handwritten forms still do."""
        sample(self.root)
        generated = self.root / "src/generated/m.rs"
        generated.parent.mkdir()
        generated.write_text("pub fn one_ratio() {}\npub fn one_f32() {}\n", encoding="utf-8")
        assert run(self.root, "--check").returncode == 0
        assert "src/generated/m.rs" not in TOOL.outputs(TOOL.Register(self.root))
        (self.root / "src/handwritten.rs").write_text("pub fn one_ratio() {}\n", encoding="utf-8")
        self.fails("one_ratio: no entry")

    def test_function_without_entry_fails_and_is_named(self) -> None:
        """Case: function without entry fails and is named."""
        sample(self.root, funcs=FUNCS)
        self.fails("two: no entry")

    def test_generated_forms_inherit_plain_citations(self) -> None:
        """Generated forms are skipped, while handwritten suffixes still need citations."""
        sample(self.root)
        generated = self.root / "src/generated/m.rs"
        generated.parent.mkdir()
        text = "pub fn one_ratio() {}\npub fn one_f32() {}\n"
        generated.write_text(text, encoding="utf-8")
        assert run(self.root, "--check").returncode == 0
        assert "src/generated/m.rs" not in TOOL.outputs(TOOL.Register(self.root))
        assert generated.read_text(encoding="utf-8") == text
        handwritten = self.root / "src/extra.rs"
        handwritten.write_text(text, encoding="utf-8")
        self.fails("one_ratio: no entry", "one_f32: no entry")

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Case: gap name not in first gaps fails."""
        sample(self.root, funcs=FUNCS, gaps="two\treason\n")
        self.fails("two: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt")

    def test_gap_with_first_gaps_passes(self) -> None:
        """Case: gap with first gaps passes."""
        sample(self.root, funcs=FUNCS, gaps="two\treason\n", first="two\n")
        assert run(self.root, "--check").returncode == 0

    def test_read_none_function_must_be_in_gap_list(self) -> None:
        """Case: read none function must be in gap list."""
        none = TWO.replace('"direct"', '"none"').replace('"p. 1"', '"missing"')
        sample(self.root, funcs=FUNCS + none)
        self.fails("two: not complete")

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Case: complete function in gap list fails."""
        sample(self.root, gaps="two\treason\n", first="two\n")
        self.fails("two: complete but in docs/missing-citations.txt")

    def test_name_not_in_src_fails(self) -> None:
        """Case: name not in src fails."""
        sample(
            self.root,
            funcs=FUNCS
            + TWO
            + '["three"]\nkind = "definition"\nmethod = "docs/methods/m.md#one"\n',
        )
        self.fails("three: not a public function of src/")

    def test_bad_ref_fails(self) -> None:
        """Case: unknown work, via without key, direct ref without locator."""
        cases = (
            (("smith2000", "nobody1999"), "two: ref names the work 'nobody1999'"),
            (('"direct"', '"via"'), "two: a via ref needs `via`"),
            (('"p. 1"', '"missing"'), "two: a direct or via ref needs a locator"),
        )
        for (old, new), msg in cases:
            with self.subTest(msg=msg):
                sample(self.root, funcs=FUNCS + TWO.replace(old, new))
                self.fails(msg)

    def test_missing_heading_fails(self) -> None:
        """Case: missing heading fails."""
        sample(self.root, methods="## one\n\n**Definition:** one is 1.\n")
        self.fails("two: method 'docs/methods/m.md#two' has no heading")

    def test_stale_written_file_fails(self) -> None:
        """Case: stale written file fails."""
        sample(self.root)
        (self.root / "src" / "m.rs").write_text(RS, encoding="utf-8")
        self.fails("src/m.rs: differs from `--write`")

    def test_write_adds_references_and_is_stable(self) -> None:
        """Case: write adds references and is stable."""
        sample(self.root)
        text = (self.root / "src" / "m.rs").read_text(encoding="utf-8")
        assert "/// # References" in text
        assert "docs/methods/m.md#two" in text
        run(self.root, "--write")
        assert (self.root / "src" / "m.rs").read_text(encoding="utf-8") == text

    def test_check_writes_the_made_files_and_does_not_compare_them(self) -> None:
        """Case: works.bib and the bibliography page are made, not compared."""
        sample(self.root)
        bib = self.root / "docs" / "bibliography" / "works.bib"
        page = self.root / "docs" / "pages" / "bibliography.md"
        bib.parent.mkdir(parents=True, exist_ok=True)
        page.parent.mkdir(parents=True, exist_ok=True)
        bib.write_text("old\n", encoding="utf-8")
        page.unlink(missing_ok=True)
        r = run(self.root, "--check")
        assert r.returncode == 0, r.stderr
        assert bib.read_text(encoding="utf-8") != "old\n"
        assert page.is_file()

    def test_spec_citation_may_not_claim_more_than_register(self) -> None:
        """Case: spec citation may not claim more than register."""
        sample(
            self.root,
            funcs=FUNCS + TWO.replace('"direct"', '"none"').replace('"p. 1"', '"missing"'),
            gaps="two\treason\n",
            first="two\n",
        )
        spec = self.root / "spec"
        spec.mkdir()
        (spec / "s.yaml").write_text(
            'citations:\n  - source: "Smith"\n    work: smith2000\n'
            '    locator: "p. 1"\n    read: direct\n',
            encoding="utf-8",
        )
        self.fails("s.yaml: citation of smith2000 says read: direct, more than the register")


if __name__ == "__main__":
    unittest.main()
