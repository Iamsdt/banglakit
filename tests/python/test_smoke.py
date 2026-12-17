import pytest

import banglakit
from banglakit import normalize


def test_version():
    assert banglakit.__version__ == "0.1.0"


def test_locale_default():
    assert normalize.Normalizer().locale == "bn-BD"


@pytest.mark.parametrize(
    ("given", "want"),
    [("bn-BD", "bn-BD"), ("bn_in", "bn-IN"), ("BN-IN", "bn-IN")],
)
def test_locale_canonical(given, want):
    assert normalize.Normalizer(locale=given).locale == want


def test_locale_unknown():
    with pytest.raises(ValueError):
        normalize.Normalizer(locale="en-US")
