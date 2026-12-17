# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/).

## [0.1.0]

First release.

### Added
- `normalize`: Bengali-aware Unicode cleanup (NFC, nukta, khanda-ta, zero-width characters, vowel-sign
  order, digits, punctuation, whitespace) with `minimal`, `standard` and `mt` profiles, per-rule
  switches and an `explain` mode.
- `pii`: detection and redaction of Bangladeshi and Indian identifiers (NID, birth registration,
  phone numbers, Aadhaar, PAN, passport, voter ID, e-mail), with confidence levels and spans.
- `numwords`: numbers, dates, times, currency, percentages and phone/ID numbers read as Bengali words
  for TTS, with `bn-BD` and `bn-IN` conventions.
- `tokenize`: sentence (dari aware) and word tokenizer with token kinds and offsets.
- `translit`: Avro phonetic transliteration (Latin to Bengali) that keeps URLs, e-mails and
  non-ASCII text.
- Rust crates (`banglakit-core`, `-normalize`, `-pii`, `-numwords`, `-tokenize`, `-translit`) and the
  `banglakit` umbrella crate with one cargo feature per module.
- Python package `banglakit` (abi3 wheel, Python 3.9+) with type stubs and batch APIs that release the GIL.
- Documentation site: https://iamsdt.github.io/banglakit/
- Benchmarks against csebuetnlp normalizer and bnunicodenormalizer.

[0.1.0]: https://github.com/Iamsdt/banglakit/releases/tag/v0.1.0
