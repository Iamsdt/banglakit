"""Bengali sentence and word tokenizer, dari (।) aware (bn-BD and bn-IN).

>>> from banglakit.tokenize import sentences, tokens, words
>>> sentences("ডা. রহিম এলেন। আপনি কেমন আছেন?")
['ডা. রহিম এলেন।', 'আপনি কেমন আছেন?']
>>> words("দাম ১,২৫০ টাকা।")
['দাম', '১,২৫০', 'টাকা', '।']
>>> [(t.text, t.kind) for t in tokens("ভালো 👍🏽")]
[('ভালো', 'word'), ('👍🏽', 'emoji')]

Sentences end at ``।`` ``॥`` ``?`` ``!`` ``.`` ``…`` (and ``|`` after Bengali
text); closing quotes and brackets stay with their sentence; ``.`` after an
abbreviation (``ডা.``, ``মো.``, ``Dr.``, see :func:`abbreviations`), an
initial, a decimal or a list number does not end one, nor does anything
inside a URL. A blank line always ends a sentence. Sentences come back
without surrounding whitespace.

Word tokens keep Bengali words intact (ZWJ / ZWNJ, hasanta, nukta, khanda ta,
visarga); numbers with ``,`` / ``.`` (``১,২৫,০০০.৫০``), URLs, e-mail addresses
and emoji sequences are one token each. :class:`Token` kinds: ``"word"``,
``"number"``, ``"punct"``, ``"url"``, ``"email"``, ``"emoji"``, ``"symbol"``,
``"other"``; ``start``/``end`` index the Python string, ``byte_start``/
``byte_end`` its UTF-8 encoding.

Options: ``newlines`` (``"paragraph"`` default: only a blank line splits /
``"line"``: every line break splits), ``punct`` (``True``; ``False`` drops
punctuation tokens), ``abbreviations`` (extra abbreviations, e.g. ``["সহ"]``),
``enable`` / ``disable`` (rule ids: ``"dari"``, ``"question"``, ``"period"``,
``"ellipsis"``, ``"pipe"``, ``"closing_quotes"``, ``"abbreviations"``,
``"initials"``, ``"list_numbers"``, ``"lowercase_next"``, ``"urls"``,
``"emails"``, ``"numbers"``, ``"emoji"``, ``"apostrophes"``, ``"hyphenated"``
(off by default), ``"split_scripts"``). Unknown locale, option value or rule
id raises ``ValueError``; an unknown option name or a wrong value type raises
``TypeError``. Rules, defaults and sources: ``docs/tokenize.md``.
"""

from banglakit._banglakit import tokenize as _native

Token = _native.Token
Tokenizer = _native.Tokenizer
abbreviations = _native.abbreviations
sentences = _native.sentences
sentences_batch = _native.sentences_batch
tokens = _native.tokens
tokens_batch = _native.tokens_batch
words = _native.words
words_batch = _native.words_batch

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
