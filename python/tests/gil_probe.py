"""Print the state of the GIL before and after the import of the package, one fresh process."""

import json
import sys


def state() -> bool:
    """Return True when the GIL is on."""
    return bool(sys._is_gil_enabled())  # noqa: SLF001


def main() -> None:
    """Print the two values as a JSON list."""
    before = state()
    import pyrmathalgebras  # noqa: F401, PLC0415

    print(json.dumps([before, state()]))


if __name__ == "__main__":
    main()
