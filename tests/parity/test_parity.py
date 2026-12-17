"""Every parity case either matches csebuetnlp (Mt profile) or is documented in docs/differences.md.

csebuetnlp/normalizer is used only as a black box. Run with bench/.venv/bin/python -m pytest tests/parity
"""
import re
import sys
from pathlib import Path

import pytest

pytestmark = pytest.mark.parity

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "bench"))

normalizer = pytest.importorskip("normalizer", reason="csebuetnlp normalizer not installed")
pytest.importorskip("banglakit.normalize", reason="banglakit not installed")

from banglakit.normalize import Normalizer  # noqa: E402
from compare import read_cases  # noqa: E402

CASES = read_cases()
MT = Normalizer(profile="mt")
DOCUMENTED = set(re.findall(r"^### (\S+)\s*$", (ROOT / "docs" / "differences.md").read_text(encoding="utf-8"), re.M))


def test_cases_loaded():
    assert len(CASES) > 100


@pytest.mark.parametrize("case", CASES, ids=[c["id"] for c in CASES])
def test_parity(case):
    ref = normalizer.normalize(case["input"])
    ours = MT.clean(case["input"])
    if ours != ref:
        assert case["id"] in DOCUMENTED, (
            "%s differs from csebuetnlp and is not in docs/differences.md" % case["id"])
    else:
        assert case["id"] not in DOCUMENTED, "%s now matches; remove it from differences.md" % case["id"]
