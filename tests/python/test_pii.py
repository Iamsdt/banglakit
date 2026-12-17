"""Tests for banglakit.pii.

All identifiers below are constructed test values (the Aadhaar one has a
computed Verhoeff check digit), not real people's numbers.
"""

import inspect
import sys
import threading
import time

import pytest

from banglakit import pii
from banglakit.pii import Detection, Scanner, redact, redact_batch, scan, scan_batch

AADHAAR = "2345 6789 0124"  # 23456789012 + Verhoeff check digit 4
BD_TEXT = "নাম: রহিম, মোবাইল: ০১৭১২-৩৪৫৬৭৮, এনআইডি ১২৩৪৫৬৭৮৯০, ইমেইল rahim@example.com"
IN_TEXT = f"আধার {AADHAAR}, PAN ABCPD1234E, ফোন +91 98765 43210"


def kinds(found):
    return [d.kind for d in found]


# ---------------------------------------------------------------- API surface


def test_public_names():
    assert sorted(pii.__all__) == [
        "Detection",
        "Scanner",
        "redact",
        "redact_batch",
        "scan",
        "scan_batch",
    ]
    for name in pii.__all__:
        assert getattr(pii, name).__doc__


def test_module_attributes():
    assert Detection.__module__ == "banglakit.pii"
    assert Scanner.__module__ == "banglakit.pii"
    for f in (scan, scan_batch, redact, redact_batch):
        assert f.__module__ == "banglakit.pii"


def test_signatures():
    p = inspect.signature(scan).parameters
    assert list(p) == ["text", "locale", "kinds", "min_confidence"]
    assert p["locale"].kind is inspect.Parameter.KEYWORD_ONLY
    assert p["locale"].default == "bn-BD"
    assert p["kinds"].default is None
    assert p["min_confidence"].default == "low"
    p = inspect.signature(scan_batch).parameters
    assert list(p) == ["texts", "locale", "kinds", "min_confidence", "threads"]
    p = inspect.signature(redact).parameters
    assert list(p) == ["text", "locale", "kinds", "min_confidence", "style"]
    assert p["min_confidence"].default == "medium"
    assert p["style"].default == "label"
    p = inspect.signature(redact_batch).parameters
    assert list(p) == ["texts", "locale", "kinds", "min_confidence", "style", "threads"]
    p = inspect.signature(Scanner).parameters
    assert list(p) == ["locale", "kinds", "min_confidence"]
    assert all(x.kind is inspect.Parameter.KEYWORD_ONLY for x in p.values())


def test_scanner_is_frozen_and_keyword_only():
    s = Scanner()
    with pytest.raises(AttributeError):
        s.locale = "bn-IN"  # type: ignore[misc]
    with pytest.raises(TypeError):
        Scanner("bn-BD")  # type: ignore[misc]


def test_detection_is_frozen_and_not_constructible():
    d = scan("01712345678")[0]
    with pytest.raises(AttributeError):
        d.kind = "x"  # type: ignore[misc]
    with pytest.raises(TypeError):
        Detection()  # type: ignore[call-arg]
    assert d == scan("01712345678")[0]
    assert hash(d) == hash(scan("01712345678")[0])
    assert repr(d) == (
        "Detection(kind='bd_phone', confidence='low', start=0, end=11, "
        "byte_start=0, byte_end=11, text='01712345678')"
    )


def test_scanner_repr_and_detectors():
    s = Scanner(locale="bn-IN", kinds=["pan", "aadhaar"], min_confidence="medium")
    assert repr(s) == "Scanner(locale='bn-IN', kinds=['aadhaar', 'pan'], min_confidence='medium')"
    assert [k for k, _ in s.detectors()] == ["aadhaar", "pan"]
    assert all(d.endswith(".") for _, d in s.detectors())
    assert s.locale == "bn-IN"
    assert s.min_confidence == "medium"


# -------------------------------------------------------------------- errors


@pytest.mark.parametrize(
    "kwargs",
    [
        {"locale": "en-US"},
        {"kinds": ["ssn"]},
        {"min_confidence": "high"},
    ],
)
def test_value_errors(kwargs):
    with pytest.raises(ValueError):
        scan("x", **kwargs)
    with pytest.raises(ValueError):
        Scanner(**kwargs)
    with pytest.raises(ValueError):
        redact("x", **kwargs)


def test_bad_style_is_value_error():
    with pytest.raises(ValueError, match="hide"):
        redact("01712345678", style="hide")
    with pytest.raises(ValueError):
        Scanner().redact("x", style="mask:")


def test_type_errors():
    with pytest.raises(TypeError):
        scan(b"x")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        scan("x", kinds="pan")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        scan_batch(["x", 1])  # type: ignore[list-item]


# ---------------------------------------------------------------- behavior


def test_bn_bd_defaults():
    found = scan(BD_TEXT)
    assert kinds(found) == ["bd_phone", "bd_nid", "email"]
    assert [d.confidence for d in found] == ["medium", "medium", "medium"]
    assert found[0].text == "০১৭১২-৩৪৫৬৭৮"


def test_offsets_slice_python_strings():
    for d in scan(BD_TEXT):
        assert BD_TEXT[d.start : d.end] == d.text
        assert BD_TEXT.encode()[d.byte_start : d.byte_end].decode() == d.text


def test_bn_in_defaults():
    found = scan(IN_TEXT, locale="bn-IN")
    assert kinds(found) == ["aadhaar", "pan", "in_phone"]
    assert found[0].confidence == "verified"
    assert "aadhaar" not in kinds(scan(IN_TEXT))


def test_explicit_kinds():
    assert kinds(scan(IN_TEXT, kinds=["pan"])) == ["pan"]
    assert kinds(scan(BD_TEXT, locale="bn-IN", kinds=["bd_phone"])) == ["bd_phone"]
    assert scan(BD_TEXT, kinds=[]) == []


def test_min_confidence():
    assert kinds(scan("01712345678")) == ["bd_phone"]
    assert scan("01712345678", min_confidence="medium") == []
    assert kinds(scan("মোবাইল 01712345678", min_confidence="medium")) == ["bd_phone"]


def test_landlines():
    found = scan("ফোন: ০২-৯৫৬৭৮৯০")
    assert [(d.kind, d.confidence, d.text) for d in found] == [
        ("bd_landline", "medium", "০২-৯৫৬৭৮৯০")
    ]
    assert kinds(scan("+880 31 2345678")) == ["bd_landline"]
    assert redact("ফ্যাক্স ০২-৯৫৬৭৮৯০") == "ফ্যাক্স <BD_LANDLINE>"
    found = scan("ফোন: ০৩৩-২৪১২ ৩৪৫৬", locale="bn-IN")
    assert [(d.kind, d.confidence) for d in found] == [("in_landline", "medium")]
    assert redact("ফোন: ০৩৩-২৪১২ ৩৪৫৬", locale="bn-IN") == "ফোন: <IN_LANDLINE>"
    # Dates, ranges, mobiles are not landlines.
    for text in ["১২-০৩-২০২৪", "০৫-১২-২০২৪", "১৫-২০", "২০২৪"]:
        assert scan(text) == [], text
    assert kinds(scan("ফোন ০১৭১২-৩৪৫৬৭৮")) == ["bd_phone"]
    assert "bd_landline" in [k for k, _ in Scanner().detectors()]
    assert "in_landline" in [k for k, _ in Scanner(locale="bn-IN").detectors()]


def test_redact_styles():
    text = "মোবাইল ০১৭১২৩৪৫৬৭৮"
    assert redact(text) == "মোবাইল <BD_PHONE>"
    assert redact(text, style="remove") == "মোবাইল "
    assert redact(text, style="mask:4") == "মোবাইল *******৫৬৭৮"
    assert redact(text, style="mask:#:0") == "মোবাইল ###########"
    assert redact("01712345678") == "01712345678", "low confidence kept by default"
    assert redact("01712345678", min_confidence="low") == "<BD_PHONE>"


def test_redact_returns_same_object_when_unchanged():
    text = "কিছু নেই"
    assert redact(text) is text


def test_scanner_methods_match_functions():
    s = Scanner(locale="bn-IN")
    assert s.scan(IN_TEXT) == scan(IN_TEXT, locale="bn-IN")
    assert s.redact(IN_TEXT) == redact(IN_TEXT, locale="bn-IN", min_confidence="low")


# ------------------------------------------------------------------- batches


def test_batches_match_single():
    texts = [f"মোবাইল ০১৭১২৩৪{i:04d} নং {i}" for i in range(3_000)]
    want = [scan(t) for t in texts]
    assert scan_batch(texts) == want
    assert scan_batch(texts, threads=2) == want
    assert Scanner().scan_batch(texts, threads=1) == want
    red = [redact(t) for t in texts]
    assert redact_batch(texts) == red
    assert Scanner(min_confidence="medium").redact_batch(texts, threads=2) == red
    assert scan_batch([]) == []
    assert redact_batch([]) == []


@pytest.mark.parametrize("threads", [0, -1])
def test_bad_threads(threads):
    with pytest.raises(ValueError, match="threads"):
        scan_batch(["x"], threads=threads)


def test_scan_batch_releases_gil():
    texts = ["মোবাইল ০১৭১২৩৪৫৬৭৮ এবং এনআইডি ১২৩৪৫৬৭৮৯০ " * 8] * 50_000
    s = Scanner()
    counter = 0
    stop = False

    def spin():
        nonlocal counter
        while not stop:
            counter += 1
            time.sleep(0)

    old = sys.getswitchinterval()
    t = threading.Thread(target=spin)
    t.start()
    try:
        while counter == 0:
            time.sleep(0.001)
        sys.setswitchinterval(100.0)
        before = counter
        s.scan_batch(texts)
        after = counter
    finally:
        sys.setswitchinterval(old)
        stop = True
        t.join()
    assert after > before


def test_shared_scanner_across_threads():
    s = Scanner()
    texts = [f"মোবাইল ০১৭১২৩৪{i:04d}" for i in range(2_000)]
    want = s.scan_batch(texts)
    results = [None] * 6
    errors = []

    def work(i):
        try:
            results[i] = s.scan_batch(texts, threads=2) if i % 2 else [s.scan(t) for t in texts]
        except Exception as e:  # pragma: no cover
            errors.append(e)

    threads = [threading.Thread(target=work, args=(i,)) for i in range(6)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    assert errors == []
    assert all(r == want for r in results)
