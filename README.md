# banglakit

Fast, transparent Bengali (Bangla) text normalization, PII detection, spoken-form numbers for TTS, Avro phonetic transliteration and sentence / word tokenization: a Rust core with a Python API. Locales `bn-BD` (default) and `bn-IN`.

**Status: alpha (0.1.0).** The API can still change. Docs: https://iamsdt.github.io/banglakit/ · [Changelog](https://github.com/Iamsdt/banglakit/blob/main/CHANGELOG.md)

## Install

```bash
pip install banglakit
```

From source (needs Rust and [maturin](https://www.maturin.rs)):

```bash
pip install maturin
maturin develop --release
```

## Python

```python
from banglakit.normalize import Normalizer, clean

clean("আমি  ভাত খাই ।")                       # standard profile
clean(text, profile="mt", digits="ascii")      # options override the profile
n = Normalizer(locale="bn-IN", urls="token:<URL>")
for step in n.explain(text):                   # which rule changed what
    print(step.rule, repr(step.before), "->", repr(step.after))
```

`clean_batch(texts)` and `Normalizer.clean_batch` process a list on all cores.

## Rust

```rust
use banglakit_normalize::{Config, Locale, Normalizer, Profile};

let n = Normalizer::new(Locale::BnBd, Config::from_profile(Profile::Standard));
let cleaned = n.clean("আমি  ভাত খাই ।");
```

## PII detection

Finds Bangladeshi and Indian identifiers in raw text, Bengali digits included, with spans in the original text.

```python
from banglakit.pii import redact, scan

text = "নাম: রহিম, মোবাইল: ০১৭১২-৩৪৫৬৭৮, ইমেইল rahim@example.com"
for d in scan(text):
    print(d.kind, d.confidence, text[d.start:d.end])   # bd_phone medium ০১৭১২-৩৪৫৬৭৮ ...
redact(text)                    # 'নাম: রহিম, মোবাইল: <BD_PHONE>, ইমেইল <EMAIL>'
redact(text, style="mask:4")    # keep the last 4 digits
scan("আধার 2345 6789 0124", locale="bn-IN")   # Aadhaar, Verhoeff-checked: confidence 'verified'
```

`bn-BD`: NID, birth registration, mobile, passport, e-mail. `bn-IN`: mobile, Aadhaar, PAN, passport, voter ID (EPIC), e-mail. Each detection has a confidence (`verified` = checksum, `medium` = keyword nearby or unambiguous shape, `low` = shape only). Formats, sources and false-positive rules: [docs/pii.md](https://github.com/Iamsdt/banglakit/blob/main/docs/pii.md). Rust (single thread) scans about 180 MB/s of Bengali text with the `bn-BD` defaults.

## Numbers to words (TTS)

Reads numbers, dates, times, amounts, percentages and phone/ID numbers in Bengali text as Bengali words.

```python
from banglakit.numwords import Verbalizer, to_words, verbalize

to_words(12345678)                     # 'এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর'
to_words(150000, locale="bn-IN")       # 'এক লক্ষ পঞ্চাশ হাজার'
verbalize("২১শে ফেব্রুয়ারি সকাল ১০:৩০, টিকিট ৳১২.৫০, ১৯৭১ সালে")
# 'একুশে ফেব্রুয়ারি সকাল দশটা ত্রিশ মিনিট, টিকিট বারো টাকা পঞ্চাশ পয়সা, উনিশশো একাত্তর সালে'
verbalize("মোবাইল ০১৭১২-৩৪৫৬৭৮")        # phone read digit by digit
verbalize("₹1,200", locale="bn-IN")    # 'এক হাজার দুইশো টাকা'
v = Verbalizer(time="colloquial", disable=["range"])
v.verbalize("10:30")                   # 'সাড়ে দশটা'
for r in v.explain("দাম ৳৫০, ছাড় ১০%"):  # which verbalizer replaced what
    print(r.verbalizer, r.text, "->", r.spoken)
```

Verbalizers (each can be disabled): `ids`, `date`, `time`, `currency`, `percent`, `ordinal`, `year`, `counter`, `range`, `number`. Number words come from Unicode CLDR, cross-checked against Wiktionary; every difference, the bn-BD vs bn-IN conventions (লাখ/লক্ষ, বিশ/কুড়ি, ₹ = রুপি/টাকা, clock-hour forms) and the open questions are in [docs/numwords.md](https://github.com/Iamsdt/banglakit/blob/main/docs/numwords.md). Rust (single thread) verbalizes about 108 MB/s of Bengali text, about 620 MB/s with `verbalize_batch` on 12 threads.

## Transliteration (Avro phonetic)

Converts romanized Bengali typed with the Avro phonetic rules into Bengali script. Bengali text, URLs and e-mail addresses in the input are kept as they are.

```python
from banglakit.translit import Transliterator, avro

avro("ami bangla likhi.")                       # 'আমি বাংলা লিখি।'
avro("kemon achO? 10:30 e asho")               # 'কেমন আছো? ১০:৩০ এ আশ'
avro("ami banglakit use kori https://x.com")   # URL kept: 'আমি বাংলাকিত উসে করি https://x.com'
avro("ami {banglakit} use kori", verbatim=True) # 'আমি banglakit উসে করি'
t = Transliterator(keep_digits=True)
for s in t.explain("আমি ami 10:30 a@b.com"):    # what was converted or kept, and why
    print(s.kind, repr(s.text), "->", repr(s.output))
```

Avro is a rule transliterator, not a dictionary: `bhalo` gives ভাল, `bhalO` gives ভালো. The rules come from the [okkhor](https://crates.io/crates/okkhor) crate (MIT); its evaluation against the reference Avro grammar, the deviations we fix or document, and the limits are in [docs/translit.md](https://github.com/Iamsdt/banglakit/blob/main/docs/translit.md). Rust transliterates about 13 MB/s of romanized text on one thread, about 99 MB/s with `transliterate_batch` on 12 threads.

## Sentence and word tokenizer

Splits Bengali text into sentences (dari `।` aware) and word tokens with kinds and offsets.

```python
from banglakit.tokenize import Tokenizer, sentences, tokens, words

sentences("ডা. মো. রহিম এলেন। তিনি বললেন, “আমি ভালো আছি।” আপনি?")
# ['ডা. মো. রহিম এলেন।', 'তিনি বললেন, “আমি ভালো আছি।”', 'আপনি?']
words("দাম ১,২৫,০০০.৫০ টাকা, দেখুন https://a.com।")
# ['দাম', '১,২৫,০০০.৫০', 'টাকা', ',', 'দেখুন', 'https://a.com', '।']
[(t.text, t.kind, t.start, t.end) for t in tokens("ভালো 👍🏽")]
# [('ভালো', 'word', 0, 4), ('👍🏽', 'emoji', 5, 7)]
t = Tokenizer(newlines="line", punct=False, disable=["ellipsis"], abbreviations=["সহ"])
t.sentences_batch(texts)                       # all cores
```

`.` after abbreviations (`ডা.`, `মো.`, `(সা.)`, `Dr.`), initials (`এ. কে.`), decimals and list numbers does not end a sentence; closing quotes stay with their sentence; Bengali words keep ZWJ / ZWNJ, hasanta and nukta; URLs, e-mails and emoji sequences are single tokens. Every rule can be switched off; rules, the abbreviation list and its sources are in [docs/tokenize.md](https://github.com/Iamsdt/banglakit/blob/main/docs/tokenize.md). Rust (single thread) splits sentences at about 420 MB/s and words at about 245 MB/s (about 1,900 / 750 MB/s with the batch functions on 12 threads); from Python `sentences` runs at about 130 MB/s, `words` at 70 MB/s.

## Profiles

| profile | what it does |
|---|---|
| `minimal` | Unicode cleanup only (NFC, khanda-ta, zero-width characters, sign order, nukta). Punctuation and whitespace are left as they are. |
| `standard` (default) | `minimal` plus Bengali punctuation fixes and whitespace collapsing. |
| `mt` | For LLM / machine-translation data: NFKC instead of NFC, ASCII punctuation, whitespace collapsing. |

Digits, e-mails, URLs and emoji are kept in every profile; change them with the options `digits`, `emails`, `urls`, `emoji`.

## Transparent by design

- Every rule has a name and is documented with its reasoning and examples in [docs/rules.md](https://github.com/Iamsdt/banglakit/blob/main/docs/rules.md).
- Every rule can be switched off (`disable=["zero_width"]`) and the rule order is fixed and listed (`Normalizer.rules()`).
- `Normalizer.explain(text)` returns the list of rules that actually changed the text, with the text before and after each one.

Differences from other Bengali normalizers: [docs/differences.md](https://github.com/Iamsdt/banglakit/blob/main/docs/differences.md).

## Benchmarks

Machine: AMD Ryzen 5 5600G (12 logical cores). Corpus: first 100 MB (104,857,438 bytes, 677,361 lines) of CC-100 Bengali. MB = 10^6 bytes of input, file read excluded. All Python numbers use the same interpreter (CPython 3.12). Reference libraries run with default settings; bnunicodenormalizer works per word, so its numbers are not strictly comparable. Batch: banglakit `clean_batch` (Rust threads, all cores); reference libraries `multiprocessing.Pool(12)`.

| library | single (MB/s) | batch (MB/s) | vs csebuetnlp single |
|---|---|---|---|
| csebuetnlp normalizer | 2.4 | 12.6 | 1x / 5x |
| bnunicodenormalizer 0.1.7 | 0.16 | 1.0 | 0.07x / 0.4x |
| banglakit `standard` (Python API) | 94 | 308 | 40x / 129x |
| banglakit `mt` (Python API) | 88 | 276 | 37x / 116x |
| banglakit `standard` (Rust) | 116 | 601 | 49x / 252x |
| banglakit `mt` (Rust) | 108 | 592 | 45x / 248x |

On 1 GiB of CC-100 Bengali, banglakit holds the same speed: `standard` 97 MB/s single / 319 MB/s batch from Python, 118 / 682 MB/s in Rust.
Full tables: [100 MB](https://github.com/Iamsdt/banglakit/blob/main/bench/results/2026-12-17-v0.1-100mb.md), [1 GiB](https://github.com/Iamsdt/banglakit/blob/main/bench/results/2026-12-17-v0.1-1gb.md).
Accuracy vs csebuetnlp on our 202 test cases: see [bench/results/parity.md](https://github.com/Iamsdt/banglakit/blob/main/bench/results/parity.md) and every difference explained in [docs/differences.md](https://github.com/Iamsdt/banglakit/blob/main/docs/differences.md).

Reproduce with `python bench/run_all.py --corpus data/bn-100mb.txt` (see the docstring for the setup).

## License

Apache-2.0. See [LICENSE](https://github.com/Iamsdt/banglakit/blob/main/LICENSE) and [NOTICE](https://github.com/Iamsdt/banglakit/blob/main/NOTICE).
