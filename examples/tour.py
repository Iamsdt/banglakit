"""A quick tour of banglakit: what each module does, with real output.

Run it after building the extension:
    .venv/bin/maturin develop --release
    .venv/bin/python examples/tour.py
"""

from banglakit import normalize, numwords, pii, tokenize, translit


def section(title: str) -> None:
    print(f"\n=== {title} " + "=" * (60 - len(title)))


# ---------------------------------------------------------------- normalize
section("1. normalize: clean messy Unicode and web text")

# "বাংলায়" below is typed decomposed (য + nukta sign), as many keyboards produce it.
messy = "আমি  বাংলা\u09af\u09bc   গান গাই।  দেখো “এটা” — https://x.com 😀"
print("input   :", repr(messy))
print("minimal :", repr(normalize.clean(messy, profile="minimal")))
print("standard:", repr(normalize.clean(messy)))
print("mt      :", repr(normalize.clean(messy, profile="mt")))   # ASCII quotes/dashes for MT
print("no web  :", repr(normalize.clean(messy, emoji="remove", urls="token:<URL>")))

# Every option can be set by name.
print("tuned   :", repr(normalize.clean(
    "ফোন ০১৭১২৩৪৫৬৭৮, মেইল me@x.com, সাইট https://x.com",
    digits="ascii",            # Bengali digits -> ASCII
    emails="token:<EMAIL>",    # keep / remove / token:<T>
    urls="remove",
)))

# No black box: see which rule changed what.
for change in normalize.Normalizer().explain(messy):
    print(f"  rule {change.rule:<12} {change.before!r} -> {change.after!r}")

# Reuse one Normalizer for many texts; batches run in parallel without the GIL.
n = normalize.Normalizer(profile="standard", locale="bn-BD")
print("batch   :", n.clean_batch(["এক  দুই", "তিন।।"]))
print("rules   :", [rule_id for rule_id, _ in n.rules()])

# ---------------------------------------------------------------- pii
section("2. pii: find and redact personal identifiers")

text = "আমার এনআইডি 1234567890 আর মোবাইল 01712345678, ইমেইল me@example.com"
for d in pii.scan(text):
    print(f"  {d.kind:<10} {d.confidence:<8} {d.text!r} at {d.start}..{d.end}")
print("label :", pii.redact(text))
print("mask  :", pii.redact(text, style="mask"))
print("last 4:", pii.redact(text, style="mask:4"))      # keep the last 4 chars

# India: Aadhaar is checked with the Verhoeff checksum.
print("bn-IN :", pii.redact("আধার নম্বর 2341 2341 2346", locale="bn-IN"))

# ---------------------------------------------------------------- numwords
section("3. numwords: numbers, money, dates, time -> Bengali words (for TTS)")

print(numwords.to_words(1250))
print(numwords.to_words(1250000))                    # lakh
print(numwords.to_words(20), "/", numwords.to_words(20, locale="bn-IN"))   # BD vs IN
print(numwords.ordinal(3))
print(numwords.year_words(1971))
print(numwords.verbalize("৳১,২৫০.৫০ খরচ হয়েছে"))
print(numwords.verbalize("১৯৭১ সালে, সকাল ১০:৩০"))
print(numwords.verbalize("সকাল ১০:৩০", time="colloquial"))

for r in numwords.Verbalizer().explain("দাম ৳৫০০, ছাড় ২০%"):
    print(f"  {r.verbalizer:<10} {r.text!r} -> {r.spoken!r}")

# ---------------------------------------------------------------- tokenize
section("4. tokenize: sentences and words")

para = "ডা. রহিম ঢাকায় থাকেন। তিনি কি আসবেন? হ্যাঁ, আসবেন!"
print("sentences:", tokenize.sentences(para))
print("words    :", tokenize.words("ভালো লাগলো 👍🏽 মেইল me@x.com"))
for t in tokenize.tokens("দাম ৫০০ টাকা!"):
    print(f"  {t.kind:<7} {t.text!r}")
print("abbrevs  :", tokenize.abbreviations()[:8], "...")

# ---------------------------------------------------------------- translit
section("5. translit: Avro phonetic (Latin -> Bengali)")
# Avro rules: T = ট, t = ত, O = ো, f = ফ.

print(translit.avro("ami banglay gan gai"))
print(translit.avro("amar imeil me@x.com, saiT https://x.com"))   # kept as is
print(translit.avro("dam 500 Taka"))                               # digits -> Bengali
print(translit.avro("dam 500 Taka", keep_digits=True))
for seg in translit.Transliterator().explain("ami 2 Ta link dilam https://x.com"):
    print(f"  {seg.kind:<9} {seg.text!r} -> {seg.output!r}")

# ---------------------------------------------------------------- pipeline
section("6. pipeline: Romanized chat -> clean Bengali -> safe -> spoken")

raw = "amar fOn 01712345678, dam 1250 Taka"
bn = translit.avro(raw)
bn = normalize.clean(bn)
bn = pii.redact(bn, min_confidence="low")
print("in :", raw)
print("out:", numwords.verbalize(bn))
