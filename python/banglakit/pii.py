"""PII detection for Bangladeshi (bn-BD) and Indian (bn-IN) Bengali text.

Every identifier type is a named detector. A :class:`Scanner` runs the
detectors its locale (or ``kinds``) enables and returns :class:`Detection`
objects with a kind, a confidence and the span in the original text. Bengali
digits ০-৯ are recognized without normalizing the text first.

>>> from banglakit.pii import redact, scan
>>> [d.kind for d in scan("মোবাইল ০১৭১২৩৪৫৬৭৮")]
['bd_phone']
>>> redact("মোবাইল ০১৭১২৩৪৫৬৭৮")
'মোবাইল <BD_PHONE>'

Kinds: ``"bd_nid"``, ``"bd_birth_reg"``, ``"bd_phone"``, ``"bd_landline"``,
``"bd_passport"`` (bn-BD default), ``"in_phone"``, ``"in_landline"``, ``"aadhaar"``, ``"pan"``, ``"in_passport"``,
``"epic"`` (bn-IN default) and ``"email"`` (both). ``kinds=None`` uses the
locale's defaults; any kind can be listed explicitly.

Confidence (``"low"`` < ``"medium"`` < ``"verified"``): ``verified`` = checksum
passed (Aadhaar); ``medium`` = a context keyword is near ("NID", "মোবাইল", ...)
or the shape identifies the kind by itself (e-mail, PAN, phone with +880 / +91);
``low`` = shape only. ``scan`` reports every confidence by default, ``redact``
only ``medium`` and up. A :class:`Scanner`'s ``redact`` uses the scanner's own
``min_confidence`` (default ``"low"``).

``style``: ``"label"`` (``<BD_PHONE>``), ``"remove"``, ``"mask"``,
``"mask:N"`` (keep the last N letters/digits) or ``"mask:C:N"`` (mask char C).

``Detection.start``/``end`` index the Python string; ``byte_start``/``byte_end``
index its UTF-8 encoding. Unknown locale, kind, confidence or style raises
``ValueError``; ``threads`` must be between 1 and 4 x the CPU count.
"""

from banglakit._banglakit import pii as _native

Detection = _native.Detection
Scanner = _native.Scanner
redact = _native.redact
redact_batch = _native.redact_batch
scan = _native.scan
scan_batch = _native.scan_batch

__all__ = ["Detection", "Scanner", "redact", "redact_batch", "scan", "scan_batch"]
