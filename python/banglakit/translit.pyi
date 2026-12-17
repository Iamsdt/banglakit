"""Avro phonetic transliteration. See the module docstring of ``banglakit.translit``."""

from collections.abc import Sequence
from typing import Literal, TypedDict, final

from typing_extensions import TypeAlias, Unpack

_Locale: TypeAlias = Literal["bn-BD", "bn-IN"]
"""Canonical tags; case and ``_`` vs ``-`` are not significant (``"bn_in"`` works)."""

_SegmentKind: TypeAlias = Literal["phonetic", "number", "non_ascii", "url", "email", "verbatim"]

class _Options(TypedDict, total=False):
    """Keyword options of :func:`avro` and :func:`avro_batch`; ``None`` keeps the default."""

    keep_urls: bool | None
    keep_emails: bool | None
    keep_digits: bool | None
    verbatim: bool | None

@final
class Segment:
    """One span of the input, as :meth:`Transliterator.explain` reports it."""

    @property
    def kind(self) -> _SegmentKind: ...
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
        """The span as written."""
    @property
    def output(self) -> str:
        """What it became."""
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

@final
class Transliterator:
    """Converts Avro phonetic (romanized Bengali) to Bengali script. Thread-safe."""

    def __new__(
        cls,
        *,
        locale: _Locale = "bn-BD",
        keep_urls: bool = True,
        keep_emails: bool = True,
        keep_digits: bool = False,
        verbatim: bool = False,
    ) -> Transliterator: ...
    def transliterate(self, text: str) -> str: ...
    def transliterate_batch(self, texts: Sequence[str], threads: int | None = None) -> list[str]: ...
    def explain(self, text: str) -> list[Segment]: ...
    @property
    def locale(self) -> _Locale: ...

def avro(text: str, *, locale: _Locale = "bn-BD", **options: Unpack[_Options]) -> str: ...
def avro_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[str]: ...

__all__ = ["Segment", "Transliterator", "avro", "avro_batch"]
