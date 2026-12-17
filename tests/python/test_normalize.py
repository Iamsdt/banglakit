"""Tests for banglakit.normalize.

Tests marked ``rules`` check real rule behavior; the rest check the API surface
(signatures, defaults, errors, batching, threading) and hold for any rule set.
"""

import inspect
import sys
import threading
import time

import pytest

from banglakit import normalize
from banglakit.normalize import Change, Normalizer, clean, clean_batch

BASE = ["form", "khanda_ta", "zero_width", "sign_order", "nukta"]
OPTION_KWARGS = [
    "form",
    "nukta",
    "digits",
    "emails",
    "urls",
    "emoji",
    "punctuation",
    "collapse_whitespace",
    "disable",
]


def rule_ids(n):
    return [rule for rule, _ in n.rules()]


# ---------------------------------------------------------------- API surface


def test_public_names():
    assert sorted(normalize.__all__) == ["Change", "Normalizer", "clean", "clean_batch"]
    for name in normalize.__all__:
        assert getattr(normalize, name).__doc__


def test_clean_signature():
    params = inspect.signature(clean).parameters
    assert list(params) == ["text", "locale", "profile", "options"]
    assert params["locale"].kind is inspect.Parameter.KEYWORD_ONLY
    assert params["locale"].default == "bn-BD"
    assert params["profile"].default == "standard"
    assert params["options"].kind is inspect.Parameter.VAR_KEYWORD


def test_clean_batch_signature():
    params = inspect.signature(clean_batch).parameters
    assert list(params) == ["texts", "locale", "profile", "threads", "options"]
    assert params["threads"].kind is inspect.Parameter.KEYWORD_ONLY
    assert params["threads"].default is None


def test_normalizer_signature():
    params = inspect.signature(Normalizer).parameters
    assert list(params) == ["locale", "profile", *OPTION_KWARGS]
    assert all(p.kind is inspect.Parameter.KEYWORD_ONLY for p in params.values())
    assert params["locale"].default == "bn-BD"
    assert params["profile"].default == "standard"
    assert all(params[k].default is None for k in OPTION_KWARGS)
    batch = inspect.signature(Normalizer.clean_batch).parameters
    assert list(batch) == ["self", "texts", "threads"]


def test_normalizer_is_keyword_only():
    with pytest.raises(TypeError):
        Normalizer("bn-BD")  # type: ignore[misc]


@pytest.mark.parametrize(
    ("profile", "want"),
    [
        ("minimal", BASE),
        ("standard", [*BASE, "punctuation", "whitespace"]),
        ("mt", [*BASE, "punctuation", "whitespace"]),
    ],
)
def test_rules_fixed_order_per_profile(profile, want):
    assert rule_ids(Normalizer(profile=profile)) == want


def test_default_profile_is_standard():
    assert Normalizer().rules() == Normalizer(profile="standard").rules()


def test_all_options_on_builds_every_rule_in_order():
    n = Normalizer(
        profile="mt", digits="ascii", emails="remove", urls="token:<URL>", emoji="remove"
    )
    assert rule_ids(n) == [
        *BASE,
        "email",
        "url",
        "emoji",
        "digits",
        "punctuation",
        "whitespace",
    ]


def test_keep_options_skip_their_rules():
    n = Normalizer(digits="keep", urls="keep", punctuation="keep", collapse_whitespace=False)
    assert rule_ids(n) == BASE


def test_collapse_whitespace_true_adds_rule():
    assert rule_ids(Normalizer(profile="minimal", collapse_whitespace=True)) == [
        *BASE,
        "whitespace",
    ]


def test_none_keeps_profile_value():
    assert rule_ids(Normalizer(digits=None, punctuation=None)) == rule_ids(Normalizer())


def test_disable_removes_rules():
    n = Normalizer(disable=["zero_width", "whitespace"])
    assert rule_ids(n) == ["form", "khanda_ta", "sign_order", "nukta", "punctuation"]
    assert rule_ids(Normalizer(disable=("form",)))[0] == "khanda_ta"


def test_rule_descriptions():
    for rule, description in Normalizer(profile="mt", digits="bengali").rules():
        assert isinstance(rule, str)
        assert isinstance(description, str)
        assert description.endswith(".")


def test_option_strings_ignore_case():
    assert rule_ids(Normalizer(profile="MT", digits=" Ascii ")) == rule_ids(
        Normalizer(profile="mt", digits="ascii")
    )


@pytest.mark.parametrize("locale", ["bn-IN", "bn_in", "BN-IN"])
def test_bn_in_accepted(locale):
    n = Normalizer(locale=locale)
    assert n.locale == "bn-IN"
    assert clean("বাংলা", locale=locale) == clean("বাংলা")
    assert clean_batch(["বাংলা"], locale=locale) == ["বাংলা"]


def test_repr():
    r = repr(Normalizer(profile="minimal", locale="bn-IN"))
    assert r == (
        "Normalizer(locale='bn-IN', "
        "rules=['form', 'khanda_ta', 'zero_width', 'sign_order', 'nukta'])"
    )


def test_normalizer_is_frozen():
    n = Normalizer()
    with pytest.raises(AttributeError):
        n.locale = "bn-IN"  # type: ignore[misc]


# -------------------------------------------------------------------- errors

BAD_KWARGS = [
    {"locale": "en-US"},
    {"profile": "huge"},
    {"form": "nfd"},
    {"nukta": "maybe"},
    {"digits": "roman"},
    {"emails": "drop"},
    {"urls": "token:"},
    {"emoji": "token:"},
    {"punctuation": "fancy"},
    {"disable": ["nope"]},
    {"disable": ["Form"]},
]


@pytest.mark.parametrize("kwargs", BAD_KWARGS)
def test_value_errors(kwargs):
    with pytest.raises(ValueError):
        Normalizer(**kwargs)
    with pytest.raises(ValueError):
        clean("বাংলা", **kwargs)
    with pytest.raises(ValueError):
        clean_batch(["বাংলা"], **kwargs)


def test_error_message_names_the_value():
    with pytest.raises(ValueError, match="roman"):
        clean("১২", digits="roman")
    with pytest.raises(ValueError, match="nope"):
        Normalizer(disable=["nope"])
    with pytest.raises(ValueError, match="en-US"):
        clean("x", locale="en-US")


def test_unknown_option_is_type_error():
    with pytest.raises(TypeError, match="colour"):
        clean("বাংলা", colour="red")  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="colour"):
        clean_batch(["বাংলা"], colour="red")  # type: ignore[call-arg]


def test_unknown_constructor_kwarg_is_type_error():
    with pytest.raises(TypeError):
        Normalizer(colour="red")  # type: ignore[call-arg]


@pytest.mark.parametrize(
    "kwargs",
    [
        {"digits": 1},
        {"collapse_whitespace": "yes"},
        {"disable": "form"},
        {"disable": [1]},
    ],
)
def test_type_errors(kwargs):
    with pytest.raises(TypeError):
        Normalizer(**kwargs)
    with pytest.raises(TypeError):
        clean("বাংলা", **kwargs)


def test_non_str_input_is_type_error():
    with pytest.raises(TypeError):
        clean(b"abc")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        Normalizer().clean(None)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        clean_batch("not a list")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        clean_batch(["ok", 3])  # type: ignore[list-item]


# ----------------------------------------------------------- clean / explain


def test_clean_empty():
    assert clean("") == ""
    assert Normalizer().clean("") == ""
    assert Normalizer().explain("") == []


def test_clean_returns_str():
    out = clean("বাংলা")
    assert type(out) is str
    assert out == "বাংলা"


def test_clean_str_subclass_returns_exact_str():
    class S(str):
        pass

    out = Normalizer().clean(S("বাংলা"))
    assert type(out) is str
    assert out == "বাংলা"


def test_module_clean_matches_normalizer():
    texts = ["বাংলা", "", "hello world", "১২৩"]
    for text in texts:
        assert clean(text, digits="ascii") == Normalizer(digits="ascii").clean(text)


def test_explain_clean_text_is_empty():
    assert Normalizer().explain("বাংলা ভাষা") == []


def test_change_class():
    assert Change.__module__ == "banglakit.normalize"
    assert Normalizer.__module__ == "banglakit.normalize"
    with pytest.raises(TypeError):
        Change()  # no public constructor


# ------------------------------------------------------------------- batches


def test_clean_batch_empty():
    assert clean_batch([]) == []
    assert Normalizer().clean_batch([]) == []


def test_clean_batch_keeps_length_and_order():
    texts = [f"বাংলা {i}" for i in range(10_000)]
    out = clean_batch(texts)
    assert len(out) == len(texts)
    assert out == [clean(t) for t in texts]
    assert Normalizer().clean_batch(texts) == out


def test_clean_batch_accepts_tuple():
    assert clean_batch(("বাংলা", "ভাষা")) == [clean("বাংলা"), clean("ভাষা")]


def test_clean_batch_threads():
    texts = [f"বাংলা {i}" for i in range(5_000)]
    n = Normalizer()
    want = n.clean_batch(texts)
    assert n.clean_batch(texts, threads=2) == want
    assert n.clean_batch(texts, threads=1) == want
    assert clean_batch(texts, threads=2) == want


@pytest.mark.parametrize("threads", [0, -1])
def test_clean_batch_bad_threads(threads):
    with pytest.raises(ValueError, match="threads"):
        Normalizer().clean_batch(["x"], threads=threads)
    with pytest.raises(ValueError, match="threads"):
        clean_batch(["x"], threads=threads)


def test_clean_batch_releases_gil():
    """Another Python thread runs while clean_batch works.

    The switch interval is made huge so the main thread never yields the GIL at a
    bytecode boundary; the counter can only advance if clean_batch detaches.
    """
    texts = ["কাা  বাংলা ভাষা  " * 8] * 200_000
    n = Normalizer()
    counter = 0
    stop = False

    def spin():
        nonlocal counter
        while not stop:
            counter += 1
            time.sleep(0)  # hand the GIL back promptly when the batch ends

    old = sys.getswitchinterval()
    t = threading.Thread(target=spin)
    t.start()
    try:
        while counter == 0:
            time.sleep(0.001)
        sys.setswitchinterval(100.0)
        before = counter
        n.clean_batch(texts)
        after = counter
    finally:
        sys.setswitchinterval(old)
        stop = True
        t.join()
    assert after > before


def test_shared_normalizer_across_threads():
    n = Normalizer(digits="ascii")
    texts = [f"বাংলা {i} ১২" for i in range(2_000)]
    want = n.clean_batch(texts)
    results = [None] * 8
    errors = []

    def work(i):
        try:
            if i % 2:
                results[i] = n.clean_batch(texts, threads=2)
            else:
                results[i] = [n.clean(t) for t in texts]
        except Exception as e:  # pragma: no cover - reported below
            errors.append(e)

    threads = [threading.Thread(target=work, args=(i,)) for i in range(8)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    assert errors == []
    assert all(r == want for r in results)


# ----------------------------------------------- behavior (needs real rules)


@pytest.mark.rules
def test_rules_standard_clean():
    assert clean("কাা  ") == "কা"


@pytest.mark.rules
def test_rules_digits_ascii():
    assert clean("১২", digits="ascii") == "12"
    assert clean("12", digits="bengali") == "১২"


@pytest.mark.rules
def test_rules_url_token():
    assert Normalizer(urls="token:<URL>").clean("see https://a.com") == "see <URL>"


@pytest.mark.rules
def test_rules_clean_batch_cleans_every_item():
    assert clean_batch(["কাা"] * 10_000) == ["কা"] * 10_000
    assert clean_batch(["কাা"] * 10_000, threads=2) == ["কা"] * 10_000


@pytest.mark.rules
def test_rules_explain_sign_order():
    n = Normalizer()
    changes = n.explain("কঁা")
    assert changes[0].rule == "sign_order"
    assert changes[0].before == "কঁা"
    assert changes[-1].after == n.clean("কঁা")


@pytest.mark.rules
def test_rules_change_is_frozen_hashable_comparable():
    a = Normalizer().explain("কঁা")[0]
    b = Normalizer().explain("কঁা")[0]
    assert isinstance(a, Change)
    assert a == b
    assert hash(a) == hash(b)
    assert len({a, b}) == 1
    assert a != Normalizer().explain("কাা  ")[0]
    with pytest.raises(AttributeError):
        a.rule = "x"  # type: ignore[misc]
    assert repr(a).startswith("Change(rule='sign_order', before=")


@pytest.mark.rules
def test_rules_disable_turns_rule_off():
    assert Normalizer(disable=["whitespace"]).clean("কা  ") == "কা  "


# ------------------------------------------------------- review-fix coverage


def test_type_error_names_the_option():
    with pytest.raises(TypeError, match=r"option 'form': expected str, got int"):
        clean("x", form=1)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=r"option 'collapse_whitespace': expected bool"):
        clean("x", collapse_whitespace="yes")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=r"option 'disable'"):
        clean_batch(["x"], disable="form")  # type: ignore[arg-type]


@pytest.mark.parametrize("threads", [True, False, 1.5, "2"])
def test_clean_batch_threads_wrong_type(threads):
    with pytest.raises(TypeError, match="threads"):
        clean_batch(["x"], threads=threads)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="threads"):
        Normalizer().clean_batch(["x"], threads=threads)  # type: ignore[arg-type]


def test_clean_batch_threads_upper_limit():
    import os

    limit = 4 * (os.cpu_count() or 1)
    with pytest.raises(ValueError, match=str(limit)):
        clean_batch(["x"], threads=limit + 1)
    with pytest.raises(ValueError, match=str(limit)):
        Normalizer().clean_batch(["x"], threads=10**6)


def test_clean_batch_threads_repeated_calls_reuse_pool():
    texts = [f"বাংলা {i}" for i in range(500)]
    want = clean_batch(texts)
    for _ in range(50):
        assert clean_batch(texts, threads=2) == want
    assert clean_batch(texts[:10], threads=2) == want[:10]


def test_clean_batch_unchanged_items_are_same_objects():
    inp = ["কা", "x"]
    out = clean_batch(inp)
    assert out[0] is inp[0]
    assert out[1] is inp[1]
    big = [f"বাংলা {i}" for i in range(500)]
    out = Normalizer().clean_batch(big, threads=2)
    assert all(a is b for a, b in zip(out, big))


def test_clean_batch_str_subclass_returns_plain_str():
    class S(str):
        pass

    inp = [S("কা")]
    out = clean_batch(inp)
    assert type(out[0]) is str
    assert out[0] == "কা"


def test_submodule_names():
    assert clean.__module__ == "banglakit.normalize"
    assert clean_batch.__module__ == "banglakit.normalize"
    assert Normalizer.__module__ == "banglakit.normalize"


def test_native_submodule_importable():
    import importlib

    mod = importlib.import_module("banglakit._banglakit.normalize")
    assert mod.clean is clean


@pytest.mark.rules
def test_rules_clean_batch_changed_items_are_new():
    out = clean_batch(["কাা", "কা"] * 100)
    assert out == ["কা"] * 200
