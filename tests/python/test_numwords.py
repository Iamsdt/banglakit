"""Tests for banglakit.numwords."""

import inspect
import sys
import threading
import time

import pytest

import banglakit
from banglakit import numwords
from banglakit.numwords import (
    Replacement,
    Verbalizer,
    digits_words,
    ordinal,
    to_words,
    verbalize,
    verbalize_batch,
    year_words,
)

# ---------------------------------------------------------------- API surface


def test_public_names():
    assert sorted(numwords.__all__) == [
        "Replacement",
        "Verbalizer",
        "digits_words",
        "ordinal",
        "to_words",
        "verbalize",
        "verbalize_batch",
        "year_words",
    ]
    for name in numwords.__all__:
        assert getattr(numwords, name).__doc__
    assert "numwords" in banglakit.__all__


def test_module_attributes():
    assert Verbalizer.__module__ == "banglakit.numwords"
    assert Replacement.__module__ == "banglakit.numwords"
    for f in (to_words, ordinal, year_words, digits_words, verbalize, verbalize_batch):
        assert f.__module__ == "banglakit.numwords"


def test_signatures():
    p = inspect.signature(to_words).parameters
    assert list(p) == ["n", "locale", "lakh", "twenty", "negative"]
    assert p["locale"].kind is inspect.Parameter.KEYWORD_ONLY
    assert p["locale"].default == "bn-BD"
    assert p["lakh"].default is None
    assert list(inspect.signature(ordinal).parameters) == ["n", "locale", "lakh", "twenty", "negative"]
    assert list(inspect.signature(year_words).parameters) == [
        "year",
        "locale",
        "lakh",
        "twenty",
        "negative",
    ]
    assert list(inspect.signature(digits_words).parameters) == ["text", "locale"]
    p = inspect.signature(verbalize).parameters
    assert list(p) == ["text", "locale", "options"]
    assert p["options"].kind is inspect.Parameter.VAR_KEYWORD
    p = inspect.signature(verbalize_batch).parameters
    assert list(p) == ["texts", "locale", "threads", "options"]
    p = inspect.signature(Verbalizer).parameters
    assert list(p) == ["locale", "lakh", "twenty", "negative", "time", "rupee", "disable"]
    assert all(x.kind is inspect.Parameter.KEYWORD_ONLY for x in p.values())


# ------------------------------------------------------------- number words


def test_to_words():
    assert to_words(0) == "শূন্য"
    assert to_words(12_345_678) == "এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর"
    assert to_words(120_000, locale="bn-IN") == "এক লক্ষ কুড়ি হাজার"
    assert to_words(120_000, lakh="lakkho", twenty="kuri") == "এক লক্ষ কুড়ি হাজার"
    assert to_words(-5) == "মাইনাস পাঁচ"
    assert to_words(-5, negative="rin") == "ঋণ পাঁচ"
    assert to_words(10**16 - 1).startswith("নিরানব্বই কোটি")
    assert to_words(-(2**127)).startswith("মাইনাস")


def test_to_words_strings_and_floats():
    assert to_words("3.14") == "তিন দশমিক এক চার"
    assert to_words("১,২৫,০০০") == "এক লাখ পঁচিশ হাজার"
    assert to_words(2.5) == "দুই দশমিক পাঁচ"
    assert to_words(-0.25) == "মাইনাস শূন্য দশমিক দুই পাঁচ"
    for bad in ["1.2.3", "abc", ""]:
        with pytest.raises(ValueError, match="invalid number"):
            to_words(bad)
    for bad_float in [float("nan"), float("inf")]:
        with pytest.raises(ValueError):
            to_words(bad_float)
    with pytest.raises(TypeError):
        to_words(True)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        to_words(None)  # type: ignore[arg-type]
    with pytest.raises(OverflowError):
        to_words(2**130)


def test_ordinal_year_digits():
    assert [ordinal(n) for n in (1, 2, 3, 4, 6, 11)] == [
        "প্রথম",
        "দ্বিতীয়",
        "তৃতীয়",
        "চতুর্থ",
        "ষষ্ঠ",
        "এগারোতম",
    ]
    assert ordinal(20, locale="bn-IN") == "কুড়িতম"
    with pytest.raises(ValueError):
        ordinal(-1)
    assert year_words(1971) == "উনিশশো একাত্তর"
    assert year_words(2025) == "দুই হাজার পঁচিশ"
    with pytest.raises(ValueError):
        year_words(-1)
    assert digits_words("০১৭-১২") == "শূন্য এক সাত এক দুই"


@pytest.mark.parametrize(
    "kwargs",
    [{"locale": "en-US"}, {"lakh": "million"}, {"twenty": "score"}, {"negative": "neg"}],
)
def test_number_option_errors(kwargs):
    with pytest.raises(ValueError):
        to_words(1, **kwargs)


# ---------------------------------------------------------------- verbalize

CASES_BD = [
    ("দাম ৳১২.৫০", "দাম বারো টাকা পঞ্চাশ পয়সা"),
    ("১৯৭১ সালে", "উনিশশো একাত্তর সালে"),
    ("17/12/2026", "সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ"),
    ("২১শে ফেব্রুয়ারি", "একুশে ফেব্রুয়ারি"),
    ("সকাল ১০:৩০", "সকাল দশটা ত্রিশ মিনিট"),
    ("৫০% ছাড়", "পঞ্চাশ শতাংশ ছাড়"),
    ("২য় স্থান", "দ্বিতীয় স্থান"),
    ("১০-১২ জন", "দশ থেকে বারো জন"),
    ("৫টা আম", "পাঁচটা আম"),
    ("মোবাইল ০১৭১২-৩৪৫৬৭৮", "মোবাইল শূন্য এক সাত এক দুই তিন চার পাঁচ ছয় সাত আট"),
    ("ইমেইল rahim12@example.com", "ইমেইল rahim12@example.com"),
    ("MP3", "MP3"),
    ("৯:৪৫ মিনিটে", "নয়টা পঁয়তাল্লিশ মিনিটে"),
    ("৳৫০০ টাকা", "পাঁচশো টাকা"),
    ("২০% শতাংশ", "বিশ শতাংশ"),
    ("১০০%সবাই পাবেন", "একশো শতাংশ সবাই পাবেন"),
    ("সবাই১০০", "সবাই একশো"),
    ("৫০০/- টাকা", "পাঁচশো টাকা"),
    ("৳৫০০/-", "পাঁচশো টাকা"),
]


@pytest.mark.parametrize(("text", "want"), CASES_BD)
def test_verbalize_bd(text, want):
    assert verbalize(text) == want


def test_verbalize_locale_and_options():
    assert verbalize("₹1,200", locale="bn-IN") == "এক হাজার দুইশো টাকা"
    assert verbalize("₹1,200") == "এক হাজার দুইশো রুপি"
    assert verbalize("₹1,200", locale="bn-IN", rupee="rupi") == "এক হাজার দুইশো রুপি"
    assert verbalize("10:30", time="colloquial") == "সাড়ে দশটা"
    assert verbalize("১,০০,০০০", lakh="lakkho") == "এক লক্ষ"
    assert verbalize("17/12/2026", disable=["date"]) == "সতেরো/বারো/দুই হাজার ছাব্বিশ"
    assert verbalize("পৃষ্ঠা ২০", locale="bn-IN") == "পৃষ্ঠা কুড়ি"


def test_unchanged_text_is_same_object():
    s = "বাংলা ভাষা"
    assert verbalize(s) is s
    assert Verbalizer().verbalize(s) is s
    assert verbalize_batch([s])[0] is s


@pytest.mark.parametrize(
    "kwargs",
    [
        {"locale": "en-US"},
        {"time": "noon"},
        {"rupee": "dollar"},
        {"lakh": "x"},
        {"disable": ["nope"]},
    ],
)
def test_verbalize_value_errors(kwargs):
    with pytest.raises(ValueError):
        verbalize("১", **kwargs)
    with pytest.raises(ValueError):
        Verbalizer(**kwargs)


def test_verbalize_type_errors():
    with pytest.raises(TypeError, match="colour"):
        verbalize("১", colour="red")  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="time"):
        verbalize("১", time=5)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        verbalize(b"1")  # type: ignore[arg-type]


@pytest.mark.parametrize("threads", [0, -1, 10_000])
def test_bad_threads(threads):
    with pytest.raises(ValueError, match="threads"):
        verbalize_batch(["১"], threads=threads)


def test_batch_matches_map():
    texts = [f"{i} জন, ৳{i}.{i % 100:02d}, {i % 24}:{i % 60:02d}" for i in range(500)]
    want = [verbalize(t) for t in texts]
    assert verbalize_batch(texts) == want
    assert verbalize_batch(texts, threads=2) == want
    assert Verbalizer().verbalize_batch(texts, threads=1) == want
    assert verbalize_batch([]) == []


# -------------------------------------------------------- Verbalizer object


def test_verbalizer_object():
    v = Verbalizer(locale="bn_in", time="colloquial", disable=["range"])
    assert v.locale == "bn-IN"
    assert v.verbalize("10:30") == "সাড়ে দশটা"
    ids = [i for i, _ in v.verbalizers()]
    assert "range" not in ids
    assert ids[0] == "ids" and ids[-1] == "number"
    assert all(d.endswith(".") for _, d in v.verbalizers())
    assert repr(v).startswith("Verbalizer(locale='bn-IN', verbalizers=['ids', ")
    with pytest.raises(AttributeError):
        v.locale = "bn-BD"  # type: ignore[misc]
    with pytest.raises(TypeError):
        Verbalizer("bn-BD")  # type: ignore[misc]


def test_explain_offsets():
    text = "দাম ৳৫০, ছাড় ১০%"
    found = Verbalizer().explain(text)
    assert [r.verbalizer for r in found] == ["currency", "percent"]
    r = found[0]
    assert text[r.start : r.end] == r.text == "৳৫০"
    assert text.encode()[r.byte_start : r.byte_end].decode() == r.text
    assert r.spoken == "পঞ্চাশ টাকা"
    assert repr(r) == (
        "Replacement(verbalizer='currency', start=4, end=7, byte_start=10, byte_end=19, "
        "text='৳৫০', spoken='পঞ্চাশ টাকা')"
    )
    with pytest.raises(AttributeError):
        r.text = "x"  # type: ignore[misc]
    with pytest.raises(TypeError):
        Replacement()  # type: ignore[call-arg]
    assert r == Verbalizer().explain(text)[0]
    assert hash(r) == hash(Verbalizer().explain(text)[0])


def test_verbalize_batch_releases_gil():
    texts = ["দাম ৳১২.৫০, ১৭/১২/২০২৬ সকাল ১০:৩০, ৫০% ছাড় " * 8] * 20_000
    v = Verbalizer()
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
        v.verbalize_batch(texts)
        after = counter
    finally:
        sys.setswitchinterval(old)
        stop = True
        t.join()
    assert after > before, "the other thread never ran: GIL was held"


def test_shared_verbalizer_across_threads():
    v = Verbalizer()
    texts = [f"৳{i}.৫০ এবং {i}%" for i in range(2_000)]
    want = v.verbalize_batch(texts)
    results = [None] * 6
    errors = []

    def work(i):
        try:
            results[i] = v.verbalize_batch(texts, threads=2) if i % 2 else [v.verbalize(t) for t in texts]
        except Exception as e:  # pragma: no cover
            errors.append(e)

    threads = [threading.Thread(target=work, args=(i,)) for i in range(6)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    assert errors == []
    assert all(r == want for r in results)


def test_price_suffix_explain_covers_slash_dash():
    text = "৳৫০০/- টাকা"
    (r,) = Verbalizer().explain(text)
    assert r.text == text
    assert r.spoken == "পাঁচশো টাকা"


def test_bn_in_spacing_and_price():
    assert verbalize("১০০%সবাই", locale="bn-IN") == "একশো শতাংশ সবাই"
    assert verbalize("₹১,২০০/-", locale="bn-IN") == "এক হাজার দুইশো টাকা"
