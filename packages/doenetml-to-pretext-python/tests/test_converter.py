"""Snapshot tests for DoenetML to PreTeXt converter."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from doenetml_to_pretext import (
    convert_doenetml_to_pretext,
    convert_multiple_doenetml_to_pretext,
)
from doenetml_to_pretext.exceptions import ConversionError


def _load_snapshots() -> dict[str, dict[str, object]]:
    snapshots_file = Path(__file__).parent / "snapshots" / "test_converter.json"
    with snapshots_file.open("r", encoding="utf-8") as f:
        return json.load(f)


SNAPSHOTS = _load_snapshots()


@pytest.mark.parametrize(
    "case_name",
    ["simple_conversion", "conversion_with_math", "conversion_wraps_in_article"],
)
def test_converter_snapshots(case_name: str):
    """Compare conversion output against approved snapshots."""
    case = SNAPSHOTS[case_name]
    result = convert_doenetml_to_pretext(case["input"])
    assert result == case["expected"]


def test_malformed_xml_raises_conversion_error():
    """Malformed XML should raise ConversionError, not crash with an unhandled exception."""
    with pytest.raises(ConversionError):
        convert_doenetml_to_pretext("<<<not valid xml at all>>>")


# The converter runs on the cells core by default. Strict, so the test fails
# once the cells core passes it, and the mark goes.
@pytest.mark.xfail(
    strict=True,
    reason="#2952: on the cells core, an xref's target id is undefined "
    "(doenet-id-undefined, not fragment0-doenet-id-1)",
)
def test_convert_multiple_snapshots():
    """Compare convert_multiple output against approved snapshots."""
    case = SNAPSHOTS["convert_multiple_with_refs"]
    results = convert_multiple_doenetml_to_pretext(case["input"])
    assert results == case["expected"]
