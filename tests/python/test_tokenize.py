"""Tests for banglakit.tokenize."""

import inspect
import threading

import pytest

import banglakit
from banglakit import tokenize
from banglakit.tokenize import (
    Token,
    Tokenizer,
    abbreviations,
    sentences,
    sentences_batch,
    tokens,
    tokens_batch,
    words,
    words_batch,
)

LOCALES = ["bn-BD", "bn-IN"]

# ---------------------------------------------------------------- API surface


def test_public_names():
    assert sorted(tokenize.__all__) == [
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
    for name in tokenize.__all__:
        assert getattr(tokenize, name).__doc__
    assert "tokenize" in banglakit.__all__


def test_module_attributes():
    assert Tokenizer.__module__ == "banglakit.tokenize"
    assert Token.__module__ == "banglakit.tokenize"
    for f in (sentences, words, tokens, sentences_batch, words_batch, tokens_batch, abbreviations):
        assert f.__module__ == "banglakit.tokenize"


def test_signatures():
    for f in (sentences, words, tokens):
        p = inspect.signature(f).parameters
        assert list(p) == ["text", "locale", "options"]
        assert p["locale"].kind is inspect.Parameter.KEYWORD_ONLY
        assert p["locale"].default == "bn-BD"
        assert p["options"].kind is inspect.Parameter.VAR_KEYWORD
    for f in (sentences_batch, words_batch, tokens_batch):
        p = inspect.signature(f).parameters
        assert list(p) == ["texts", "locale", "threads", "options"]
        assert p["threads"].default is None
    p = inspect.signature(Tokenizer).parameters
    assert list(p) == ["locale", "newlines", "punct", "abbreviations", "enable", "disable"]
    assert all(x.kind is inspect.Parameter.KEYWORD_ONLY for x in p.values())
    assert list(inspect.signature(abbreviations).parameters) == ["locale"]


# ------------------------------------------------------------------ sentences


@pytest.mark.parametrize("locale", LOCALES)
def test_sentences(locale):
    text = "ডা. মো. রহিম ঢাকায় এসেছেন। তিনি বললেন, “আমি ভালো আছি।” আপনি কেমন আছেন?"
    assert sentences(text, locale=locale) == [
        "ডা. মো. রহিম ঢাকায় এসেছেন।",
        "তিনি বললেন, “আমি ভালো আছি।”",
        "আপনি কেমন আছেন?",
    ]
    assert sentences("ড. অমর্ত্য সেন ৩.১৪ বললেন। শেষ", locale=locale) == [
        "ড. অমর্ত্য সেন ৩.১৪ বললেন।",
        "শেষ",
    ]
    assert sentences("", locale=locale) == []
    assert sentences("  \n ", locale=locale) == []


def test_sentence_options():
    text = "প্রথম লাইন\nদ্বিতীয় লাইন\n\nনতুন অনুচ্ছেদ"
    assert sentences(text) == ["প্রথম লাইন\nদ্বিতীয় লাইন", "নতুন অনুচ্ছেদ"]
    assert sentences(text, newlines="line") == ["প্রথম লাইন", "দ্বিতীয় লাইন", "নতুন অনুচ্ছেদ"]
    assert sentences("সে গেল… আর এল না।") == ["সে গেল…", "আর এল না।"]
    assert sentences("সে গেল… আর এল না।", disable=["ellipsis"]) == ["সে গেল… আর এল না।"]
    assert sentences("সহ. সভাপতি এলেন।") == ["সহ.", "সভাপতি এলেন।"]
    assert sentences("সহ. সভাপতি এলেন।", abbreviations=["সহ"]) == ["সহ. সভাপতি এলেন।"]
    assert sentences("সহ. সভাপতি এলেন।", abbreviations=["সহ."]) == ["সহ. সভাপতি এলেন।"]
    assert sentences("a | b", newlines=None) == ["a | b"]


# ---------------------------------------------------------------------- words


@pytest.mark.parametrize("locale", LOCALES)
def test_words(locale):
    assert words("আমি বাংলায় গান গাই।", locale=locale) == ["আমি", "বাংলায়", "গান", "গাই", "।"]
    assert words("দাম ১,২৫,০০০.৫০ টাকা, দেখুন https://a.com/x।", locale=locale) == [
        "দাম",
        "১,২৫,০০০.৫০",
        "টাকা",
        ",",
        "দেখুন",
        "https://a.com/x",
        "।",
    ]
    assert words("র‍্যাব এল।", locale=locale, punct=False) == ["র‍্যাব", "এল"]
    assert words("খেলা-ধুলা") == ["খেলা", "-", "ধুলা"]
    assert words("খেলা-ধুলা", enable=["hyphenated"]) == ["খেলা-ধুলা"]


def test_tokens_kinds_and_offsets():
    text = "ভালো 👍🏽 rahim@example.com ৳৫০০।"
    toks = tokens(text)
    assert [(t.text, t.kind) for t in toks] == [
        ("ভালো", "word"),
        ("👍🏽", "emoji"),
        ("rahim@example.com", "email"),
        ("৳", "symbol"),
        ("৫০০", "number"),
        ("।", "punct"),
    ]
    for t in toks:
        assert text[t.start : t.end] == t.text
        assert text.encode()[t.byte_start : t.byte_end].decode() == t.text
    # Code points: the emoji pair is 2 Python chars, 8 UTF-8 bytes.
    assert (toks[1].start, toks[1].end) == (5, 7)
    assert (toks[1].byte_start, toks[1].byte_end) == (13, 21)


def test_token_class():
    t = tokens("আমি")[0]
    assert t == tokens("আমি তুমি")[0]
    assert hash(t) == hash(tokens("আমি")[0])
    assert t != tokens("তুমি")[0]
    with pytest.raises(AttributeError):
        t.text = "x"  # type: ignore[misc]
    assert repr(t) == "Token(text='আমি', kind='word', start=0, end=3, byte_start=0, byte_end=9)"
    with pytest.raises(TypeError):
        Token()  # type: ignore[call-arg]


# ------------------------------------------------------------------ Tokenizer


def test_tokenizer():
    t = Tokenizer(locale="bn_in", newlines="line", punct=False, disable=["pipe"])
    assert t.locale == "bn-IN"
    assert t.sentences("এক\nদুই") == ["এক", "দুই"]
    assert t.words("আমি, তুমি।") == ["আমি", "তুমি"]
    assert [x.kind for x in t.tokens("আমি ১")] == ["word", "number"]
    ids = [r[0] for r in t.rules()]
    assert "pipe" not in ids and "hyphenated" not in ids and ids[0] == "dari"
    assert all(isinstance(d, str) and d.endswith(".") for _, d in t.rules())
    assert "Tokenizer(locale='bn-IN'" in repr(t)
    with pytest.raises(AttributeError):
        t.locale = "bn-BD"  # type: ignore[misc]


def test_batch_equals_map():
    texts = ["আমি খাই। তুমি?", "", "ডা. রহিম এলেন।", "এক 😀 দুই"] * 40
    t = Tokenizer()
    assert t.sentences_batch(texts) == [t.sentences(x) for x in texts]
    assert t.words_batch(texts) == [t.words(x) for x in texts]
    assert t.tokens_batch(texts) == [t.tokens(x) for x in texts]
    assert sentences_batch(texts, threads=2) == [sentences(x) for x in texts]
    assert words_batch(texts, punct=False) == [words(x, punct=False) for x in texts]
    assert tokens_batch(texts, locale="bn-IN") == [tokens(x, locale="bn-IN") for x in texts]
    assert sentences_batch([]) == []


def test_threads_from_python_threads():
    texts = ["আমি খাই। তুমি কী খাও?"] * 500
    want = sentences_batch(texts)
    results = []

    def run():
        results.append(sentences_batch(texts, threads=2))

    ts = [threading.Thread(target=run) for _ in range(4)]
    for th in ts:
        th.start()
    for th in ts:
        th.join()
    assert results == [want] * 4


def test_abbreviations():
    bd = abbreviations()
    assert "ডা" in bd and "Dr" in bd
    assert abbreviations(locale="bn-IN") == bd


# --------------------------------------------------------------------- errors


def test_errors():
    with pytest.raises(ValueError, match="locale"):
        sentences("x", locale="en-US")
    with pytest.raises(ValueError, match="unknown rule"):
        words("x", disable=["nope"])
    with pytest.raises(ValueError, match="newlines"):
        sentences("x", newlines="lines")
    with pytest.raises(TypeError, match='unexpected keyword argument "colour"'):
        words("x", colour="red")  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="punct"):
        words("x", punct="no")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="disable"):
        words("x", disable="pipe")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        sentences(None)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        sentences_batch("abc")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        sentences_batch(["a"], threads=True)  # type: ignore[arg-type]
    with pytest.raises(ValueError):
        words_batch(["a"], threads=0)
    with pytest.raises(ValueError):
        Tokenizer(enable=["x"])
    with pytest.raises(TypeError):
        Tokenizer(punct="yes")  # type: ignore[arg-type]


def test_dari_list_enumerators():
    assert tokenize.sentences("নিয়মাবলী: ১। প্রথম নিয়ম। ২। দ্বিতীয় নিয়ম।") == [
        "নিয়মাবলী:",
        "১। প্রথম নিয়ম।",
        "২। দ্বিতীয় নিয়ম।",
    ]
    assert tokenize.sentences("৩। গ্রাহক ১ জিবি ডাটা পাবেন।") == ["৩। গ্রাহক ১ জিবি ডাটা পাবেন।"]
    assert tokenize.sentences("তার বয়স ২৫। সে ঢাকায় থাকে।") == [
        "তার বয়স ২৫।",
        "সে ঢাকায় থাকে।",
    ]
    assert tokenize.sentences("১। প্রথম", disable=["list_numbers"]) == ["১।", "প্রথম"]
