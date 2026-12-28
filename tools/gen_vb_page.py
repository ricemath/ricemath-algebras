"""Write vb/README.md. It copies the plain words of each function from csharp/README.md.

Run from the repository root: python3 -I tools/gen_vb_page.py
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
CS = (ROOT / "csharp/README.md").read_text()
LANGS = next(ln for ln in CS.splitlines() if ln.startswith("**Languages:**"))
FOOTER = CS[CS.index("---\n**[justanyone.com]") :]
SIMPLE = {
    "double": "Double", "sbyte": "SByte", "float": "Single", "long": "Long", "ulong": "ULong",
    "int": "Integer", "uint": "UInteger", "bool": "Boolean", "string": "String", "byte": "Byte",
    "nuint": "UIntPtr", "void": "", "Int128": "Int128",
}


def vb_type(t: str) -> str:
    """Convert a C# type to the Visual Basic type."""
    t = t.strip()
    nullable = t.endswith("?")
    t = t.rstrip("?")
    span = re.fullmatch(r"(?:ReadOnly)?Span<(.+)>", t)
    if span:
        return vb_type(span.group(1)) + "()"
    if t.endswith("[]"):
        return vb_type(t[:-2]) + "()"
    if t.startswith("(") and t.endswith(")"):
        return t
    return SIMPLE.get(t, t) + ("?" if nullable else "")


def split_args(s: str) -> list[str]:
    """Split an argument list at the commas outside brackets."""
    out, depth, cur = [], 0, ""
    for ch in s:
        depth += ch in "<(["
        depth -= ch in ">)]"
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def vb_signature(sig: str) -> str:
    """Convert `Ret Name(Type a, ...)` to a Visual Basic declaration."""
    m = re.fullmatch(r"(.+?)\s+(\w+)\((.*)\)", sig)
    assert m, sig
    ret, name, args = m.groups()
    params = []
    for arg in split_args(args):
        clean = re.sub(r"\s*=\s*.*$", "", arg)
        t, _, n = clean.rpartition(" ")
        params.append(f"{n} As {vb_type(t)}")
    r = vb_type(ret)
    plist = ", ".join(params)
    return f"Function {name}({plist}) As {r}" if r else f"Sub {name}({plist})"


def main() -> None:
    """Build the page."""
    funcs = CS[CS.index("\n## Functions") : CS.index("\n## Rotations, intervals")]
    parts = re.split(r"^### ", funcs, flags=re.MULTILINE)[1:]
    secs, rows = [], []
    for part in parts:
        head, _, body = part.partition("\n")
        if not re.fullmatch(r"\w+", head) or head == "Exact":
            continue
        plain = re.search(r"^\*\*In plain words:\*\*[^\n]*(?:\n(?!\n)[^\n]*)*", body, re.MULTILINE)
        sig = re.search(r"^\*\*C#:\*\* `(.+)`$", body, re.MULTILINE)
        if not plain or not sig:
            continue
        inputs = re.search(r"^\*\*Inputs:\*\*\n(?:- .*\n?)+", body, re.MULTILINE)
        res = re.search(r"^\*\*Result:\*\*[^\n]*", body, re.MULTILINE)
        vb_sig = vb_signature(sig.group(1))
        text = f"### {head}\n\n{plain.group(0).strip()}\n\n**Visual Basic:** `{vb_sig}`\n"
        if inputs:
            text += "\n" + inputs.group(0).rstrip() + "\n"
        if res:
            text += "\n" + res.group(0).strip() + "\n"
        text += (
            "\n**It fails when:** the library rejects an input."
            " The method throws `AlgebrasException`.\n"
        )
        secs.append(text)
        first = re.split(r"(?<=[.!?])\s", plain.group(0).replace("**In plain words:** ", ""))[0]
        rows.append(f"| [`{head}`](#{head.lower()}) | {first.replace('|', '/')} |")
    head_md = (ROOT / "tools/vb_page_head.md").read_text().replace("@LANGS@", LANGS)
    page = (
        head_md
        + f"\nThe assembly has `{len(secs)}` methods.\n\n| Method | What it does |\n| --- | --- |\n"
        + "\n".join(rows)
        + "\n\n"
        + "\n".join(secs)
        + (ROOT / "tools/vb_page_tail.md").read_text()
        + FOOTER
    )
    (ROOT / "vb/README.md").write_text(page)


if __name__ == "__main__":
    main()
