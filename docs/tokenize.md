# Tokenizer (`banglakit-tokenize`, `banglakit.tokenize`)

Sentence and word tokenization for Bengali text (`bn-BD`, `bn-IN`). Two hand-written single-pass
scanners, no regular expressions, no external data. Every decision is a named rule that can be
switched on or off (`enable=` / `disable=` in Python, `Config::enable` / `disable` in Rust).
Today both locales give the same output; the locale is accepted on every function so that
locale-specific rules can be added without an API change.

## Sentences

### Terminators

| char | code point | rule |
|---|---|---|
| `।` dari, `॥` double dari | U+0964, U+0965 | `dari` |
| `?` `!` `‼` `⁇` `⁈` `⁉` `؟` `？` `！` | | `question` |
| `.` | U+002E | `period` (with the exceptions below) |
| `…`, `..`, `...` (any run of 2+ dots), spaced `. . .` | U+2026 | `ellipsis` |
| `\|` (ASCII vertical line) when the previous non-space char is Bengali | U+007C | `pipe` |

A sentence ends after the whole **terminator run**: consecutive terminators (`?!`, `!!!`, `।।`),
closing quotes and brackets (`।”`, `?)`, `!’`) with `closing_quotes`, a verse number between
dandas (`॥১॥`) with `dari`, and a spaced ellipsis (`আমি . . .`). Curly closing quotes (`”` `’` `»`)
after spaces still close (`…. ”`). ASCII `"` and `'` close only when no word follows them directly
(`খাই।"নতুন"` opens a new sentence with the quote).

`!`, `?` and dandas always end a sentence (also when glued: `ভালো আছি।তুমি?` gives 2 sentences),
except inside a URL.

### When `.` does not end a sentence

`.` ends a sentence only when the end of the text, whitespace, a closer, a quote or another
terminator follows. So `3.14`, `৩.১৪`, `a.com`, `এ.কে.এম` and `ভালো.আমি` never split. Then:

| rule | example (no split) |
|---|---|
| `abbreviations` | `ডা. রহিম`, `(সা.)`, `প্রা. লি.`, `Dr. Rahman`, `No. 5` |
| `initials` | `এ. কে. ফজলুল হক`, `বি.এ. পাস`, `J. K. Rowling`, `5 p.m. on` |
| `list_numbers` | `১. প্রথমে …`, `আছে: ১. জেন্ডার, ২. ঋণ` (1–3 digits, first in the sentence or line, or after `, ; : ( -` or a dash). Also with a dari: `১। প্রথম। ২। দ্বিতীয়।`, `ক। …`; a colon before the enumerator starts a new sentence (`নিয়মাবলী:` / `১। প্রথম নিয়ম।`). A number that ends a sentence (`বয়স ২৫। সে`) still splits |
| `lowercase_next` | `e.g. this` (next word starts with an ASCII lowercase letter) |
| `urls` | `https://a.com/x?y=1.` (the URL is skipped whole; trailing `.` is not part of it) |

**Initials:** a word of one grapheme cluster with a letter (`এ`, `কে`, `J`) unless it is a common
sentence-final particle: না তো কি কী যে সে গো রে হে তা নি ও বা ছি যা খা নে দে হাঁ হ্যাঁ. A word
glued to a previous `.` (`বি.এ.`, `পি.এইচ.ডি.`, `U.S.A.`, `p.m.`) is an initial when it is
Bengali with up to 3 grapheme clusters, one ASCII letter, or up to 3 ASCII capitals; lowercase
ASCII words are not (`info@example.com.bd.` ends the sentence).

### Newlines

Option `newlines`: `"paragraph"` (default) — only a blank line (two line breaks with only spaces
between, or U+2029) ends a sentence, a single line break is like a space; `"line"` — every line
break ends a sentence. `\r\n` is one line break.

### Visarga as abbreviation mark

`মোঃ`, `ডাঃ`, `প্রকৌঃ`: Bengali writers often use visarga (U+0983) as the abbreviation mark. It is a
Bengali sign, so it belongs to the word and is never a terminator; nothing special is needed.

## Abbreviation list

Our own compilation (no list copied from another project), from common Bengali news / official
usage, checked against the first 20 MB of CC-100 Bengali (`data/bn-100mb.txt`). Counts of the
form + `.` in that sample: `ড.` 678, `আ.` 526, `মো.` 333, `ক.` 179 (initial), `ডা.` 154, `মি.`
148, `সা.` 73, `রা.` 71, `রহ.` 64, `লে.` 53, `লি.` 25, `অব.` 20, `পৃ.` 18, `জে.` 18, `মু.` 15,
`মে.` 12, `খ্রি.` 9, `Dr.` 9. The visarga forms are as common (`মোঃ` 536, `মো:` 250, `ডাঃ` 49).

| group | entries (without the dot) |
|---|---|
| titles, name parts | ডা ড প্রফে প্রফ প্রো অধ্যা অধ্য মো মোহা মু মুহা মোসা মোছা মি সৈ ইঞ্জি ইঞ্জ অ্যাড অ্যাডভ এড ব্যারি |
| honorifics | সা রা আ রহ |
| ranks | লে লেফ মে মেজ জে জেনা ক্যা ক্যাপ্ট কর্নে ব্রি ব্রিগে কমা স্কো অব |
| companies | লি প্রা কোং কো |
| dates, references | খ্রি খ্রিস্টা খ্রিষ্টা খৃ খৃষ্টা বঙ্গা হি ইং বাং তাং পৃ সং অনু দ্র নং ক্র সম্পা পূ |
| units | গ্রা (and মি, লি above; সে.মি. / কি.মি. work through the glued rule) |
| Latin letter names | এফ এইচ এম এন কিউ ডব্লিউ এক্স জেড (not আর, এস, এল: ordinary words) |
| English | Mr Mrs Ms Dr Prof Sr Jr St Mt vs etc al Inc Ltd Co Corp No Nos Vol pp Fig Jan Feb Mar Apr Jun Jul Aug Sep Sept Oct Nov Dec Dept Govt Gen Col Lt Capt Maj Sgt Rev Hon Adv Engr approx Md Mst Mohd |

Bengali entries match exactly; English entries exactly or in all capitals (`DR.`), so the word
`no.` still ends a sentence while `No. 5` does not. Add your own with
`abbreviations=["সহ"]` (Python) / `Config::abbreviations` (Rust); a trailing dot is ignored. The
list is available as `abbreviations()`.

## Words

Whitespace separates tokens and is never part of one. Token kinds:

| kind | what |
|---|---|
| `word` | letters of any script with their combining signs (vowel signs, hasanta, nukta, chandrabindu, visarga), ZWJ / ZWNJ after a letter (`র‍্যাব`, `ক্‌ষ`, `ত্‍`), digits glued to letters (`১০টি`, `২য়`, `MP3`), an abbreviation with its dot (`ডা.`) |
| `number` | digits only (Bengali, ASCII, any script), with `,` / `.` between digits (`১,২৫,০০০.৫০`, `3.14`) |
| `punct` | one punctuation char (ASCII chars of Unicode category P, `\|`, dandas, quotes, dashes, `…`, CJK / full-width punctuation), or a run of `.` |
| `url` | `http://`, `https://`, `ftp://` or `www.` + URL chars, after a non-ASCII-alphanumeric char; ends at whitespace, Bengali letters, dandas, `< > "`; trailing `. , ; : ! ? '` and unmatched `)` `]` excluded |
| `email` | ASCII `local@domain.tld`, TLD 2+ letters |
| `emoji` | one emoji sequence (skin tone, ZWJ join, flag pair, keycap, VS16); text-default pictographs alone (`©`, `❤`) are `symbol` |
| `symbol` | anything else visible (`৳ ₹ $ + = © °`), with combining marks after it |
| `other` | controls, invisible format chars on their own (ZWSP, stray ZWJ, BOM, direction marks), private use |

Word rules:

| rule | default | effect |
|---|---|---|
| `numbers` | on | `,` / `.` between two digits stay inside the token |
| `urls`, `emails`, `emoji` | on | one token each (off: split like other text; emoji become `symbol`) |
| `apostrophes` | on | `'` / `’` between two letters stay inside (`don't`, `দু’জন`, `আ'লীগ`) |
| `hyphenated` | **off** | `-` / U+2010 between two letters stay inside (`খেলা-ধুলা`) |
| `split_scripts` | on | a word breaks where Bengali letters meet ASCII letters (`ফেসবুকFacebook`, `দেখুনhttps://…`) |
| `abbreviations` | on | a listed abbreviation keeps its dot (`ডা.`, `Dr.`) |
| option `punct` | `True` | `False` drops `punct` tokens |

Offsets: Rust `start`/`end` are UTF-8 byte offsets (`&text[t.start..t.end] == t.text`) and
`char_start`/`char_end` count chars; Python `start`/`end` are code points
(`text[t.start:t.end] == t.text`) and `byte_start`/`byte_end` bytes.

## Invariants (proptest)

- Sentences: each is non-empty, starts and ends with non-whitespace, they are in order and do not
  overlap, and everything between them (and before the first / after the last) is whitespace. So
  `text == gap_0 + s_1 + gap_1 + … + s_n + gap_n` and no non-whitespace char is lost or duplicated.
- Words: tokens are in order, do not overlap, contain no whitespace, slice the input at their
  offsets; with `punct` on, everything between tokens is whitespace.
- Batch output equals mapping the single-text function; bn-BD equals bn-IN.

## Why not UAX #29

Unicode's sentence rules decide `.` by the case of the next letter (Bengali has none) and know no
abbreviations; its word rules split URLs and e-mail addresses into pieces and do not keep an
abbreviation's dot. A hand-written pass gives Bengali-specific rules and is faster.
Grapheme clusters (for emoji and initials) do come from `unicode-segmentation` (UAX #29).

## Throughput

First 20 MB of CC-100 Bengali (19.9 MB, 129,646 lines), Rust, one call per line, AMD Ryzen 5 5600G:
`sentences` ~450 MB/s single thread, `words` ~250 MB/s single thread; batch (12 threads) see the
README. Reproduce:
`cargo run --release -p banglakit-tokenize --example tokenize_throughput -- data/bn-100mb.txt --limit-mb 20 --batch`.

## Open questions

- Ellipsis ends a sentence by default; many writers use `...` as a pause inside a sentence
  (`disable=["ellipsis"]`).
- `hyphenated` is off (`খেলা-ধুলা` → 3 tokens), like most tokenizers.
- `.` glued to a following letter never splits (`ভালো.আমি` stays one sentence).
- One abbreviation list for both locales.
- Emoji tables are a second copy of normalize's generated table (normalize keeps its helpers
  private); moving them to `banglakit-core` would remove the copy.
