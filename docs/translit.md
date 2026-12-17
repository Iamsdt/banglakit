# translit: Avro phonetic (Latin → Bengali)

`banglakit.translit` (Rust crate `banglakit-translit`) turns romanized Bengali typed with the
Avro phonetic rules ("Banglish": `ami tomake bhalobasi`) into Bengali script (`আমি তমাকে
ভালবাসি`). Locales `bn-BD` (default) and `bn-IN`; Avro is the same in both, so the locale is
accepted and reported but does not change the output today.

The rule engine is the [`okkhor`](https://crates.io/crates/okkhor) crate (MIT). Our layer adds
what okkhor does not do: it never panics on non-ASCII input, keeps URLs, e-mail addresses and
already-Bengali text untouched, fixes one okkhor deviation from the reference rules (`:` before a
digit), offers a verbatim escape, and explains which spans were converted and why.

## Evaluation of okkhor (2026-12-17)

| question | finding |
|---|---|
| version, maintenance | 0.10.0 (2026-08-12); 0.7 → 0.10 released 2025-04 … 2026-08. Repo <https://github.com/gulshan/okkhor>, last push 2026-08-12, 3 closed issues, none open |
| license | MIT, `LICENSE.TXT` in the published crate read by hand: "Copyright (c) 2021 Gulshanur Rahman". Compatible with Apache-2.0; notice in `THIRD_PARTY_NOTICES.md` |
| dependencies | none at runtime (std only). Dev-only: criterion, rupantor. Optional features `editor`, `khipro`, `regex` (suggestions): we enable none |
| MSRV / edition | `rust-version = 1.75`, edition 2021: builds in our 1.85 / edition-2024 workspace (crate editions are independent) |
| API | `okkhor::parser::Parser::new_phonetic()` then `convert(&str) -> String` / `convert_into(&str, &mut String)` (clears the buffer first). A `Parser` is a sorted table of ~400 `'static` patterns, `Send + Sync`, no `Debug` |
| mode | fixed rules only: no dictionary, no autocorrect, no suggestions (those are the `regex`/`editor` features, not enabled). This is the mode we want |
| output form | precomposed য় ড় ঢ় (U+09DF/09DC/09DD), ZWJ in র‍্য; not NFC (see Limits) |
| speed | 15.8 MB/s of romanized input, single thread, whole 20 MB string; 16.9 MB/s word by word (generated romanized text, release + fat LTO). rupantor on the same text: 2.7 MB/s |

### Correctness check

The reference is the Avro Phonetic rule grammar published by OmicronLab's Avro Keyboard and
re-published as `AvroPhonetic.json` in Rifat Nabi's jsAvroPhonetic, which the Rust crate
[`rupantor`](https://crates.io/crates/rupantor) 0.3.0 (MPL-2.0, OpenBangla) ships and runs. We used
rupantor **only as a black-box oracle** in a throwaway harness outside the repository (same input
in, compare outputs); no rupantor code or data is in this repository and it is not a dependency.

1. **295 hand-picked inputs** (common words and phrases, every rule class: `rr`/`rri`/`ry`
   reph and ri-kar, `ng`/`Ng`/`NG`, `kh`/`Th`/`Dh`, `o` at word start and after vowels,
   `O`/`OI`/`OU`, juktakkhor `kSh`/`kkh`/`kx` → ক্ষ, `gg`/`jNG` → জ্ঞ, `t``` → ৎ, `^` → ঁ, `:` → ঃ,
   `,,` → hasanta + ZWNJ, `.` → `।`, `$` → ৳, digits, `w`/`y`/`Z`/`x` contexts, `` ` `` escapes,
   upper case): **295/295 identical** to the reference.
2. **200 000 random ASCII strings** (letters both cases, digits, `` .,:^`$- `` and space, length
   1–12): 199 627 identical; all 373 differences fall in two classes:
   - **`:` before a digit.** The reference keeps `:` when the next character is a digit
     (`10:30` → `১০:৩০`); okkhor always writes visarga (`১০ঃ৩০`). Fixed in our layer (numbers
     are their own segment, see below). Worth reporting upstream.
   - **`rrr`** (three `r`): reference `urrr` → `ুর্র`, okkhor `ুররর`. Not a real word shape; not
     patched, documented here.
3. **Panic on non-ASCII input (okkhor bug).** `Parser::convert` advances with `&input[1..]` when
   no pattern matches, which panics inside any multi-byte character: `convert("আমি")` panics
   ("byte index 1 is not a char boundary"). rupantor panics on the same input. Our layer only
   ever hands okkhor pure-ASCII runs, so this cannot happen through banglakit; a proptest feeds
   okkhor arbitrary ASCII through our API to keep it that way. Worth reporting upstream (fix:
   advance by `c.len_utf8()`).

### Decision

**Depend on okkhor `0.10` and wrap it; no rewrite.** It matches the reference Avro grammar on
every realistic input we tried, is maintained, MIT, dependency-free and 6× faster than the only
alternative. Its two deviations are handled in our layer (`:` + digit) or documented (`rrr`),
and its panic is unreachable through our API. A clean-room rewrite would duplicate ~400 rules
for no gain. Not chosen: rupantor (MPL-2.0, dormant since 2020, slower, also panics on
non-ASCII, pulls serde_json).

## What Avro phonetic gives (and what it does not)

Avro phonetic is a **rule** transliterator: the output follows from the letters typed, not from a
dictionary. So the inherent vowel is not written and `o` after a consonant is silent:

| typed | output | note |
|---|---|---|
| `bhalo` | ভাল | `o` = inherent vowel |
| `bhalO` / `valO` | ভালো | capital `O` = ো-kar |
| `kemon acho` | কেমন আছ | |
| `kemon achO` | কেমন আছো | |
| `ami tomake bhalobasi` | আমি তমাকে ভালবাসি | `tOmake` → তোমাকে |
| `kShoma`, `kkhoma` | ক্ষমা | |
| `rrito`, `krrishok` | ঋত, কৃশক | `rri` = ঋ / ৃ |
| `ut``sob` | উৎসব | ``` t`` ``` = ৎ |
| `ba^sh` | বাঁশ | `^` = ঁ |
| `du:kho` | দুঃখ | `:` = ঃ |
| `ami bangla likhi.` | আমি বাংলা লিখি। | `.` = দাড়ি; `` .` `` keeps a full stop |

Avro Keyboard (the Windows app) also has an autocorrect dictionary that turns, for example,
`bhalo` into ভালো. That is a separate, user-editable word list with its own license, not part of
the phonetic rules; it is **out of scope** here. Typing the capital-`O` form gives the same
result.

## What our layer adds

The input is split into segments; only `phonetic` and `number` segments change.

| segment kind | what | output |
|---|---|---|
| `phonetic` | ASCII text outside the spans below | okkhor's Avro conversion |
| `number` | ASCII or Bengali digits, with `.` `,` `:` between digits (and a leading `.`/`:` before a digit, unless it follows another `.`) | ASCII digits → ০–৯, Bengali digits and separators kept (`10:30` → `১০:৩০`, `1.5` → `১.৫`, `১০:৩০` unchanged); with `keep_digits` ASCII digits stay |
| `non_ascii` | any non-ASCII text: Bengali, emoji, accented letters | unchanged (okkhor would panic) |
| `url` | `http://`, `https://`, `ftp://`, `www.` links, and bare domains with a common TLD (`x.com`, `example.com.bd`); ends at whitespace, trailing `.,;:!?'"` and unbalanced `)` are not part of it | unchanged (`keep_urls`, default on) |
| `email` | `local@domain.tld` | unchanged (`keep_emails`, default on) |
| `verbatim` | `{...}` (no nesting; an unclosed `{` is ordinary text) | the text inside, braces removed (`verbatim`, default off) |

Bengali digits count as digits here, which deviates from the reference grammar on purpose: it only
knows ASCII digits and would turn already-Bengali `১০:৩০` into `১০ঃ৩০` and `১.৫` into `১।৫`.

Splitting cannot change the phonetic result: okkhor treats every non-letter (space, digit,
non-ASCII) the same as the start or end of the text when it looks at neighbours, and the only
rules that look for a following digit (`.` and `:`) are handled inside the `number` segment.

Options (Rust `Config`, Python keyword arguments):

| option | default | meaning |
|---|---|---|
| `keep_urls` | `true` | URLs and bare domains stay as typed |
| `keep_emails` | `true` | e-mail addresses stay as typed |
| `keep_digits` | `false` | ASCII digits stay ASCII (Avro writes ০–৯) |
| `verbatim` | `false` | `{...}` spans are copied without the braces |

Bare-domain TLDs recognised: `com net org edu gov info io co me app dev ai xyz bd in uk us`.

## Limits

- Avro only. Other schemes (Khipro, which okkhor also ships behind a feature; probhat; ITRANS)
  are not exposed.
- English words inside Banglish are transliterated too (`use` → উসে). Use `{use}` with
  `verbatim=True`, or type them the Avro way (`iuj`).
- য় / ড় / ঢ় come out as single code points (U+09DF, U+09DC, U+09DD), the form
  `banglakit.normalize` also produces. This is **not NFC** (NFC splits them into base + nukta
  U+09BC); apply NFC yourself if you need it. `ry` gives র + ZWJ + ্য (র‍্য, "ra-phala" shape),
  `,,` gives hasanta + ZWNJ, as in Avro.
- `rrr` differs from the reference grammar (see above).
- ASCII punctuation is Avro punctuation even next to Bengali text: `লিংক:` → `লিংকঃ`, `আছি.` → `আছি।`,
  `$` → ৳, `^` → ঁ. Type ``:` `` / ``.` `` for a literal colon / full stop, or use `verbatim`.
