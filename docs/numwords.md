# numwords: spoken-form Bengali for TTS

`banglakit.numwords` (Rust crate `banglakit-numwords`) turns numbers, dates, times, amounts,
percentages and ID numbers in Bengali text into Bengali words, for text-to-speech. Locales
`bn-BD` (default) and `bn-IN`. Output is NFC (য় ড় ঢ় written as base letter + nukta U+09BC);
run `banglakit.normalize` afterwards if you need the composed letters.

## Sources

| source | used for | license |
|---|---|---|
| Unicode CLDR `common/rbnf/bn.xml`, `%spellout-cardinal`, `%spellout-ordinal`, `%digits-ordinal` (main `4a097b06`, 2026-12-17; rules identical to `release-49`) <https://github.com/unicode-org/cldr/blob/main/common/rbnf/bn.xml> | primary source: words 0–99, hundreds (`<n>শো`), হাজার / লাখ / কোটি, দশমিক, ordinals | Unicode License v3 (file header: `Unicode-DFS-2016`); see `THIRD_PARTY_NOTICES.md` |
| Wiktionary, `Module:number list/data/bn` <https://en.wiktionary.org/wiki/Module:number_list/data/bn> | cross-check of every word 0–99, 100, 10^3…10^10 | facts only, nothing copied |
| Wikipedia, "Bengali numerals" (en) and "বাংলা সংখ্যা পদ্ধতি" (bn) | cross-check of 0–30 and the powers of ten; variants (বিশ/কুড়ি, ত্রিশ/তিরিশ, লক্ষ/লাখ) | facts only, nothing copied |

Bengali `num2words`-style packages on PyPI were not read (some are GPL); nothing here is derived
from them.

The 0–99 test (`cardinal_0_to_100_matches_cldr`) holds a verbatim copy of the CLDR words and
asserts our output equals it except for the overrides below. A separate test checks words against
Wiktionary/Wikipedia.

## CLDR vs Wiktionary, and what we chose

An automated comparison of CLDR and Wiktionary over 0–99 found three differences; CLDR and
Wikipedia also differ on 20.

| n | CLDR | Wiktionary | bn-BD | bn-IN | why |
|---|---|---|---|---|---|
| 14 | চৌদ্দ | চোদ্দো | চৌদ্দ | চোদ্দো | চৌদ্দ is the Bangladeshi spelling (CLDR); চোদ্দো the West Bengal one |
| 20 | কুড়ি | বিশ, কুড়ি | বিশ | কুড়ি | option `twenty`; বিশ is standard in Bangladesh, কুড়ি common in West Bengal |
| 52 | বায়ান্ন | বাহান্ন | বায়ান্ন | বাহান্ন | বায়ান্ন is the Bangladeshi form (বায়ান্নর ভাষা আন্দোলন); বাহান্ন West Bengal |
| 88 | অষ্টআশি | অষ্টাশি | অষ্টাশি | অষ্টাশি | অষ্টআশি looks like a CLDR spelling slip; অষ্টাশি (also আটাশি) is what is written |
| ≥ 10^9 | আরব, খরব | একশ কোটি, হাজার কোটি | repeated কোটি | repeated কোটি | আরব/খরব are Hindi words, not used in Bengali |
| negative | ঋণ | – | মাইনাস | মাইনাস | option `negative`; মাইনাস is what newsreaders say (temperatures, scores) |

Other spelling variants that exist but are not produced: ত্রিশ/তিরিশ (we use ত্রিশ), উনআশি/উনাশি
(উনআশি, both sources), একশো/একশ (একশো, CLDR; Bangla Academy reformed spelling), দুইশো/দুশো (দুইশো
in both locales, see open questions).

## Number functions

| function | example (bn-BD) |
|---|---|
| `to_words(n)` | 12345678 → এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর; 10^9 → একশো কোটি; 10^14 → এক কোটি কোটি; -5 → মাইনাস পাঁচ |
| `number_words("…")` (Python: `to_words("…")` / float) | "১,২৫,০০০.৫০" → এক লাখ পঁচিশ হাজার দশমিক পাঁচ শূন্য |
| `ordinal(n)` | 1–10: প্রথম দ্বিতীয় তৃতীয় চতুর্থ পঞ্চম ষষ্ঠ সপ্তম অষ্টম নবম দশম; then cardinal + তম (এগারোতম, একুশতম); 0 শূন্যতম |
| `year_words(y)` | 1100–1999 in hundreds: 1971 উনিশশো একাত্তর, 1431 (বঙ্গাব্দ) চৌদ্দশো একত্রিশ; all other years cardinal: 2025 দুই হাজার পঁচিশ |
| `date_day_words(d)` | 1 পয়লা, 2 দোসরা, 3 তেসরা, 4 চৌঠা, 5–18 cardinal + ই (পাঁচই … আঠারোই), 19–31 cardinal + এ (উনিশে, বিশে, একুশে … একত্রিশে) |
| `digits_words(s)` | "+880 1712" → প্লাস আট আট শূন্য এক সাত এক দুই |

Grouping is Indian: hundreds `<n>শো`, then হাজার (10^3), লাখ/লক্ষ (10^5), কোটি (10^7); the crore
count is read recursively, so every `i128` works. Decimals: integer part, দশমিক, then each
fraction digit.

Years: "উনিশশো একাত্তর" for 19xx is the universal spoken form in both countries; for 2000+
"দুই হাজার পঁচিশ" is used (the hundreds form "বিশশো পঁচিশ" is not). Years before 1100 are read
as cardinals.

## Locale differences (bn-BD vs bn-IN)

| | bn-BD | bn-IN | option |
|---|---|---|---|
| 10^5 | লাখ | লক্ষ | `lakh="lakh"/"lakkho"` |
| 20 | বিশ | কুড়ি | `twenty="bish"/"kuri"` |
| 14, 52 | চৌদ্দ, বায়ান্ন | চোদ্দো, বাহান্ন | – |
| ₹ / Rs / INR | রুপি | টাকা | `rupee="rupi"/"taka"` (in West Bengal the rupee is called টাকা) |
| clock hours | একটা দুইটা তিনটা চারটা … ছয়টা … নয়টা | একটা দুটো তিনটে চারটে … ছটা … নটা | – |
| `২টা` / `২টো` / `২টি` | দুইটা / দুটো / দুটি | দুটো / দুটো / দুটি | – |
| ৳, Tk, BDT | টাকা | টাকা | – |

The date day 20 is বিশে in both locales (the `-শে` form is built on বিশ).

## Verbalizers

The text is scanned once. A *numeric chunk* is a run of digits (ASCII or Bengali) where
`, . : / - –` may appear between two digits. Each chunk is read by the first enabled verbalizer
that matches, in this order. Every verbalizer can be disabled (`disable=["range"]`); a disabled
one falls through to the next. `Verbalizer.explain(text)` lists each replacement with the
verbalizer that made it.

| id | reads | examples (bn-BD) |
|---|---|---|
| `ids` | phone numbers, NID, birth registration, Aadhaar, PAN, passport, EPIC (found by `banglakit.pii`, any confidence), digit by digit; letters kept | `০১৭১২-৩৪৫৬৭৮` → শূন্য এক সাত এক দুই তিন চার পাঁচ ছয় সাত আট; `ABCPD1234E` → ABCPD এক দুই তিন চার E |
| `date` | `DD/MM/YYYY`, `DD-MM-YY`, `DD.MM.YYYY`, `YYYY-MM-DD`, `YYYY/MM/DD` (day ≤ 31, month ≤ 12; DD/MM in both locales); a day before a month name (Gregorian in Bengali or English, or a Bengali calendar month), with or without ১লা/২রা/৪ঠা/৫ই/২১শে; a 4-digit year after a month name (or month + day); `১০-১২ ডিসেম্বর` | `17/12/2026` → সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ; `২৫ বৈশাখ` → পঁচিশে বৈশাখ; `১লা বৈশাখ` → পয়লা বৈশাখ; `17 December` → সতেরোই ডিসেম্বর |
| `time` | `h:mm`, `h:mm:ss` (h ≤ 24), optional am/pm (am, pm, a.m., p.m., এএম, পিএম, পূর্বাহ্ণ, অপরাহ্ণ); time ranges | `10:30` → দশটা ত্রিশ মিনিট; `2:30 pm` → দুপুর দুইটা ত্রিশ মিনিট; `14:05` → দুপুর দুইটা পাঁচ মিনিট |
| `currency` | ৳ Tk Tk. TK BDT ₹ Rs Rs. INR $ US$ USD € EUR £ GBP before the amount; ৳ Tk BDT টাকা ₹ INR রুপি ডলার ইউরো পাউন্ড … after it; 1–2 decimals as পয়সা/সেন্ট/পেনি; a scale word after (কোটি, million …) | `৳১২.৫০` → বারো টাকা পঞ্চাশ পয়সা; `১২.৫০ টাকার` → বারো টাকা পঞ্চাশ পয়সার; `৳৫ কোটি` → পাঁচ কোটি টাকা; `$1.5 billion` → এক দশমিক পাঁচ বিলিয়ন ডলার |
| `percent` | `%` or `٪` after a number or range | `১২.৫%` → বারো দশমিক পাঁচ শতাংশ |
| `ordinal` | ম য় র্থ ষ্ঠ তম, st nd rd th glued to an integer | `২য়` → দ্বিতীয়; `১১তম` → এগারোতম; `21st` → একুশতম |
| `year` | a 4-digit number before সাল, সন, খ্রিস্টাব্দ, খ্রিষ্টাব্দ, খ্রি., বঙ্গাব্দ, হিজরি, ইং (with endings: সালে, সালের …) | `১৯৭১ সালে` → উনিশশো একাত্তর সালে |
| `counter` | a classifier glued to an integer: টা টি টে টো খানা খানি গুলো গুলি জন গাছা (with endings: টায়, জনের) | `৫টা` → পাঁচটা; `২টি` → দুটি |
| `range` | `a-b` or `a–b` with a < b, no leading zeros, b at most one digit longer than a (or `YYYY-YY`) | `১০-১২` → দশ থেকে বারো; `২০২৫-২৬` → দুই হাজার পঁচিশ থেকে ছাব্বিশ; `৩-১` stays তিন-এক |
| `number` | everything else: integers with Indian or Western grouping, decimals, negatives (`-` after a space/bracket or at the start); plain integers with a leading 0 or more than 10 digits digit by digit; other shapes split at `/ : -` with separators kept; a chunk starting with 0, or dash-joined / after `+` with 7+ digits, digit by digit | `১,০০,০০০` → এক লাখ; `-৫` → মাইনাস পাঁচ; `০০৭` → শূন্য শূন্য সাত; `5.0/5` → পাঁচ দশমিক শূন্য/পাঁচ |

Time periods are added when am/pm is given or the hour is 0 or ≥ 13, unless a period word
(সকাল, দুপুর, বিকেল, বিকাল, সন্ধ্যা, রাত, ভোর) already precedes the time: 0–3 রাত, 4–5 ভোর,
6–11 সকাল, 12–14 দুপুর, 15–17 বিকেল, 18–19 সন্ধ্যা, 20–23 রাত. `time="colloquial"`: `:15` সোয়া,
`:30` সাড়ে (1:30 দেড়টা, 2:30 আড়াইটা), `:45` পৌনে + next hour; other minutes as `minutes`.

### Neighbouring words

- **No doubled unit.** If the text already writes the unit the verbalizer would add, that word is
  consumed instead of repeated, and any ending stays outside the span: `৯:৪৫ মিনিটে` → নয়টা
  পঁয়তাল্লিশ মিনিটে; `৳৫০০ টাকার` → পাঁচশো টাকার; `২০% শতাংশ` → বিশ শতাংশ; `১০:৩০:১৫ সেকেন্ডে`.
  A clock `টা`/`টায়` glued to the time is consumed too: `১০:৩০টায়` → দশটা ত্রিশ মিনিটে.
- **Price suffix.** `/-` and `/=` after an amount are dropped and covered by the replacement span:
  `৫০০/- টাকা`, `৳৫০০/-`, `Tk 1,200/-` → পাঁচশো টাকা, ….
- **Spacing.** When a spoken form ends (or starts) next to a letter, one space is added:
  `১০০%সবাই` → একশো শতাংশ সবাই; `সবাই১০০` → সবাই একশো. Not added after a span that ended in a
  word (inflections stay glued) or before a classifier/ordinal/day suffix.

### What is left unchanged (by design)

- Digits glued to ASCII letters or `_` (`MP3`, `H2O`, `5G`, `v1.2`) — codes and words, not
  numbers. Currency codes and the suffixes st/nd/rd/th, am/pm are the exceptions (`Tk500`, `21st`),
  and an ASCII code must not touch any other letter or digit (`12BDT০` is left alone).
- E-mail addresses (found by `banglakit.pii`), and a number that runs into one.
- Digits of other scripts (Devanagari etc.).

The property tests check: no panic; output contains no ASCII/Bengali digit when the input has no
ASCII letter and no `@`; `verbalize(verbalize(x)) == verbalize(x)`; batch equals map; explain spans
index the input; `to_words` is injective.

## Open questions (conventions chosen without a source that settles them)

1. **20 in bn-IN = কুড়ি** (CLDR) — may sound informal in news-style West Bengal text; `twenty="bish"`.
2. **Negative = মাইনাস**, not CLDR's ঋণ.
3. **A bare 4-digit number is a cardinal** (`১৯৭১` → এক হাজার নয়শো একাত্তর); only সাল/month context
   makes it a year. Reading every 1100–1999 as a year would misread amounts.
4. **Time default `দশটা ত্রিশ মিনিট`**, not the colloquial `সাড়ে দশটা`.
5. **Phone/ID digits** are separated by single spaces, group separators dropped, `+` read প্লাস,
   0 read শূন্য (not জিরো).
6. **₹ in bn-IN is টাকা**.
7. **দুইশো in bn-IN** (CLDR); spoken West Bengal is often দুশো, তিনশো (same), ছশো, নশো.
8. **Ungrouped integers with more than 10 digits** are read digit by digit (they are IDs or account
   numbers far more often than amounts).
