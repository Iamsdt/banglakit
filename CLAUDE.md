# banglakit — project guide for Claude

Bengali (Bangla) text toolkit: Rust core, Python API. One library, modular: users import only
the part they need. Bangladeshi (bn-BD) and Indian (bn-IN) Bengali are both first-class.
License: Apache-2.0 only (LICENSE + NOTICE; Copyright 2026 Shudipto Tarafder and banglakit contributors). Free for anyone, any use; includes a patent grant.

Coding rules and practices live in `BEST_SOFTWARE_PRACTICES.md` (local file, git-ignored).
Read it before writing code.

## Why this exists
Python has several small pure-Python Bengali packages that each do one piece
(csebuetnlp normalizer, bnunicodenormalizer, bangla-normalizer, bangla-text-normalizer, bnlp).
No Rust-backed Bengali package exists. Rust has only fragments (bengali_spell_checker, normy,
okkhor/rupantor for Avro). Goal: one fast, well-tested toolkit.

## Repository layout (monorepo: Rust and Python in one repo)
```
Cargo.toml                  virtual workspace, members = crates/*, shared deps and lints
crates/
  banglakit-core/           shared types: Locale (bn-BD default, bn-IN), Error
  banglakit-normalize/      v0.1: Unicode cleanup + LLM/MT normalizer
  banglakit-pii/            v0.2: PII detection (regex + checksum), docs/pii.md
  banglakit-numwords/       v0.3: numbers/dates/time/currency -> Bengali words for TTS
                            (depends on banglakit-pii for phone/ID spans), docs/numwords.md
  banglakit-translit/       v0.4: Avro phonetic (Latin -> Bengali), wraps the okkhor crate (MIT),
                            keeps URLs/e-mails/non-ASCII text, docs/translit.md
  banglakit-tokenize/       v0.4: sentence + word tokenizer (dari aware, zero-copy tokens), docs/tokenize.md
  banglakit/                umbrella crate, cargo features pick modules (normalize, pii, numwords, translit, tokenize)
  banglakit-py/             PyO3 bindings only (cdylib `_banglakit`), publish = false
python/banglakit/           Python package (maturin mixed layout), .pyi stubs, py.typed
tests/python/               pytest suite for the Python API
pyproject.toml              maturin build, abi3 wheel
```
Dependency direction: `core` <- feature crates <- `banglakit` umbrella <- `banglakit-py`.
No logic in `banglakit-py`: it converts types, maps errors to Python exceptions, releases the GIL.

## Commands
```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
uv venv .venv && uv pip install maturin pytest
.venv/bin/maturin develop        # build the Python extension into .venv
.venv/bin/pytest tests/python
maturin build --release          # abi3 wheel
```

## API rules (from day one)
- Every public function takes a locale: `"bn-BD"` (default) or `"bn-IN"`, even where it does
  not branch on it yet.
- Pure functions `&str -> String` (or `Cow<str>`); no global mutable state.
- Batch APIs (`normalize_batch(list[str])`) release the GIL and parallelize with rayon.
- Python: one abi3 wheel (Python >= 3.9), submodules `banglakit.normalize`, `banglakit.pii`, ...
  Ship `.pyi` stubs for every public function.

## Design principles: transparent and developer-friendly
- No black box: every rule is a named, documented unit (what it changes, why, with examples).
- Every rule can be switched on/off or tuned through an options/config struct; sensible defaults.
- Prefer exposing what happened (e.g. an "explain" mode listing which rules changed the text)
  over silent magic.
- Internals stay modular so users can add, remove or reorder rules.

## Roadmap
- **v0.1**: Unicode cleanup + LLM/MT-style normalizer + Python bindings + benchmark.
- **v0.2**: PII detection (bn-BD, bn-IN). Regex + checksum in Rust: BD NID (10/13/17 digits),
  BD birth registration, BD/IN phone numbers, Aadhaar (Verhoeff), PAN, passport, voter ID (EPIC),
  emails. Runs on normalized text (Bengali digits ০-৯ -> ASCII first). Names/addresses need NER:
  optional extra (`banglakit[ner]` or a Hugging Face model), never in the core wheel.
- **v0.3**: Spoken-form normalization for TTS (numbers, dates, currency, time -> words),
  locale-aware: lakh/crore, ৳ vs ₹, BD vs IN conventions.
- **v0.4**: Sentence/word tokenizer (dari । aware) + Avro phonetic transliteration
  (evaluate depending on the okkhor crate instead of rewriting; check its license).

## v0.1 scope
1. Unicode cleanup, Bengali-aware (not blind stripping):
   - NFC; compose decomposed nukta letters (য়, ড়, ঢ়); khanda-ta (ৎ vs ত্‍);
   - zero-width: remove stray ZWSP/ZWNBSP, KEEP meaningful ZWJ/ZWNJ (e.g. র‍্য = ra + ZWJ +
     hasanta + ya); tests for both cases;
   - fix invalid vowel-sign order, duplicated kar and hasanta;
   - optional digit conversion Bengali <-> ASCII; whitespace and punctuation (। ॥) cleanup.
2. LLM/MT normalizer: equivalent of csebuetnlp/normalizer behavior and options (unicode norm,
   punctuation, URL/email handling, emoji handling). Check licenses of csebuetnlp/normalizer and
   bnunicodenormalizer BEFORE porting any rule; add attribution their licenses require.
3. Parity tests: run the existing Python libraries on a test set and assert our output matches
   (or document each intentional difference).
4. Benchmark EARLY: csebuetnlp normalizer and bnunicodenormalizer vs banglakit on a large Bengali
   corpus (CC-100 / OSCAR bn; ~100 MB, then 1 GB). Report MB/s single-thread and batch. If the
   Python libs are already fast enough, stop and tell the user before building more.
5. README: one-line pitch, install, 5-line example, benchmark table.

## Third-party licenses (checked 2026-12-17)
- csebuetnlp/normalizer: **CC BY-NC-SA 4.0** (README only). Decision (user, 2026-12-17): clean-room.
  - Never copy its code, regex tables, character maps, or test data into this repo.
  - Our own API: our own function names, parameter names, option names and signatures.
    Do not mirror its `normalize(...)` signature or option names.
  - We write our own rules from Unicode and Bengali orthography sources, documented in our own words.
  - It is used ONLY as an external black box in benchmark/comparison scripts: same input in,
    compare outputs (accuracy) and throughput (speed). It is never a dependency of the library.
  (The PyPI `csebuetnlp-normalizer` "MIT" label is a third-party repackage; ignore it.)
- bnunicodenormalizer: MIT, (c) 2022 Bengali.AI. Porting OK (MIT is compatible with Apache-2.0); keep its MIT notice in THIRD_PARTY_NOTICES.
- okkhor (Avro, Rust): MIT ("Copyright (c) 2021 Gulshanur Rahman", LICENSE.TXT checked 2026-12-17), maintained (0.10.0, 2026-08).
  Decision (v0.4): depend on it (`okkhor = "0.10"`, no features), no rewrite; notice in THIRD_PARTY_NOTICES.
  It panics on non-ASCII input, so only ASCII runs may reach it (see docs/translit.md).
- rupantor: MPL-2.0, dormant: dependency only. Used only as an external oracle (Avro reference grammar)
  when evaluating okkhor; not a dependency, nothing copied.
- bangla-normalizer, bangla-text-normalizer: license unverified; check before use.

## Working rules
- Plan first, show the plan, then build with TDD (failing test first).
- Never `git add` / `git commit`; the user does that.
- Never publish to PyPI or crates.io; the user does that. Re-check name availability before publish.
- Final replies stay short: what was built, test results, benchmark numbers, decisions needed.
