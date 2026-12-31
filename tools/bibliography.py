"""Bibliography register: check it and write the files made from it (standard library only).

works.bib and the bibliography page are not in git: --check writes them and does not compare them.

python3 -I tools/bibliography.py --check   fail when the register or a written file is wrong
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           "# References" parts, the Sources lines of
                                           docs/pages/functions.md
python3 -I tools/bibliography.py --list    print each public function name of src/

The form is in docs/bibliography/README.md.
"""

import argparse
import pathlib
import re
import sys
import tomllib

DEFAULT_ROOT = pathlib.Path(__file__).resolve().parent.parent
RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
MADE = ("docs/bibliography/works.bib", "docs/pages/bibliography.md")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^{]*>)?\s*(?:where[^{]*)?\{")
FREE_FN = re.compile(r"^pub (?:const )?(?:unsafe )?fn (\w+)")
METHOD = re.compile(r"^    pub (?:const )?(?:unsafe )?fn (\w+)")


def read_text(path: pathlib.Path) -> str:
    """Return the text of a file, or an empty string when it is missing."""
    return path.read_text(encoding="utf-8") if path.is_file() else ""


def public_functions(root: pathlib.Path) -> dict[str, set[str]]:
    """Return each public function name of src/ with the file stems that define it."""
    found: dict[str, set[str]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
<<<<<<< HEAD
        # Generated forms inherit the citation of their plain function.
        if path.is_relative_to(root / "src/generated"):
=======
        # Generated forms inherit the citation of the plain function.
        if "generated" in path.relative_to(root / "src").parts:
>>>>>>> 1067aceda0e6cc214981b488601582a101a68ccb
            continue
        typ = None
        for line in read_text(path).splitlines():
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("}"):
                typ = None
            m = IMPL.match(line)
            if m and " for " not in line:
                typ = m.group(1)
            m = FREE_FN.match(line)
            if m:
                found.setdefault(m.group(1), set()).add(path.stem)
            m = METHOD.match(line)
            if m and typ:
                found.setdefault(f"{typ}::{m.group(1)}", set()).add(path.stem)
    return found


def read_pairs(path: pathlib.Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines (a line with a name only has an empty reason)."""
    out = {}
    for line in read_text(path).splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            out[name.strip()] = reason.strip()
    return out


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"\s", "-", re.sub(r"[^\w\s-]", "", heading.strip().lower()))


def sections(root: pathlib.Path, module: str) -> dict[str, str]:
    """Return the anchor and the text of each heading of docs/methods/<module>.md."""
    out: dict[str, str] = {}
    cur = None
    for line in read_text(root / "docs" / "methods" / f"{module}.md").splitlines():
        m = re.match(r"#{1,6}\s+(.*)", line)
        if m:
            cur = slug(m.group(1))
            out[cur] = ""
        elif cur:
            out[cur] += line + "\n"
    return out


class Register:
    """The register files of one repository."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files under a repository root."""
        self.root = root
        bib = root / "docs" / "bibliography"
        self.works = tomllib.loads(read_text(bib / "works.toml"))
        self.funcs = tomllib.loads(read_text(bib / "functions.toml"))
        self.gaps = read_pairs(root / "docs" / "missing-citations.txt")
        self.first = set(read_pairs(bib / "first-gaps.txt"))
        self.public = public_functions(root)
        self.cache: dict[str, dict[str, str]] = {}

    def module_of(self, name: str, seen: tuple = ()) -> str:
        """Return the method module of an entry (a same-as entry takes it from `of`)."""
        e = self.funcs.get(name, {})
        if e.get("method"):
            return e["method"].split("#")[0].rsplit("/", 1)[-1].removesuffix(".md")
        if e.get("of") and e["of"] not in seen:
            return self.module_of(e["of"], (*seen, name))
        return ""

    def section(self, name: str) -> str | None:
        """Return the text of the method section of an entry, or None."""
        method = self.funcs.get(name, {}).get("method", "")
        if "#" not in method:
            return None
        mod = method.split("#")[0].rsplit("/", 1)[-1].removesuffix(".md")
        if mod not in self.cache:
            self.cache[mod] = sections(self.root, mod)
        return self.cache[mod].get(method.split("#")[1])

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Say whether a function is complete in the sense of docs/bibliography/README.md."""
        e = self.funcs.get(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        text = self.section(name)
        if kind in ("definition", "derived"):
            word = "**Derivation:**" if kind == "derived" else "**Definition:**"
            return text is not None and word in text
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "missing") != "missing"
            and r.get("locator")
            for r in e.get("refs", [])
        )


def check_works(reg: Register) -> list[str]:
    """Return the errors of works.toml."""
    need = ("authors", "title", "year", "checked")
    return [
        f"works.toml [{key}]: needs a kind of {sorted(WORK_KINDS)} and {', '.join(need)}"
        for key, w in reg.works.items()
        if w.get("kind") not in WORK_KINDS or not all(k in w for k in need)
    ]


def check_entries(reg: Register) -> list[str]:
    """Return the errors of the entries of functions.toml."""
    errs: list[str] = []
    for name, e in reg.funcs.items():
        if name not in reg.public:
            errs.append(f"{name}: not a public function of src/; remove its entry")
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as":
            if e.get("of") not in reg.funcs:
                errs.append(f"{name}: same-as needs `of` = the name of an entry")
            continue
        if reg.section(name) is None:
            method = e.get("method", "")
            errs.append(f"{name}: method {method!r} has no heading; write it in docs/methods/")
        for r in e.get("refs", []):
            errs.extend(check_ref(reg, name, r))
    return errs


def check_gaps(reg: Register) -> list[str]:
    """Return the errors of the gap list, of first-gaps.txt and of the entries that they need."""
    errs: list[str] = []
    gap_file = "docs/missing-citations.txt"
    for name in sorted(reg.public):
        done = reg.complete(name)
        if name not in reg.funcs and name not in reg.gaps:
            errs.append(
                f"{name}: no entry; add it to functions.toml or write `{name}<TAB>reason` "
                f"in {gap_file}"
            )
        if done and name in reg.gaps:
            errs.append(f"{name}: complete but in {gap_file}; remove the line")
        if name in reg.funcs and not done and name not in reg.gaps:
            errs.append(f"{name}: not complete; write `{name}<TAB>reason` in {gap_file}")
    for name in sorted(reg.gaps):
        if name not in reg.public:
            errs.append(f"{name}: in {gap_file} but not a public function of src/")
        if name not in reg.first:
            errs.append(f"{name}: in {gap_file} but not in docs/bibliography/first-gaps.txt")
    errs.extend(
        f"{n}: in first-gaps.txt but not a public function of src/"
        for n in sorted(reg.first - set(reg.public))
    )
    return errs


def check(reg: Register) -> list[str]:
    """Return the errors of the register."""
    errs = check_works(reg) + check_entries(reg) + check_gaps(reg) + check_specs(reg)
    errs.extend(
        f"{p}: differs from `--write`; run python3 -I tools/bibliography.py --write"
        for p, text in sorted(outputs(reg).items())
        if p not in MADE and read_text(reg.root / p) != text
    )
    return errs


def check_ref(reg: Register, name: str, r: dict) -> list[str]:
    """Return the errors of one ref of an entry."""
    errs = []
    if r.get("work") not in reg.works:
        errs.append(f"{name}: ref names the work {r.get('work')!r}, which is not in works.toml")
    if r.get("read") not in RANK or r.get("role") not in ROLES:
        errs.append(f"{name}: ref needs read = direct, via or none and a role of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in reg.works:
        errs.append(f"{name}: a via ref needs `via` = the key of the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
        errs.append(f"{name}: a direct or via ref needs a locator that was read")
    return errs


def register_read(reg: Register, work: str) -> int:
    """Return the highest read state of a work in the register."""
    ranks = [
        RANK.get(r.get("read"), 0)
        for e in reg.funcs.values()
        for r in e.get("refs", [])
        if r.get("work") == work
    ]
    return max(ranks, default=0)


def check_specs(reg: Register) -> list[str]:
    """Check that a spec citation with `work:` claims no more than the register."""
    errs = []
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        cur: dict[str, str] = {}
        for line in (*read_text(path).splitlines(), "  - source: end"):
            m = re.match(r"\s+(?:- )?(source|work|read):\s*(\S+)", line)
            if not m:
                continue
            if m.group(1) == "source" and cur.get("work"):
                if cur["work"] not in reg.works:
                    errs.append(f"{path.name}: citation work {cur['work']} is not in works.toml")
                elif RANK.get(cur.get("read", ""), 0) > register_read(reg, cur["work"]):
                    errs.append(
                        f"{path.name}: citation of {cur['work']} says read: {cur['read']}, "
                        "more than the register"
                    )
            if m.group(1) == "source":
                cur = {}
            else:
                cur[m.group(1)] = m.group(2)
    return errs


def label(reg: Register, key: str) -> str:
    """Return `Surname year` of a work."""
    w = reg.works.get(key, {})
    first = (w.get("authors") or ["?"])[0]
    return f"{first.split(',')[0]} {w.get('year', '?')}"


def read_words(reg: Register, r: dict) -> str:
    """Say a read state in plain words."""
    if r.get("read") == "direct":
        return "read directly"
    if r.get("read") == "via":
        return f"read through {label(reg, r.get('via', ''))}"
    return "not read by us"


def ref_line(reg: Register, r: dict) -> str:
    """Return one plain line for a ref."""
    work = str(r.get("work"))
    w = reg.works.get(work, {})
    loc = r.get("locator", "missing")
    return (
        f"{label(reg, work)}, {w.get('title', '?')}; locator {loc}; "
        f"{read_words(reg, r)}; for the {r.get('role')}"
    )


def source_items(reg: Register, name: str) -> list[str]:
    """Return the plain source lines of an entry."""
    e = reg.funcs[name]
    if e.get("kind") == "same-as":
        return [f"same as `{e['of']}`; see the sources of that function"]
    items = [ref_line(reg, r) for r in e.get("refs", [])]
    if e.get("method"):
        items.append(f"method: {e['method']}")
    return items


def rustdoc_block(reg: Register, name: str, indent: str) -> list[str]:
    """Return the `# References` lines of a function."""
    out = [f"{indent}/// # References", f"{indent}///"]
    out.extend(
        f"{indent}/// - " + re.sub(r"^method: (\S+)$", r"method: `\1`", item)
        for item in source_items(reg, name)
    )
    return out


def edit_docs(text: str, reg: Register, stem: str) -> str:
    """Put the References part into the doc comment of each entry function of one file."""
    lines = text.split("\n")
    typ, i = None, 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("}"):
            typ = None
        m = IMPL.match(line)
        if m and " for " not in line:
            typ = m.group(1)
        m = FREE_FN.match(line) or (typ and METHOD.match(line))
        if m:
            name = m.group(1) if line.startswith("pub") else f"{typ}::{m.group(1)}"
            if name in reg.funcs and reg.module_of(name) == stem:
                i = rewrite_block(
                    lines, i, rustdoc_block(reg, name, line[: len(line) - len(line.lstrip())])
                )
        i += 1
    return "\n".join(lines)


def rewrite_block(lines: list[str], fn_at: int, block: list[str]) -> int:
    """Replace the References part above lines[fn_at]; return the new index of the fn line."""
    start = fn_at
    while start > 0 and lines[start - 1].lstrip().startswith(("///", "#[")):
        start -= 1
    end = start
    while end < fn_at and lines[end].lstrip().startswith("///"):
        end += 1
    ind = lines[fn_at][: len(lines[fn_at]) - len(lines[fn_at].lstrip())]
    doc = lines[start:end]
    has = [k for k, d in enumerate(doc) if d.strip() == "/// # References"]
    if has:
        k = has[0]
        stop = next(
            (j for j in range(k + 1, len(doc)) if doc[j].strip().startswith("/// # ")), len(doc)
        )
        if stop == len(doc) and k > 0 and doc[k - 1].strip() == "///":
            k -= 1
        del doc[k:stop]
    see = next((k for k, d in enumerate(doc) if d.strip() == "/// # See also"), None)
    if see is None:
        doc += [f"{ind}///", *block]
    else:
        doc[see:see] = [*block, f"{ind}///"]
    lines[start:end] = doc
    return start + len(doc) + (fn_at - end)


def bib_text(reg: Register) -> str:
    """Return works.bib."""
    out = []
    for key, w in reg.works.items():
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        out.extend((f"@{kind}{{{key},", f"  author = {{{' and '.join(w['authors'])}}},"))
        out.extend((f"  title = {{{w['title']}}},", f"  year = {{{w['year']}}},"))
        for k_toml, k_bib in (
            ("container", "journal" if kind == "article" else "howpublished"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if k_toml in w:
                out.append(f"  {k_bib} = {{{w[k_toml]}}},")
        out.append("}\n")
    return "\n".join(out)


def page_text(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        "Each work below is listed with the functions that use it and whether we read it.",
        "A work that we did not read is not a source of its function: that function stays in",
        "docs/missing-citations.txt until the formula is traced to a source that was read.",
        "",
    ]
    for key, w in reg.works.items():
        out += [
            f"## {label(reg, key)}",
            "",
            f"{', '.join(w['authors'])}. {w['title']} ({w['year']}).",
            f"Publication data checked: {w['checked']}.",
            "",
        ]
        users = [
            (n, r) for n, e in reg.funcs.items() for r in e.get("refs", []) if r.get("work") == key
        ]
        if not users:
            out += ["No function uses this work yet.", ""]
        for n, r in users:
            out.append(f"- `{n}`: {read_words(reg, r)}; locator {r.get('locator', 'missing')}")
        out.append("")
    return "\n".join(out)


def counts(reg: Register) -> tuple[int, int]:
    """Return the number of complete functions and of all public functions."""
    return sum(reg.complete(n) for n in reg.public), len(reg.public)


def functions_page(reg: Register) -> str:
    """Return docs/pages/functions.md with one Sources line in each function section."""
    old = read_text(reg.root / "docs" / "pages" / "functions.md")
    if not old:
        return old
    parts = re.split(r"(?m)^(?=#{2,3} )", old)
    out = []
    for part in parts:
        m = re.match(r"### (\S+)\n", part)
        if m and m.group(1) in reg.public:
            name = m.group(1)
            body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n?", "", part).rstrip("\n")
            text = "; ".join(source_items(reg, name)) if name in reg.funcs else "not yet listed"
            out.append(f"{body}\n\n**Sources:** {text}.\n\n")
        else:
            out.append(part)
    return "".join(out)


def outputs(reg: Register) -> dict[str, str]:
    """Return the text of each written file, by path from the root."""
    out = {
        "docs/bibliography/works.bib": bib_text(reg),
        "docs/pages/bibliography.md": page_text(reg),
    }
    if (reg.root / "docs" / "pages" / "functions.md").is_file():
        out["docs/pages/functions.md"] = functions_page(reg)
    for stem in sorted({reg.module_of(n) for n in reg.funcs} - {""}):
        for path in sorted((reg.root / "src").rglob(f"{stem}.rs")):
<<<<<<< HEAD
            # Generated forms inherit rustdoc from the generator.
            if path.is_relative_to(reg.root / "src/generated"):
=======
            # Only the number-form generator writes generated documentation.
            if "generated" in path.relative_to(reg.root / "src").parts:
>>>>>>> 1067aceda0e6cc214981b488601582a101a68ccb
                continue
            out[str(path.relative_to(reg.root))] = edit_docs(read_text(path), reg, stem)
    return out


def main(argv: list[str]) -> int:
    """Run the command line."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--root", default=str(DEFAULT_ROOT))
    args = ap.parse_args(argv)
    reg = Register(pathlib.Path(args.root))
    if args.list:
        print("\n".join(sorted(reg.public)))
    if args.write:
        for p, text in outputs(reg).items():
            if read_text(reg.root / p) != text:
                (reg.root / p).parent.mkdir(parents=True, exist_ok=True)
                (reg.root / p).write_text(text, encoding="utf-8")
    if args.check:
        for p, text in outputs(reg).items():
            if p in MADE and read_text(reg.root / p) != text:
                (reg.root / p).parent.mkdir(parents=True, exist_ok=True)
                (reg.root / p).write_text(text, encoding="utf-8")
        errs = check(reg)
        for e in errs:
            print(f"bibliography: {e}", file=sys.stderr)
        if errs:
            return 1
        done, total = counts(reg)
        print(f"bibliography: ok, {done} of {total} public functions complete")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
