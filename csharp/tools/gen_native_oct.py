"""Writes csharp/src/NativeOct.g.cs from capi/include/ricemath_algebras_octonion.h.

Run from the repository root: python3 -I csharp/tools/gen_native_oct.py
"""
import re
import sys
from pathlib import Path

MAP = {
    "size_t": "nuint", "uint64_t": "ulong", "int32_t": "int", "double": "double",
    "int64_t*": "long*", "double*": "double*", "int8_t*": "sbyte*", "uint8_t*": "byte*",
    "size_t*": "nuint*", "uint64_t*": "ulong*", "int32_t*": "int*", "void*": "void*",
    "RmAlgebrasErrorDetail*": "Detail*",
    "RmAlgebrasElementCallback": "delegate* unmanaged<long*, void*, void>",
}


def main() -> int:
    """Write the generated C# declarations and return the exit status."""
    root = Path()
    text = (root / "capi/include/ricemath_algebras_octonion.h").read_text()
    out = [
        ("// Generated from capi/include/ricemath_algebras_octonion.h "
         "by csharp/tools/gen_native_oct.py. Do not edit by hand."),
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.Algebras;",
        "",
        "internal static partial class Native",
        "{",
    ]
    for m in re.finditer(r"^int32_t (rm_algebras_\w+)\(([^)]*)\);", text, re.MULTILINE):
        name, params = m.group(1), m.group(2)
        args = []
        for param in params.split(","):
            decl = param.replace("const ", "").strip()
            decl = re.sub(r"\s*\*\s*", "* ", decl).strip()
            ty, nm = decl.rsplit(" ", 1)
            ty = ty.replace(" ", "")
            nm = {"out": "output", "ctx": "ctx", "callback": "callback", "in": "input"}.get(nm, nm)
            args.append(f"{MAP[ty]} {nm}")
        meth = "".join(w.capitalize() for w in name[len("rm_algebras_"):].split("_"))
        out.append(f'    [LibraryImport(Lib, EntryPoint = "{name}")]')
        out.append(f"    internal static unsafe partial int {meth}({', '.join(args)});")
        out.append("")
    out[-1] = "}"
    (root / "csharp/src/NativeOct.g.cs").write_text("\n".join(out) + "\n")
    return 0


sys.exit(main())
