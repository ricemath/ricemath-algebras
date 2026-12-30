"""Print the state of the GIL before and after the import of the package, one fresh process."""

import importlib
import json
import sys


def state() -> bool:
    """Return True when the GIL is on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Print the two values as a JSON list."""
    before = state()
    importlib.import_module("pyrmathalgebras")

    print(json.dumps([before, state()]))


if __name__ == "__main__":
    main()
