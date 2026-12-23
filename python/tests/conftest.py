# Copyright (c) 2026 Kevin J. Rice
"""Make the source tree importable when the tests run without PYTHONPATH.

The wheel step (PYRMATHALGEBRAS_WHEEL=1) tests the installed wheel, so the
source folder is not put on the path there.
"""

import os
import sys
from pathlib import Path

if os.environ.get("PYRMATHALGEBRAS_WHEEL") != "1":
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
