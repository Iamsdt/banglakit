"""Bengali text normalization.

Every cleanup step is a named rule. A :class:`Normalizer` runs the rules its
profile and options enable, in a fixed order, and can :meth:`~Normalizer.explain`
which rules changed a text.

>>> from banglakit.normalize import Normalizer, clean
>>> clean("বাংলা")
'বাংলা'
>>> n = Normalizer(profile="mt", digits="ascii", urls="token:<URL>")
>>> [rule for rule, _ in n.rules()][:2]
['form', 'khanda_ta']

Profiles: ``"minimal"``, ``"standard"`` (default), ``"mt"``. Options (``None``
keeps the profile's value): ``form``, ``nukta``, ``digits``, ``emails``, ``urls``,
``emoji``, ``punctuation``, ``collapse_whitespace``, ``disable``. An unknown
locale, profile, option value or rule id raises ``ValueError``. An unknown option
name (keyword argument) or a value of the wrong type raises ``TypeError``, as does
a bad ``threads`` type; ``threads`` must be between 1 and 4 x the CPU count.
``clean_batch`` returns the input ``str`` object itself for unchanged items.
"""

from banglakit._banglakit import normalize as _native

Change = _native.Change
Normalizer = _native.Normalizer
clean = _native.clean
clean_batch = _native.clean_batch

__all__ = ["Change", "Normalizer", "clean", "clean_batch"]
