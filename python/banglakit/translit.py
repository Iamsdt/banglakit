"""Avro phonetic transliteration: romanized Bengali to Bengali script.

Text typed with the Avro phonetic rules ("Banglish") becomes Bengali script.
Only ASCII text is converted: Bengali and other non-ASCII text, URLs and
e-mail addresses are kept as typed; ASCII digits become ০-৯.

>>> from banglakit.translit import avro
>>> avro("ami bangla likhi.")
'আমি বাংলা লিখি।'
>>> avro("ami banglakit use kori https://x.com")
'আমি বাংলাকিত উসে করি https://x.com'
>>> avro("kemon achO? 10:30 e asho")
'কেমন আছো? ১০:৩০ এ আশ'

Avro is a rule transliterator, not a dictionary: ``bhalo`` gives ভাল,
``bhalO`` gives ভালো (capital ``O`` = ো-kar).

Options (keyword arguments, all ``bool``): ``keep_urls`` (default ``True``),
``keep_emails`` (``True``), ``keep_digits`` (``False``: digits become ০-৯),
``verbatim`` (``False``: when ``True``, ``{...}`` spans are copied without the
braces). :meth:`Transliterator.explain` lists the segments (``"phonetic"``,
``"number"``, ``"non_ascii"``, ``"url"``, ``"email"``, ``"verbatim"``). The
locale (``"bn-BD"`` default, ``"bn-IN"``) does not change Avro output. Unknown
locale raises ``ValueError``; an unknown option name or a non-bool value raises
``TypeError``. Rules come from the okkhor crate (MIT); evaluation, deviations
and limits: ``docs/translit.md``.
"""

from banglakit._banglakit import translit as _native

Segment = _native.Segment
Transliterator = _native.Transliterator
avro = _native.avro
avro_batch = _native.avro_batch

__all__ = ["Segment", "Transliterator", "avro", "avro_batch"]
