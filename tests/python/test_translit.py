"""Tests for banglakit.translit."""

import inspect
import sys
import threading
import time

import pytest

import banglakit
from banglakit import translit
from banglakit.translit import Segment, Transliterator, avro, avro_batch

# ---------------------------------------------------------------- API surface


def test_public_names():
    assert sorted(translit.__all__) == ["Segment", "Transliterator", "avro", "avro_batch"]
    for name in translit.__all__:
        assert getattr(translit, name).__doc__
    assert "translit" in banglakit.__all__


def test_module_attributes():
    assert Transliterator.__module__ == "banglakit.translit"
    assert Segment.__module__ == "banglakit.translit"
    for f in (avro, avro_batch):
        assert f.__module__ == "banglakit.translit"


def test_signatures():
    p = inspect.signature(avro).parameters
    assert list(p) == ["text", "locale", "options"]
    assert p["locale"].kind is inspect.Parameter.KEYWORD_ONLY
    assert p["locale"].default == "bn-BD"
    assert p["options"].kind is inspect.Parameter.VAR_KEYWORD
    p = inspect.signature(avro_batch).parameters
    assert list(p) == ["texts", "locale", "threads", "options"]
    assert p["threads"].default is None
    p = inspect.signature(Transliterator).parameters
    assert all(x.kind is inspect.Parameter.KEYWORD_ONLY for x in p.values())
    assert {k: v.default for k, v in p.items()} == {
        "locale": "bn-BD",
        "keep_urls": True,
        "keep_emails": True,
        "keep_digits": False,
        "verbatim": False,
    }


# ---------------------------------------------------------------- conversion


@pytest.mark.parametrize(
    ("text", "want"),
    [
        ("ami", "আমি"),
        ("bangla", "বাংলা"),
        ("bhalo", "ভাল"),
        ("bhalO", "ভালো"),
        ("kemon acho", "কেমন আছ"),
        ("kemon achO", "কেমন আছো"),
        ("amar sOnar bangla", "আমার সোনার বাংলা"),
        ("ami banglay gan gai", "আমি বাংলা\u09df গান গাই"),
        ("kShoma", "ক্ষমা"),
        ("rritu", "ঋতু"),
        ("ut``sob", "উৎসব"),
        ("ba^sh", "বাঁশ"),
        ("du:kho", "দুঃখ"),
        ("ami bangla likhi.", "আমি বাংলা লিখি।"),
        ("10:30", "১০:৩০"),
        ("1.5", "১.৫"),
    ],
)
def test_avro(text, want):
    assert avro(text) == want
    assert avro(text, locale="bn-IN") == want


def test_mixed_input_keeps_url_email_bengali():
    assert avro("ami banglakit use kori https://x.com") == "আমি বাংলাকিত উসে করি https://x.com"
    assert avro("email: a@b.com") == "এমাইলঃ a@b.com"
    assert avro("আমি ami 😀") == "আমি আমি 😀"


def test_options():
    assert avro("x.com", keep_urls=False) == "এক্স।চম"
    assert avro("a@b.com", keep_emails=False) == "আ@ব।চম"
    assert avro("10:30 e", keep_digits=True) == "10:30 এ"
    assert avro("ami {use} kori", verbatim=True) == "আমি use করি"
    assert avro("ami {use}") == "আমি {উসে}"
    assert avro("ami", keep_urls=None) == "আমি"


def test_unchanged_text_is_same_object():
    s = "বাংলা ভাষা ১০:৩০"
    assert avro(s) is s
    assert Transliterator().transliterate(s) is s
    assert avro_batch([s])[0] is s


def test_value_errors():
    with pytest.raises(ValueError, match="locale"):
        avro("ami", locale="en-US")
    with pytest.raises(ValueError, match="locale"):
        Transliterator(locale="xx")
    with pytest.raises(ValueError, match="locale"):
        avro_batch(["ami"], locale="xx")


def test_type_errors():
    with pytest.raises(TypeError, match="colour"):
        avro("ami", colour="red")  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="keep_urls"):
        avro("ami", keep_urls="no")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="verbatim"):
        avro("ami", verbatim=1)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        avro(b"ami")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        Transliterator(keep_digits="yes")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        Transliterator("bn-BD")  # type: ignore[misc]


@pytest.mark.parametrize("threads", [0, -1, 10_000])
def test_bad_threads(threads):
    with pytest.raises(ValueError, match="threads"):
        avro_batch(["ami"], threads=threads)


def test_batch_matches_map():
    texts = [f"ami {i} bar khabo, mail{i}@x.com https://x.com/{i}" for i in range(500)]
    want = [avro(t) for t in texts]
    assert avro_batch(texts) == want
    assert avro_batch(texts, threads=2) == want
    assert Transliterator().transliterate_batch(texts, threads=1) == want
    assert avro_batch(texts, keep_digits=True)[1] == avro(texts[1], keep_digits=True)
    assert avro_batch([]) == []


# ---------------------------------------------------------------- objects


def test_transliterator_object():
    t = Transliterator(locale="bn_in", keep_digits=True, verbatim=True)
    assert t.locale == "bn-IN"
    assert t.transliterate("{x} 10") == "x 10"
    assert repr(t) == (
        "Transliterator(locale='bn-IN', keep_urls=True, keep_emails=True, "
        "keep_digits=True, verbatim=True)"
    )
    with pytest.raises(AttributeError):
        t.locale = "bn-BD"  # type: ignore[misc]


def test_explain():
    text = "আমি ami 10:30 https://x.com"
    segs = Transliterator().explain(text)
    assert [s.kind for s in segs] == ["non_ascii", "phonetic", "number", "phonetic", "url"]
    assert "".join(s.output for s in segs) == avro(text)
    for s in segs:
        assert text[s.start : s.end] == s.text
        assert text.encode()[s.byte_start : s.byte_end].decode() == s.text
    s = segs[1]
    assert (s.start, s.end, s.byte_start, s.byte_end) == (3, 8, 9, 14)
    assert s.output == " আমি "
    assert repr(s) == (
        "Segment(kind='phonetic', start=3, end=8, byte_start=9, byte_end=14, "
        "text=' ami ', output=' আমি ')"
    )
    with pytest.raises(AttributeError):
        s.text = "x"  # type: ignore[misc]
    with pytest.raises(TypeError):
        Segment()  # type: ignore[call-arg]
    assert s == Transliterator().explain(text)[1]
    assert hash(s) == hash(Transliterator().explain(text)[1])
    assert Transliterator().explain("") == []


# ---------------------------------------------------------------- threads


def test_batch_releases_gil():
    texts = ["ami tomake bhalobasi, kemon achO? 10:30 e dekha hobe. " * 8] * 20_000
    t = Transliterator()
    counter = 0
    stop = False

    def spin():
        nonlocal counter
        while not stop:
            counter += 1
            time.sleep(0)

    old = sys.getswitchinterval()
    th = threading.Thread(target=spin)
    th.start()
    try:
        while counter == 0:
            time.sleep(0.001)
        sys.setswitchinterval(100.0)
        before = counter
        t.transliterate_batch(texts)
        after = counter
    finally:
        sys.setswitchinterval(old)
        stop = True
        th.join()
    assert after > before, "the other thread never ran: GIL was held"


def test_shared_transliterator_across_threads():
    t = Transliterator()
    texts = [f"ami {i} ta boi porechi" for i in range(2_000)]
    want = t.transliterate_batch(texts)
    results = [None] * 6
    errors = []

    def work(i):
        try:
            results[i] = t.transliterate_batch(texts, threads=2) if i % 2 else [t.transliterate(x) for x in texts]
        except Exception as e:  # pragma: no cover
            errors.append(e)

    threads = [threading.Thread(target=work, args=(i,)) for i in range(6)]
    for th in threads:
        th.start()
    for th in threads:
        th.join()
    assert errors == []
    assert all(r == want for r in results)
