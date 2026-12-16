"""Bengali text normalization. See the module docstring of ``banglakit.normalize``."""

from collections.abc import Sequence
from typing import Literal, TypedDict, final

from typing_extensions import TypeAlias, Unpack

_Locale: TypeAlias = Literal["bn-BD", "bn-IN"]
"""Canonical tags; case and ``_`` vs ``-`` are not significant (``"bn_in"`` works)."""

_Profile: TypeAlias = Literal["minimal", "standard", "mt"]
_Form: TypeAlias = Literal["nfc", "nfkc"]
_NuktaStyle: TypeAlias = Literal["composed", "decomposed"]
_DigitStyle: TypeAlias = Literal["keep", "ascii", "bengali"]
_PunctStyle: TypeAlias = Literal["keep", "standard", "ascii"]
_Replace: TypeAlias = Literal["keep", "remove"] | str
"""``"keep"``, ``"remove"`` or ``"token:<TEXT>"`` (e.g. ``"token:<URL>"``)."""

_RuleId: TypeAlias = Literal[
    "form",
    "khanda_ta",
    "zero_width",
    "sign_order",
    "nukta",
    "email",
    "url",
    "emoji",
    "digits",
    "punctuation",
    "whitespace",
]

class _Options(TypedDict, total=False):
    """Keyword options of :func:`clean` and :func:`clean_batch`; ``None`` keeps the profile value."""

    form: _Form | None
    nukta: _NuktaStyle | None
    digits: _DigitStyle | None
    emails: _Replace | None
    urls: _Replace | None
    emoji: _Replace | None
    punctuation: _PunctStyle | None
    collapse_whitespace: bool | None
    disable: Sequence[_RuleId] | None

@final
class Change:
    """One step of :meth:`Normalizer.explain`: a rule that changed the text."""

    @property
    def rule(self) -> str: ...
    @property
    def before(self) -> str: ...
    @property
    def after(self) -> str: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

@final
class Normalizer:
    """Cleans Bengali text with a fixed, ordered list of named rules. Thread-safe."""

    def __new__(
        cls,
        *,
        locale: _Locale = "bn-BD",
        profile: _Profile = "standard",
        form: _Form | None = None,
        nukta: _NuktaStyle | None = None,
        digits: _DigitStyle | None = None,
        emails: _Replace | None = None,
        urls: _Replace | None = None,
        emoji: _Replace | None = None,
        punctuation: _PunctStyle | None = None,
        collapse_whitespace: bool | None = None,
        disable: Sequence[_RuleId] | None = None,
    ) -> Normalizer: ...
    def clean(self, text: str) -> str: ...
    def clean_batch(self, texts: Sequence[str], threads: int | None = None) -> list[str]: ...
    def explain(self, text: str) -> list[Change]: ...
    def rules(self) -> list[tuple[str, str]]: ...
    @property
    def locale(self) -> _Locale: ...

def clean(
    text: str,
    *,
    locale: _Locale = "bn-BD",
    profile: _Profile = "standard",
    **options: Unpack[_Options],
) -> str: ...
def clean_batch(
    texts: Sequence[str],
    *,
    locale: _Locale = "bn-BD",
    profile: _Profile = "standard",
    threads: int | None = None,
    **options: Unpack[_Options],
) -> list[str]: ...

__all__ = ["Change", "Normalizer", "clean", "clean_batch"]
