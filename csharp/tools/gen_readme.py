"""Write csharp/README.md. It copies the plain words of each function from java/README.md.

Run from the repository root: python3 -I csharp/tools/gen_readme.py
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
B = "https://github.com/ricemath/ricemath-algebras/"
HEAD = (ROOT / "csharp/tools/head.md").read_text()
TAIL = (ROOT / "csharp/tools/tail.md").read_text()
OCT = (ROOT / "csharp/tools/octonions.md").read_text()


def signatures() -> dict[str, str]:
    """Map the lower-case method name to its C# signature."""
    found: dict[str, str] = {}
    for name in ("Algebras.cs", "Algebras.g.cs", "Octonions.cs"):
        text = (ROOT / "csharp/src" / name).read_text()
        for m in re.finditer(r"^    public static (.+?\b(\w+)\(.*\))$", text, re.MULTILINE):
            found[m.group(2).lower()] = m.group(1)
    return found


def main() -> None:
    """Build the C# README sections from the Java README and the C# signatures."""
    sigs = signatures()
    java = (ROOT / "java/README.md").read_text()
    parts = re.split(r"^### ", java, flags=re.MULTILINE)
    out: list[tuple[str, str]] = []
    for part in parts[1:]:
        head, _, body = part.partition("\n")
        if head.startswith("Functions without") or head == "Unreleased":
            continue
        body = body.split("\n## ")[0].rstrip() + "\n"
        key = head.lower()
        sig = sigs[key]
        found = re.search(r"(\w+)\(", sig)
        assert found is not None, sig
        name = found.group(1)
        body = re.sub(r"^\*\*Java:\*\* .*$", f"**C#:** `{sig}`", body, flags=re.MULTILINE)
        if key == "version":
            body = re.sub(
                r"^\*\*In plain words:\*\*.*$",
                "**In plain words:** Tells you the version of the C library "
                "that the assembly uses.",
                body,
                flags=re.MULTILINE,
            )
        body = body.replace("Java", "C#").replace("or empty when", "or null when")
        out.append((name, body))
    out.sort(key=lambda t: t[0].lower())
    index = "\n".join(f"- [`{n}`](#{n.lower()})" for n, _ in out)
    sections = "\n".join(f"### {n}\n{b}" for n, b in out)
    text = HEAD.replace("{COUNT}", str(len(out))).replace("{INDEX}", index)
    text += "\n" + sections + "\n" + OCT + "\n" + TAIL
    (ROOT / "csharp/README.md").write_text(text)


main()
