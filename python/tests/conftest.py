# Copyright (c) 2026 Kevin J. Rice
"""Make the source tree importable when the tests run without PYTHONPATH."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
