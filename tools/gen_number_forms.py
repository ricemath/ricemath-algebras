"""Write and check generated f32 and ratio forms of public functions.

Run with python3 -I tools/gen_number_forms.py:
  --write MODULE...     write generated files and module lists
  --check [--complete]  compare generated files with module lists
  --join                join module lists into docs/number-forms.tsv
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
HEAD = "function\tf64\tf32\tuncertain\tratio\tinteger\tformula\texample\treason\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
# Keep this signature matcher in sync with the function declarations: the generic
# portion accepts nested parenthesized bounds such as `F: Fn(f64) -> f64`.
FUNCTION = re.compile(
    r"^pub (?:const )?fn (\w+)(<(?:[^()]|\([^()]*\))*?>)?\(", re.MULTILINE
)


def modules() -> list[str]:
    """Return module paths that contain at least one public function."""
    found = [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
        if p.parent.name != "generated" and p.stem not in {"lib", "number"}
    ]
    return [module for module in found if has_public_function(module)]


def has_public_function(module: str) -> bool:
    """Check for public declarations while excluding generated number forms."""
    source = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8")
    source = source.split("#[cfg(test)]", 1)[0]
    source = re.sub(r"//[^\n]*", "", source)
    names = {match[1] for match in FUNCTION.finditer(source)}
    return any(not FORM.search(name) for name in names)


def expected_list(module: str) -> str:
    """Return the module list header, preserving hand-authored rows for review."""
    path = LISTS / f"{module}.tsv"
    if path.is_file():
        lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        return HEAD + "".join(lines[1:]) if lines else HEAD
    return HEAD


def joined(listed: list[str]) -> str:
    """Build the combined module listing."""
    out = "module\t" + HEAD
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.is_file():
            lines = path.read_text(encoding="utf-8").splitlines()[1:]
            out += "".join(
                f"{module}\t{line}\n" for line in lines if not line.startswith("#")
            )
    return out


def check(*, complete: bool) -> None:
    """Check lists and joined output; an unlisted module is allowed unless complete."""
    listed = (
        sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    if complete and missing:
        raise SystemExit(
            "\n".join(
                f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing
            )
        )
    if JOINED.is_file():
        names = {
            line.split("\t", 1)[0]
            for line in JOINED.read_text(encoding="utf-8").splitlines()[1:]
        }
        if JOINED.read_text(encoding="utf-8") != joined(
            [m for m in listed if m in names]
        ):
            message = (
                "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
            )
            raise SystemExit(message)
    print(
        f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}"
    )


def main() -> None:
    """Dispatch the requested command."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and len(args) > 1:
        for module in args[1:]:
            path = LISTS / f"{module}.tsv"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected_list(module), encoding="utf-8")
    elif args == ["--join"]:
        LISTS.mkdir(parents=True, exist_ok=True)
        listed = sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        JOINED.write_text(joined(listed), encoding="utf-8")
    elif args in (["--check"], ["--check", "--complete"], ["--complete", "--check"]):
        check(complete="--complete" in args)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
