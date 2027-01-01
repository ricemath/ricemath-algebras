# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits/tables.
"""Check Rust decimal tokens without changing any library arithmetic."""

from __future__ import annotations


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for decimal literals in Rust source."""
    return []


def self_test() -> None:
    """Prove a rounded fraction is refused with its source location."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("fn f() {\n0.3333333333333333\n}", "sample.rs")
    if actual != [expected]:
        message = f"rounded fraction: expected {[expected]!r}, got {actual!r}"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
