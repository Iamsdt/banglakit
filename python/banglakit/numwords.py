"""Spoken-form Bengali for text-to-speech (bn-BD and bn-IN).

Numbers, dates, times, currency, percentages and ID numbers become Bengali
words. Two layers: number functions (:func:`to_words`, :func:`ordinal`,
:func:`year_words`, :func:`digits_words`) and a :class:`Verbalizer` that finds
numbers in running text and replaces them, using named verbalizers that can be
disabled one by one and an :meth:`~Verbalizer.explain` mode.

>>> from banglakit.numwords import to_words, verbalize
>>> to_words(150000)
'এক লাখ পঞ্চাশ হাজার'
>>> to_words(150000, locale="bn-IN")
'এক লক্ষ পঞ্চাশ হাজার'
>>> verbalize("দাম ৳১২.৫০, ১৯৭১ সালে")
'দাম বারো টাকা পঞ্চাশ পয়সা, উনিশশো একাত্তর সালে'

Verbalizers, in the order they are tried: ``"ids"`` (phones and ID numbers,
digit by digit), ``"date"``, ``"time"``, ``"currency"``, ``"percent"``,
``"ordinal"``, ``"year"``, ``"counter"``, ``"range"``, ``"number"``.
E-mail addresses are left unchanged; digits glued to ASCII letters (``MP3``)
too.

Options (``None`` = locale default): ``lakh`` (``"lakh"`` লাখ, bn-BD /
``"lakkho"`` লক্ষ, bn-IN), ``twenty`` (``"bish"`` বিশ, bn-BD / ``"kuri"``
কুড়ি, bn-IN), ``negative`` (``"minus"`` মাইনাস / ``"rin"`` ঋণ), ``time``
(``"minutes"`` দশটা ত্রিশ মিনিট / ``"colloquial"`` সাড়ে দশটা), ``rupee``
(``"taka"`` টাকা, bn-IN / ``"rupi"`` রুপি, bn-BD), ``disable`` (verbalizer
ids). Unknown locale, option value or verbalizer id raises ``ValueError``; an
unknown option name or a wrong value type raises ``TypeError``. Output is NFC.
Conventions and sources: ``docs/numwords.md``.
"""

from banglakit._banglakit import numwords as _native

Replacement = _native.Replacement
Verbalizer = _native.Verbalizer
digits_words = _native.digits_words
ordinal = _native.ordinal
to_words = _native.to_words
verbalize = _native.verbalize
verbalize_batch = _native.verbalize_batch
year_words = _native.year_words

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
