"""PII detection. See the module docstring of ``banglakit.pii``."""

from collections.abc import Sequence
from typing import Literal, final

from typing_extensions import TypeAlias

_Locale: TypeAlias = Literal["bn-BD", "bn-IN"]
"""Canonical tags; case and ``_`` vs ``-`` are not significant (``"bn_in"`` works)."""

_Kind: TypeAlias = Literal[
    "bd_nid",
    "bd_birth_reg",
    "bd_phone",
    "in_phone",
    "bd_landline",
    "in_landline",
    "aadhaar",
    "pan",
    "bd_passport",
    "in_passport",
    "epic",
    "email",
]
_Confidence: TypeAlias = Literal["low", "medium", "verified"]
_Style: TypeAlias = Literal["label", "remove", "mask"] | str
"""``"label"``, ``"remove"``, ``"mask"``, ``"mask:N"`` or ``"mask:C:N"``."""

@final
class Detection:
    """One identifier found in a text."""

    @property
    def kind(self) -> _Kind: ...
    @property
    def confidence(self) -> _Confidence: ...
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
    def text(self) -> str: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

@final
class Scanner:
    """Finds personal identifiers (bn-BD and bn-IN) in text. Thread-safe."""

    def __new__(
        cls,
        *,
        locale: _Locale = "bn-BD",
        kinds: Sequence[_Kind] | None = None,
        min_confidence: _Confidence = "low",
    ) -> Scanner: ...
    def scan(self, text: str) -> list[Detection]: ...
    def scan_batch(self, texts: Sequence[str], threads: int | None = None) -> list[list[Detection]]: ...
    def redact(self, text: str, *, style: _Style = "label") -> str: ...
    def redact_batch(
        self, texts: Sequence[str], *, style: _Style = "label", threads: int | None = None
    ) -> list[str]: ...
    def detectors(self) -> list[tuple[str, str]]: ...
    @property
    def locale(self) -> _Locale: ...
    @property
    def min_confidence(self) -> _Confidence: ...

def scan(
    text: str,
    *,
    locale: _Locale = "bn-BD",
    kinds: Sequence[_Kind] | None = None,
    min_confidence: _Confidence = "low",
) -> list[Detection]: ...
def scan_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    kinds: Sequence[_Kind] | None = None,
    min_confidence: _Confidence = "low",
    threads: int | None = None,
) -> list[list[Detection]]: ...
def redact(
    text: str,
    *,
    locale: _Locale = "bn-BD",
    kinds: Sequence[_Kind] | None = None,
    min_confidence: _Confidence = "medium",
    style: _Style = "label",
) -> str: ...
def redact_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    kinds: Sequence[_Kind] | None = None,
    min_confidence: _Confidence = "medium",
    style: _Style = "label",
    threads: int | None = None,
) -> list[str]: ...

__all__ = ["Detection", "Scanner", "redact", "redact_batch", "scan", "scan_batch"]
