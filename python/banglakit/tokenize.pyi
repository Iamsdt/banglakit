"""Bengali sentence and word tokenizer. See the module docstring of ``banglakit.tokenize``."""

from collections.abc import Sequence
from typing import Literal, TypedDict, final

from typing_extensions import TypeAlias, Unpack

_Locale: TypeAlias = Literal["bn-BD", "bn-IN"]
"""Canonical tags; case and ``_`` vs ``-`` are not significant (``"bn_in"`` works)."""

_Newlines: TypeAlias = Literal["paragraph", "line"]
_Kind: TypeAlias = Literal["word", "number", "punct", "url", "email", "emoji", "symbol", "other"]
_RuleId: TypeAlias = Literal[
    "dari",
    "question",
    "period",
    "ellipsis",
    "pipe",
    "closing_quotes",
    "abbreviations",
    "initials",
    "list_numbers",
    "lowercase_next",
    "urls",
    "emails",
    "numbers",
    "emoji",
    "apostrophes",
    "hyphenated",
    "split_scripts",
]

class _Options(TypedDict, total=False):
    """Keyword options of the module functions; ``None`` keeps the default."""

    newlines: _Newlines | None
    punct: bool | None
    abbreviations: Sequence[str] | None
    enable: Sequence[_RuleId] | None
    disable: Sequence[_RuleId] | None

@final
class Token:
    """One word-level token."""

    @property
    def text(self) -> str: ...
    @property
    def kind(self) -> _Kind: ...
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
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

@final
class Tokenizer:
    """Splits Bengali text into sentences and word tokens. Thread-safe."""

    def __new__(
        cls,
        *,
        locale: _Locale = "bn-BD",
        newlines: _Newlines | None = None,
        punct: bool | None = None,
        abbreviations: Sequence[str] | None = None,
        enable: Sequence[_RuleId] | None = None,
        disable: Sequence[_RuleId] | None = None,
    ) -> Tokenizer: ...
    def sentences(self, text: str) -> list[str]: ...
    def words(self, text: str) -> list[str]: ...
    def tokens(self, text: str) -> list[Token]: ...
    def sentences_batch(self, texts: Sequence[str], threads: int | None = None) -> list[list[str]]: ...
    def words_batch(self, texts: Sequence[str], threads: int | None = None) -> list[list[str]]: ...
    def tokens_batch(self, texts: Sequence[str], threads: int | None = None) -> list[list[Token]]: ...
    def rules(self) -> list[tuple[str, str]]: ...
    @property
    def locale(self) -> _Locale: ...

def sentences(text: str, *, locale: _Locale = "bn-BD", **options: Unpack[_Options]) -> list[str]: ...
def words(text: str, *, locale: _Locale = "bn-BD", **options: Unpack[_Options]) -> list[str]: ...
def tokens(text: str, *, locale: _Locale = "bn-BD", **options: Unpack[_Options]) -> list[Token]: ...
def sentences_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[list[str]]: ...
def words_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[list[str]]: ...
def tokens_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[list[Token]]: ...
def abbreviations(*, locale: _Locale = "bn-BD") -> list[str]: ...

__all__ = [
    "Token",
    "Tokenizer",
    "abbreviations",
    "sentences",
    "sentences_batch",
    "tokens",
    "tokens_batch",
    "words",
    "words_batch",
]
