# Copyright (c) 2026 Kevin J. Rice
"""Given the conversion functions, when replayed on rotation.tsv, then they match the fixture."""

from pathlib import Path

import pyrmathalgebras as algebra
import pytest
from pyrmathalgebras import _hyper as hyper

FIXTURE = Path(__file__).resolve().parents[2] / "tests/fixtures/rotation.tsv"
EPS = 2.220446049250313e-16


def _rows() -> list[list[str]]:
    lines = FIXTURE.read_text().splitlines()
    return [line.split("\t") for line in lines if not line.startswith("#")]


def _nums(text: str) -> list[float]:
    return [float(x) for x in text.split(";")]


def _same(got: tuple, want: list[float], k: float) -> None:
    sign = -1.0 if got[0] * want[0] < 0 else 1.0
    for g, w in zip(got, want, strict=True):
        assert abs(sign * g - w) <= k * EPS * max(abs(w), 1.0)


def test_from_rotation_vector_and_euler_match_fixture() -> None:
    """Given fixture rows, when converted, then the quaternion is within the row bound."""
    count = 0
    for row in _rows():
        if row[0] == "from_rotation_vector":
            _same(hyper.from_rotation_vector(_nums(row[1])), _nums(row[2]), float(row[5]))
            count += 1
        elif row[0].startswith("from_euler_"):
            _same(hyper.from_euler(_nums(row[1]), row[0][11:]), _nums(row[2]), float(row[5]))
            count += 1
    assert count == 28


def test_mean_rotation_matches_fixture() -> None:
    """Given the mean_rotation row, when called, then the result is within the row bound."""
    row = next(r for r in _rows() if r[0] == "mean_rotation")
    qs, ws = row[1].rsplit("|", 1)[0], row[1].rsplit("|", 1)[1]
    quats = [_nums(q) for q in qs.split("|")]
    _same(hyper.mean_rotation(quats, _nums(ws)), _nums(row[2]), float(row[5]))


def test_round_trips() -> None:
    """Given a quaternion, when converted and back, then it is the same rotation."""
    q = [0.5, 0.5, -0.5, 0.5]
    _same(hyper.rotation_from_matrix(hyper.rotation_to_matrix(q)), q, 16)
    axis, angle = hyper.to_axis_angle(q)
    _same(hyper.from_axis_angle(axis, angle), q, 16)
    _same(hyper.from_rotation_vector(hyper.to_rotation_vector(q)), q, 16)
    angles, locked = hyper.to_euler(q, "zyx")
    assert isinstance(locked, bool)
    if not locked:
        _same(hyper.from_euler(angles, "zyx"), q, 64)


def test_invalid_inputs_raise() -> None:
    """Given invalid input, when called, then the usual Python error is raised."""
    with pytest.raises(ValueError, match=r"order must be|needs 4 numbers"):
        hyper.from_euler([0.1, 0.2, 0.3], "abc")
    with pytest.raises(ValueError, match=r"order must be|needs 4 numbers"):
        hyper.to_axis_angle([1.0, 0.0])
    with pytest.raises(algebra.InvalidInputError):
        hyper.rotation_from_matrix([1.0] * 9)
    with pytest.raises(algebra.InvalidInputError):
        hyper.mean_rotation([[0.0, 0.0, 0.0, 0.0]], [1.0])
