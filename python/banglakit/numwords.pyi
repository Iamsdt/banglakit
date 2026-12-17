"""Spoken-form Bengali numbers. See the module docstring of ``banglakit.numwords``."""

from collections.abc import Sequence
from typing import Literal, TypedDict, final

from typing_extensions import TypeAlias, Unpack

_Locale: TypeAlias = Literal["bn-BD", "bn-IN"]
"""Canonical tags; case and ``_`` vs ``-`` are not significant (``"bn_in"`` works)."""

_Lakh: TypeAlias = Literal["lakh", "lakkho", "লাখ", "লক্ষ"]
_Twenty: TypeAlias = Literal["bish", "kuri", "বিশ", "কুড়ি"]
_Negative: TypeAlias = Literal["minus", "rin", "মাইনাস", "ঋণ"]
_TimeStyle: TypeAlias = Literal["minutes", "colloquial"]
_Rupee: TypeAlias = Literal["taka", "rupi", "টাকা", "রুপি"]
_VerbalizerId: TypeAlias = Literal[
    "ids",
    "date",
    "time",
    "currency",
    "percent",
    "ordinal",
    "year",
    "counter",
    "range",
    "number",
]

class _Options(TypedDict, total=False):
    """Keyword options of :func:`verbalize` and :func:`verbalize_batch`; ``None`` keeps the default."""

    lakh: _Lakh | None
    twenty: _Twenty | None
    negative: _Negative | None
    time: _TimeStyle | None
    rupee: _Rupee | None
    disable: Sequence[_VerbalizerId] | None

@final
class Replacement:
    """One span :meth:`Verbalizer.explain` replaced."""

    @property
    def verbalizer(self) -> _VerbalizerId: ...
    @property
    def start(self) -> int:
        """Start index in the Python string (code points)."""
    @property
    def end(self) -> int:
        """End index (exclusive) in the Python string."""
    @property
    def byte_start(self) -> int:
        """Start offset in the UTF-8 encoding."""
    @property
    def byte_end(self) -> int:
        """End offset (exclusive) in the UTF-8 encoding."""
    @property
    def text(self) -> str:
        """The replaced text, as written."""
    @property
    def spoken(self) -> str:
        """What it was replaced with."""
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

@final
class Verbalizer:
    """Replaces numbers in Bengali text with Bengali words (for TTS). Thread-safe."""

    def __new__(
        cls,
        *,
        locale: _Locale = "bn-BD",
        lakh: _Lakh | None = None,
        twenty: _Twenty | None = None,
        negative: _Negative | None = None,
        time: _TimeStyle | None = None,
        rupee: _Rupee | None = None,
        disable: Sequence[_VerbalizerId] | None = None,
    ) -> Verbalizer: ...
    def verbalize(self, text: str) -> str: ...
    def verbalize_batch(self, texts: Sequence[str], threads: int | None = None) -> list[str]: ...
    def explain(self, text: str) -> list[Replacement]: ...
    def verbalizers(self) -> list[tuple[str, str]]: ...
    @property
    def locale(self) -> _Locale: ...

def to_words(
    n: int | float | str,
    *,
    locale: _Locale = "bn-BD",
    lakh: _Lakh | None = None,
    twenty: _Twenty | None = None,
    negative: _Negative | None = None,
) -> str: ...
def ordinal(
    n: int,
    *,
    locale: _Locale = "bn-BD",
    lakh: _Lakh | None = None,
    twenty: _Twenty | None = None,
    negative: _Negative | None = None,
) -> str: ...
def year_words(
    year: int,
    *,
    locale: _Locale = "bn-BD",
    lakh: _Lakh | None = None,
    twenty: _Twenty | None = None,
    negative: _Negative | None = None,
) -> str: ...
def digits_words(text: str, *, locale: _Locale = "bn-BD") -> str: ...
def verbalize(text: str, *, locale: _Locale = "bn-BD", **options: Unpack[_Options]) -> str: ...
def verbalize_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[str]: ...

__all__ = [
    "Replacement",
    "Verbalizer",
    "digits_words",
    "ordinal",
    "to_words",
    "verbalize",
    "verbalize_batch",
    "year_words",
]
