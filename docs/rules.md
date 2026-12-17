# banglakit normalizer: rule catalog

This file describes every rule in `banglakit-normalize`, in the order the pipeline runs them:

`form → khanda_ta → zero_width → sign_order → nukta → email → url → emoji → digits → punctuation → whitespace`

(Digits runs after the web rules so it can skip URLs and e-mail addresses; see D2.)

Each section says what the rule changes, why, the exact code points, examples, what it never
touches, which options and profiles turn it on, and where the facts come from. Everything here is
written by the banglakit authors from the Unicode Standard and the Unicode Character Database. No
code, table or test data from csebuetnlp/normalizer (CC BY-NC-SA 4.0) was used. Nothing from
bnunicodenormalizer (MIT) is ported (see `THIRD_PARTY_NOTICES.md`).

Notation:

- Examples are Rust string escapes: `"\u{0995}\u{09BE}"`. When a Bengali glyph is shown next to an
  escape it is only a reading aid; the escape is the truth.
- `→` means "the rule turns the left side into the right side". "unchanged" means the rule returns
  its input borrowed (no allocation).
- Sections marked **⚠ Plan issue** describe a place where the plan
  (`docs/superpowers/plans/2026-12-17-v0.1-normalizer.md`) is wrong, incomplete or will break an
  invariant. They are recommendations; the plan owner decides.
- Sections marked **Ambiguous, left alone** list inputs the rule deliberately does not touch.

Locale: in v0.1 no rule behaves differently for `bn-BD` and `bn-IN`. Both spellings (for example
bn-BD `সরকারি`, bn-IN `সরকারী`) are valid text and no rule rewrites spelling.

Profiles (from the plan):

| option | Minimal | Standard | Mt |
|---|---|---|---|
| form | Nfc | Nfc | Nfkc |
| khanda_ta, zero_width, sign_order, nukta (Composed) | on | on | on |
| digits | Keep | Keep | Keep |
| emails / urls / emoji | Keep | Keep | Keep |
| punctuation | Keep | Standard | Ascii |
| collapse_whitespace | false | true | true |

## Sources

- **[U-ch12]** The Unicode Standard, Version 16.0, Chapter 12 "South and Central Asia-I",
  section 12.1 Devanagari (rules R9, R10; danda and double danda) and section 12.2 Bengali
  (Bangla): "Khanda Ta", "Ya-phalaa", "Interaction of Repha and Ya-phalaa", "Two-Part Vowel
  Signs", "Vowel Letters" (Table 12-11), "Jihvamuliya and Upadhmaniya".
  https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-12/
- **[UAX15]** Unicode Standard Annex #15, Unicode Normalization Forms. https://www.unicode.org/reports/tr15/
- **[CE]** `CompositionExclusions.txt`, UCD 18.0.0 (2026-02-03), lines for U+09DC, U+09DD, U+09DF.
  https://www.unicode.org/Public/UCD/latest/ucd/CompositionExclusions.txt
- **[UD]** `UnicodeData.txt`, UCD 18.0.0: decomposition and canonical combining class fields.
- **[ED]** `emoji-data.txt`, UCD 18.0.0 (2026-01-30): `Extended_Pictographic`, `Emoji_Modifier`,
  `Emoji_Component`, `Emoji_Presentation`. https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-data.txt
- **[UTS51]** Unicode Technical Standard #51, Unicode Emoji (ZWJ sequences, modifier sequences,
  flag sequences, keycap sequences). https://www.unicode.org/reports/tr51/
- **[UAX29]** Unicode Standard Annex #29, Text Segmentation (extended grapheme clusters).
- **[RFC3986]** URI Generic Syntax; **[RFC5322]** Internet Message Format (address syntax, used
  loosely).

Facts checked against the data files (UCD 18.0.0):

| code point | name | gc | ccc | decomposition | composition exclusion |
|---|---|---|---|---|---|
| U+09BC | BENGALI SIGN NUKTA | Mn | 7 | | |
| U+09CD | BENGALI SIGN VIRAMA (hasanta) | Mn | 9 | | |
| U+0981 | BENGALI SIGN CANDRABINDU | Mn | 0 | | |
| U+09CB | BENGALI VOWEL SIGN O | Mc | 0 | U+09C7 U+09BE | no (NFC composes it) |
| U+09CC | BENGALI VOWEL SIGN AU | Mc | 0 | U+09C7 U+09D7 | no (NFC composes it) |
| U+09CE | BENGALI LETTER KHANDA TA | Lo | 0 | | |
| U+09DC | BENGALI LETTER RRA (ড়) | Lo | 0 | U+09A1 U+09BC | **yes** |
| U+09DD | BENGALI LETTER RHA (ঢ়) | Lo | 0 | U+09A2 U+09BC | **yes** |
| U+09DF | BENGALI LETTER YYA (য়) | Lo | 0 | U+09AF U+09BC | **yes** |
| U+0964 | DEVANAGARI DANDA (দাঁড়ি) | Po | 0 | | |
| U+0965 | DEVANAGARI DOUBLE DANDA | Po | 0 | | |

---

## 1. `form` — Unicode normalization form

**What it changes.** Applies Unicode normalization: NFC (default) or NFKC (`Form::Nfkc`, Mt
profile). For Bengali this means:

- Two-part vowel signs written in two code points are composed:
  `U+09C7 U+09BE` → `U+09CB` (ো), `U+09C7 U+09D7` → `U+09CC` (ৌ).
- Combining marks with non-zero combining class are put in canonical order. In Bengali that means
  nukta (ccc 7) goes before hasanta (ccc 9): `"\u{0995}\u{09CD}\u{09BC}"` → `"\u{0995}\u{09BC}\u{09CD}"`.
- The three nukta letters are **decomposed**, because they are composition exclusions [CE]:
  `U+09DC` → `U+09A1 U+09BC`, `U+09DD` → `U+09A2 U+09BC`, `U+09DF` → `U+09AF U+09BC`.
  The `nukta` rule (section 5) runs afterwards and composes them back if `NuktaStyle::Composed`.
- NFKC additionally folds compatibility characters: full-width Latin and digits
  (`"\u{FF21}"` → `"A"`), NBSP and other fixed-width spaces → U+0020, `…` (U+2026) → `...`,
  ligatures (`ﬁ` → `fi`), superscripts (`²` → `2`), `™` → `TM`, `½` → `1⁄2` (with U+2044).

**Why.** The same visible word can be stored in several byte sequences. Search, deduplication,
tokenizers and model vocabularies need one spelling. NFC is lossless; NFKC is lossy and is only on
in the Mt profile, where folding look-alike characters helps models.

**Examples.**
- `"\u{0995}\u{09C7}\u{09BE}"` → `"\u{0995}\u{09CB}"` (কো)
- `"\u{0995}\u{09C7}\u{09D7}"` → `"\u{0995}\u{09CC}"` (কৌ)
- `"\u{09AA}\u{09BE}\u{09DF}\u{09C7}"` → `"\u{09AA}\u{09BE}\u{09AF}\u{09BC}\u{09C7}"` (form alone; nukta rule restores U+09DF)
- Nfkc: `"\u{FF21}\u{FF11}"` → `"A1"`; `"\u{09E7}\u{00A0}\u{099F}\u{09BE}\u{0995}\u{09BE}"` → NBSP becomes U+0020
- Already-NFC input (checked with a quick check) → unchanged, borrowed.

**Never touches.** Bengali digits (U+09E6–U+09EF have no compatibility mapping), danda, ZWJ/ZWNJ,
spelling. NFC never changes the meaning of text.

**Options / profiles.** `Config.form`: `Nfc` (Minimal, Standard), `Nfkc` (Mt). Disable with
`disabled: [Form]`.

**⚠ Plan issue (idempotence, F1).** `form` runs once, first. Later rules can create a new
composable pair that `form` never sees again:
- `zero_width` deletes `U+200B` in `"\u{0995}\u{09C7}\u{200B}\u{09BE}"`, leaving decomposed
  `U+09C7 U+09BE`;
- `sign_order` moves candrabindu out of `"\u{0995}\u{09C7}\u{0981}\u{09BE}"`.
A second `clean()` then composes U+09CB, so `clean(clean(x)) != clean(x)` and the Task 10
property test will fail. **Fix:** `sign_order` (which is always on) finishes each cluster by
composing `U+09C7 U+09BE` → `U+09CB` and `U+09C7 U+09D7` → `U+09CC` when the form is NFC/NFKC.
This is the only composition NFC does inside Bengali besides the excluded nukta letters, so a
local step is enough (no second full NFC pass).

**Sources.** [UAX15], [CE], [UD], [U-ch12] "Two-Part Vowel Signs".

---

## 2. `khanda_ta` — old khanda-ta encoding

**What it changes.** Replaces the pre-Unicode-4.1 encoding of khanda ta
`U+09A4 U+09CD U+200D` (TA, VIRAMA, ZERO WIDTH JOINER) with `U+09CE` BENGALI LETTER KHANDA TA (ৎ).

**Why.** The Unicode Standard (ch. 12, "Khanda Ta") says that versions before 4.1 recommended the
sequence `<ta, virama, ZWJ>` for khanda ta "in all circumstances", that U+09CE should be used in new
text, and that users should expect the older form in existing text. Both forms look the same but
compare as different strings, so words like উৎসব, হঠাৎ, ভবিষ্যৎ, সৎ split into two spellings.

**Examples.**
- `"\u{0989}\u{09A4}\u{09CD}\u{200D}\u{09B8}\u{09AC}"` → `"\u{0989}\u{09CE}\u{09B8}\u{09AC}"` (উৎসব)
- `"\u{09B9}\u{09A0}\u{09BE}\u{09A4}\u{09CD}\u{200D}"` → `"\u{09B9}\u{09A0}\u{09BE}\u{09CE}"` (হঠাৎ, word-final)
- `"\u{09A4}\u{09CD}\u{09A4}"` (ত্ত conjunct) → unchanged
- `"\u{09A4}\u{09CD}\u{200C}\u{09A4}"` (ত্‌ত, explicit hasanta via ZWNJ) → unchanged
- `"\u{09A4}\u{09CD}"` (ত্ with visible hasanta, no joiner) → unchanged

**Never touches.** TA + VIRAMA without ZWJ; TA + VIRAMA + ZWNJ (the standard's way to show an
explicit hasanta); any other consonant + VIRAMA + ZWJ; non-Bengali scripts (Devanagari
`U+0924 U+094D U+200D` is a half form and stays).

**Must run before `zero_width`.** At word end (`"…\u{09A4}\u{09CD}\u{200D} "`) the ZWJ has no
Bengali letter after it, so `zero_width` would delete it and leave a visible hasanta (ত্), losing
the khanda ta. The plan's order is correct.

**⚠ Plan issue (idempotence, K1).** The match is exact, but `zero_width` (which runs later) deletes
invisible characters and collapses repeated joiners. Inputs such as
`"\u{09A4}\u{09CD}\u{200D}\u{200D}"` or `"\u{09A4}\u{09CD}\u{200B}\u{200D}"` are not matched on
the first pass, get cleaned by `zero_width` into the exact pattern, and are converted only on the
second pass, so `clean` is not idempotent. **Fix:** match
`U+09A4 [U+200B U+FEFF U+2060 U+00AD]* U+09CD [U+09CD or those]* U+200D [U+200D or those]*` and
replace the whole match with U+09CE (implemented). A repeated hasanta is accepted for the same
reason: `sign_order` collapses `ত্্‍` to `ত্‍` after this rule has run.

**Ambiguous, left alone.** The standard says modern khanda ta is not used before ত থ ন ব ম য র,
but the pre-4.1 rule said `<ta, virama, ZWJ>` "in all circumstances", so we convert in every
context, including before those consonants. We do not try to guess whether a plain `ত্` (no
joiner) was meant as khanda ta.

**Options / profiles.** On in all profiles; disable with `disabled: [KhandaTa]`. No style option.

**Sources.** [U-ch12] "Khanda Ta" and Figure 12-14.

---

## 3. `zero_width` — invisible characters and joiners

**What it changes.**
- Always deletes: U+200B ZERO WIDTH SPACE, U+FEFF ZERO WIDTH NO-BREAK SPACE (BOM), U+2060 WORD
  JOINER, U+00AD SOFT HYPHEN.
- U+200D ZERO WIDTH JOINER (ZWJ) and U+200C ZERO WIDTH NON-JOINER (ZWNJ): "previous" and "next"
  mean the nearest visible chars (the always-deleted invisibles above are skipped).
  - **Foreign text is never changed.** If the previous char is a letter or combining mark of a
    script other than Bengali (and not part of an emoji: VS16, the keycap mark and pictographs
    such as Ⓜ are excluded), the whole joiner run is left exactly as it is. This keeps Persian and
    Arabic ZWNJ (`می‌خواهم`), Malayalam chillu ZWJ (`ന്‍`), Devanagari half forms and Latin
    ligature control (`Auf‌lage`).
  - Otherwise a joiner is kept only when it does a job, else deleted:
    - (a) Bengali: previous char is an assigned Bengali letter or sign (including hasanta, nukta,
      U+0981–U+0983; also U+1CF5/U+1CF6, see Z2) **and** next char is a Bengali letter or sign.
      A Bengali digit, currency sign or other symbol before the joiner is not enough (nothing
      shapes across it, and `digits` may turn it into ASCII later);
    - (b) emoji ZWJ sequence: the ZWJ sits between two `Extended_Pictographic` chars (skipping
      VS16, skin tones and tags back to the base; see Z1 below). Regional indicators do not
      count: grapheme rules (UAX #29 GB11) never join a flag with ZWJ, so `emoji` would replace
      the flag alone and leave a stray ZWJ.
  - Stray joiners at the start or end of the text, after whitespace, punctuation, digits or
    symbols are deleted.
  - Within a kept Bengali/emoji run, a repeat of the same joiner collapses to one.
- **Keeps NFC text in NFC.** Deleting an invisible can join marks that NFC would reorder or
  compose (`"\u{09CD}\u{200D}\u{093C}"` → hasanta + Devanagari nukta, which NFC orders as
  `"\u{093C}\u{09CD}"`; `"e\u{200B}\u{0301}"` → `"é"`). If the input was in NFC (as `form` leaves it,
  nukta letters aside), the output is put back into NFC, so a second `clean` changes nothing. Input
  that was not NFC (`form` disabled) only loses the invisibles.

**Why.** Copy-paste from web pages, Word and PDF leaves ZWSP and BOM inside words; they break
search and tokenization and carry no meaning. ZWJ and ZWNJ do carry meaning in Bengali:
- `র + ZWJ + ্ + য` (`"\u{09B0}\u{200D}\u{09CD}\u{09AF}"`, র‍্য as in র‍্যাব) asks for ra followed by
  ya-phalaa. Without the ZWJ, `র্য` is shown with a reph on ya. The standard (ch. 12, "Interaction
  of Repha and Ya-phalaa") adopts exactly this ZWJ convention.
- `ক + ্ + ZWNJ + ষ` (`"\u{0995}\u{09CD}\u{200C}\u{09B7}"`) shows ক্‌ষ with a visible hasanta
  instead of the ক্ষ conjunct (ch. 12, Figure 12-14 describes the same for ত্‌ত).
- ZWJ before hasanta + ya after any consonant (`ক‍্য`) is allowed by the standard ("not necessary
  but can be present"), so it is kept too.

**Examples.**
- `"\u{09AC}\u{09BE}\u{0982}\u{200B}\u{09B2}\u{09BE}"` → `"\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}"` (বাংলা)
- `"\u{FEFF}\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}"` → BOM removed
- `"\u{09B0}\u{200D}\u{09CD}\u{09AF}\u{09BE}\u{09AC}"` (র‍্যাব) → unchanged
- `"\u{0995}\u{09CD}\u{200C}\u{09B7}"` → unchanged
- `" \u{200D}\u{0995}"` → `" \u{0995}"` (stray ZWJ after a space)
- `"\u{0995}\u{09CD}\u{200C}\u{200C}\u{09B7}"` → `"\u{0995}\u{09CD}\u{200C}\u{09B7}"`
- `"\u{0915}\u{094D}\u{200D}\u{0937}"` (Devanagari half form) → unchanged
- `"\u{0645}\u{06CC}\u{200C}\u{062E}\u{0648}\u{0627}\u{0647}\u{0645}"` (Persian می‌خواهم) → unchanged
- `"\u{0D28}\u{0D4D}\u{200D} "` (Malayalam chillu ന്‍, word-final) → unchanged
- `"\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"` (family) → unchanged
- `"abc\u{200D}def"` → unchanged (after a Latin letter)
- `"\u{09E6}\u{200C}\u{0985}"` → `"\u{09E6}\u{0985}"` (after a Bengali digit)
- `"\u{0964}\u{200D}\u{0915}"` → `"\u{0964}\u{0915}"` (after danda)

**Never touches.** Visible characters. Joiners after a letter or mark of another script, and
emoji ZWJ sequences (rule b). Variation selectors U+FE0E/U+FE0F (they belong to emoji/text presentation).

**⚠ Plan issue (Z1, emoji ZWJ with VS16 or skin tone; implemented).** The plan's test (b) says "prev and next are
emoji per the `is_emoji_start` predicate" (Extended_Pictographic or Regional_Indicator). In real
ZWJ sequences the character **before** the ZWJ is often not Extended_Pictographic:
- `❤️‍🔥` = `U+2764 U+FE0F U+200D U+1F525` (prev is U+FE0F VARIATION SELECTOR-16);
- `🏳️‍🌈` = `U+1F3F3 U+FE0F U+200D U+1F308`;
- `👩🏽‍💻` = `U+1F469 U+1F3FD U+200D U+1F4BB` (prev is U+1F3FD, an Emoji_Modifier; [ED] lists
  U+1F3FB–U+1F3FF as Emoji_Modifier / Emoji_Component, **not** Extended_Pictographic).
With the plan's predicate these ZWJs are deleted and the emoji splits into two (❤️🔥, 👩🏽💻).
**Fix:** for (b), "prev" is the previous char after skipping U+FE0F and U+1F3FB–U+1F3FF (and tag
chars U+E0020–U+E007F); "next" must be Extended_Pictographic. Simpler equivalent: keep a ZWJ when
it lies inside an extended grapheme cluster [UAX29] whose first char is Extended_Pictographic.

**⚠ Plan issue (Z2, jihvamuliya/upadhmaniya; implemented).** Ch. 12 says Bangla writes U+1CF5 VEDIC SIGN
JIHVAMULIYA / U+1CF6 VEDIC SIGN UPADHMANIYA followed by ZWNJ before a consonant to get a linear
form. Those code points are outside U+0980–U+09FF, so rule (a) deletes that ZWNJ. Rare; **fix:**
treat U+1CF5 and U+1CF6 as Bengali for the "previous char" test.

**Ambiguous, left alone.**
- `র + ZWNJ + ্ + য` (`"\u{09B0}\u{200C}\u{09CD}\u{09AF}"`): common in bn-BD text converted from
  Bijoy encodings (for example র‌্যাব). The standard's spelling uses ZWJ. We keep the ZWNJ (rule a
  keeps it) and do **not** rewrite it to ZWJ in v0.1; a later opt-in option could.
- A mixed run `ZWJ ZWNJ` between Bengali letters: both are kept (only runs of the same joiner
  collapse). Fonts disagree on what this means.
- ZWJ after a vowel sign and before a letter (`"\u{0995}\u{09BE}\u{200D}\u{0995}"`): meaningless
  but allowed by rule (a), kept.
- U+200B between two Bengali words with no space (`"\u{0986}\u{09AE}\u{09BF}\u{200B}\u{09AF}\u{09BE}\u{0987}"`):
  ZWSP there was a word-break hint; deleting it joins the words. The plan deletes it; we keep that
  (inserting a space would be a guess), but it is listed in `docs/differences.md` if a reference
  library differs.

**Options / profiles.** On in all profiles; disable with `disabled: [ZeroWidth]`.

**Sources.** [U-ch12] "Interaction of Repha and Ya-phalaa", "Khanda Ta" (ZWNJ after hasant),
"Jihvamuliya and Upadhmaniya", 12.1 "Sample Half-Forms"; [UTS51] ZWJ sequences; [ED].

---

## 4. `sign_order` — mark order and duplicated signs

Works per Bengali cluster: one consonant (or independent vowel) and the marks after it.

**What it changes.**
1. Nukta U+09BC moves directly after its consonant (before any vowel sign).
   `"\u{09AF}\u{09BE}\u{09BC}"` → `"\u{09AF}\u{09BC}\u{09BE}"`.
2. Candrabindu U+0981, anusvara U+0982, visarga U+0983 move after the vowel sign.
   `"\u{0995}\u{0981}\u{09BE}"` → `"\u{0995}\u{09BE}\u{0981}"` (কাঁ).
3. The same sign repeated back to back collapses to one: any vowel sign (U+09BE–U+09CC, U+09D7,
   U+09E2, U+09E3), hasanta U+09CD, nukta U+09BC, and U+0981–U+0983.
   `"\u{0995}\u{09BE}\u{09BE}"` → `"\u{0995}\u{09BE}"`; `"\u{0995}\u{09CD}\u{09CD}"` → `"\u{0995}\u{09CD}"`;
   `"\u{0995}\u{0981}\u{0981}"` → `"\u{0995}\u{0981}"`.
4. (from ⚠ F1 above) after reordering, compose `U+09C7 U+09BE` → U+09CB and `U+09C7 U+09D7` → U+09CC.

**Why.** Unicode's rendering rules (ch. 12.1, R9 and R10, which Bengali follows) put nukta
immediately after the consonant and bindus (candrabindu, anusvara) after all vowel signs. Typing
candrabindu before the kar is a very common error: the text looks right in some fonts but compares
unequal to the correct spelling (চাঁদ typed as চ + ঁ + া + দ). Doubled kar and hasanta come from
double key presses and render as dotted circles.

**More examples.**
- `"\u{099A}\u{0981}\u{09BE}\u{09A6}"` → `"\u{099A}\u{09BE}\u{0981}\u{09A6}"` (চাঁদ)
- `"\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}\u{09A6}\u{09C7}\u{09B6}"` (বাংলাদেশ) → unchanged, borrowed
- `"\u{0995}\u{09BF}\u{09BE}"` (two different vowel signs) → unchanged
- `"\u{0995}\u{09C7}\u{0981}\u{09BE}"` → `"\u{0995}\u{09CB}\u{0981}"` (with step 4)

**Never touches.** Two **different** vowel signs (ambiguous: which one did the writer mean?).
Marks with no base (a vowel sign at the start of text or after a space): they are kept as they are;
we do not invent a base. Non-Bengali scripts.

**Ambiguous, left alone.**
- `কিা`, `কেু` and any two different vowel signs.
- A vowel sign after an independent vowel (`"\u{0986}\u{09BE}"`): invalid, but we do not guess.
- Hasanta followed by a vowel sign (`"\u{0995}\u{09CD}\u{09BE}"`): invalid, kept.
- Anusvara and candrabindu on the same cluster (`"\u{0995}\u{09BE}\u{0981}\u{0982}"`): kept, order unchanged.

**⚠ Plan gap (S1, decomposed independent vowels).** Ch. 12 Table 12-11 lists sequences that
"should not be used": `U+0985 U+09BE` (অা) for আ U+0986, `U+098B U+09C3` for ৠ U+09E0,
`U+098C U+09E2` for ৡ U+09E1. NFC does not fix these (they are not canonical equivalents). They
appear in bad OCR and old converters. **Recommendation:** add them to `sign_order` (or a new rule).
Do **not** touch `U+0989 U+09BE` (উা) or `U+0985 U+09D7` (অৗ): ch. 12 Table 12-12 lists them as
valid Kokborok diphthong letters.

**Options / profiles.** On in all profiles; disable with `disabled: [SignOrder]`.

**Sources.** [U-ch12] 12.1 R9, R10; 12.2 "Two-Part Vowel Signs", Tables 12-11 and 12-12.
Logic written from these rules, not ported.

---

## 5. `nukta` — nukta letter style

**What it changes.**
- `NuktaStyle::Composed` (default): `U+09A1 U+09BC` → U+09DC (ড়), `U+09A2 U+09BC` → U+09DD (ঢ়),
  `U+09AF U+09BC` → U+09DF (য়).
- `NuktaStyle::Decomposed`: the reverse (this is what NFC already produces).

**Why.** U+09DC, U+09DD, U+09DF are composition exclusions [CE], so NFC and NFKC always decompose
them. Most keyboards (Avro, Bijoy layouts, phone keyboards) produce the precomposed letters, and
many existing corpora and vocabularies use them. Composed keeps text the way people type it;
Decomposed gives strict NFC output. Decision D1 in the plan picks Composed.

Note: with Composed, the output is **not NFC**. Anyone who needs strict NFC sets
`nukta = Decomposed`.

**Examples.**
- `"\u{09AF}\u{09BC}"` → `"\u{09DF}"`; `"\u{09A1}\u{09BC}"` → `"\u{09DC}"`; `"\u{09A2}\u{09BC}"` → `"\u{09DD}"`
- `"\u{09AA}\u{09BE}\u{09AF}\u{09BC}\u{09C7}"` → `"\u{09AA}\u{09BE}\u{09DF}\u{09C7}"` (পায়ে)
- Decomposed: `"\u{09DF}"` → `"\u{09AF}\u{09BC}"`
- `"\u{0921}\u{093C}"` (Devanagari ड़) → unchanged in both styles

**Never touches.** Other consonants with nukta (for example `U+0995 U+09BC`, used in some loanword
transcriptions): there is no precomposed Bengali letter for them. Devanagari, Gurmukhi and other
scripts' nukta. U+09F0/U+09F1 (Assamese ra/wa).

**Options / profiles.** `Config.nukta`: Composed in all profiles. Disable with `disabled: [Nukta]`
(then the text keeps whatever `form` produced: decomposed).

**Sources.** [CE], [UD], [UAX15].

---

## 6. `digits` — Bengali and ASCII digits

**What it changes.**
- `DigitStyle::Ascii`: U+09E6–U+09EF (০–৯) → U+0030–U+0039.
- `DigitStyle::Bengali`: U+0030–U+0039 → U+09E6–U+09EF.
- `DigitStyle::Keep` (all profiles): rule not in the pipeline.

**Why.** Bengali text mixes both digit sets (`২০২৬` and `2026`). PII detection (v0.2) and many models
want one set. Bengali digit U+09E6+n has the same value as ASCII digit n.

**Examples.**
- Ascii: `"\u{09E7}\u{09E8}\u{09E9}"` → `"123"`; `"\u{09F3}\u{09EB}\u{09E6}\u{09E6}"` → `"\u{09F3}500"` (৳৫০০)
- Bengali: `"123"` → `"\u{09E7}\u{09E8}\u{09E9}"`; `"COVID-19"`, `"A4"`, `"https://a.com/2026"`,
  `"user12@x.com"` unchanged; `"iPhone 15"` → `"iPhone \u{09E7}\u{09EB}"`

**Bengali mode, protected tokens (D2, implemented).** The text is split into tokens at whitespace
and at dari / double dari. A token is left alone if it contains `://`, `www.`, `@` or any ASCII
letter. Dari counts as a separator because `punctuation` (which runs later) adds or removes the
space next to it; that way a second `clean` sees the same tokens. Ascii mode converts every Bengali
digit, also inside URLs.

**Never touches.** Bengali currency numerators and fraction signs U+09F4–U+09F9 and the rupee sign
U+09F3 (they are not decimal digits). Other Indic digits (Devanagari ०–९ U+0966–U+096F stay).
Full-width digits (only NFKC folds them).

**⚠ Plan issue (D2, digits inside URLs, emails and Latin words; implemented as above).** In the
original plan `digits` ran **before** `email`
and `url`. With `DigitStyle::Bengali` and `emails/urls = Keep`, `"https://a.com/2026"` becomes
`"https://a.com/\u{09E8}\u{09E6}\u{09E8}\u{09E6}"` (a broken link), `user12@x.com` breaks, and
`COVID-19`, `H2O`, `iPhone 15` change. **Fix (recommended):** in Bengali mode convert only ASCII
digit runs that are not inside a URL or e-mail match and not adjacent to an ASCII letter. Simplest
way: move `digits` after `url` in the fixed order and let it skip spans the URL/e-mail regexes
match (they are needed anyway). Ascii mode is safe as is.

**Options / profiles.** `Config.digits`; Keep in every profile; opt in per call (`digits="ascii"`).

**Sources.** [UD] (Nd, numeric values of U+09E6–U+09EF).

---

## 7. `email` — e-mail addresses

**What it changes.** Finds e-mail addresses and keeps, removes or replaces them
(`Replace::Keep | Remove | Token(String)`).

Pattern (written for this project, deliberately loose): local part of ASCII letters, digits and
`. _ % + -`, one `@`, a domain of labels of ASCII letters/digits/hyphen separated by dots, ending in
a TLD of 2+ letters. Bengali digits U+09E6–U+09EF count as digits (ascii `digits` turns them
into ASCII later, and the address must be found the same way on a second `clean`). Trailing `.`,
`।`, `,`, `)`, `"` are not part of the match. ZWJ/ZWNJ right
after the address belong to it (`zero_width` keeps a joiner after a Latin letter; once the address
is replaced the joiner would be stray, and a second `clean` would delete it).

**Why.** For MT and LLM training, personal addresses are noise and privacy risk; replacing them with
a token keeps the sentence shape. Runs before `url` so the URL pattern never eats the domain part.

**Examples.**
- Token("<EMAIL>"): `"mail me@example.com now"` → `"mail <EMAIL> now"`
- Remove: the address becomes one space, never nothing (two words are never glued):
  `"mail me@example.com now"` → `"mail   now"`; the whitespace rule collapses it later
- `"\u{0987}\u{09AE}\u{09C7}\u{0987}\u{09B2}: info@shop.com.bd\u{0964}"` → `"…: <EMAIL>\u{0964}"`
- Keep: rule not in pipeline.

**Never touches.** `@handles` without a domain (`@rahim`), text where `@` has spaces around it.

**Ambiguous, left alone.** Internationalized addresses with Bengali characters in the local part or
domain: not matched in v0.1.

**Options / profiles.** `Config.emails`; Keep in every profile. Python: `emails="remove"` or
`emails="token:<EMAIL>"`.

**Sources.** [RFC5322] (address shape only; the full grammar is not implemented).

---

## 8. `url` — web addresses

**What it changes.** Finds URLs and keeps, removes or replaces them. Matches `http://`, `https://`
(any case), and `www.`-prefixed hosts, after an ASCII word boundary (`xhttp://` is not a URL, but
one glued to Bengali text or an emoji is). The match stops at whitespace, Bengali letters and signs
(U+0980–U+09E5, U+09F0–U+09FF), `।` (U+0964), `॥` (U+0965), `<`, `>`, double quotes (ASCII and
curly), U+201A/U+201B/U+201E/U+201F and guillemets. It does not end in `.`, `,`, `!`, `?`, `:`,
`;`, `)`, `]`, `'` or a curly single quote. Bengali digits U+09E6–U+09EF do not stop a URL, and
curly single quotes behave like `'`, because `digits` and Ascii `punctuation` turn them into those
ASCII chars later; a URL must end in the same place on a second `clean`. Remove replaces a URL
with one space.

**Why.** URLs are long, rare tokens that models cannot translate. Replacing them with a token keeps
sentence structure.

**Examples.**
- `"\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8} https://example.com/x?a=1 \u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"` →
  `"\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8} <URL> \u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"`
- `"www.example.com"` → `"<URL>"`
- `"https://a.com\u{0964}"` → `"<URL>\u{0964}"`
- `"(https://a.com)"` → `"(<URL>)"`

**Never touches.** Bare domains without scheme or `www.` (`example.com`: too many false positives
with abbreviations like `U.S.` and file names). E-mails (already handled).

**Ambiguous, left alone.** Hosts with Bengali letters (the `.বাংলা` TLD exists) are not matched:
Bengali letters stop a URL, so `"https://a.com\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8}"` keeps the
Bengali word outside the URL, and `https://\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}.…` is not a URL.

**Options / profiles.** `Config.urls`; Keep in every profile.

**Sources.** [RFC3986] (scheme/host shape).

---

## 9. `emoji` — emoji

**What it changes.** Walks extended grapheme clusters [UAX29] and keeps, removes or replaces each
cluster that is an emoji. One cluster is one emoji, so skin tones, ZWJ families and flags become
one token. Adjacent emoji are not merged: each cluster gets its own token (`"👍👍"` →
`"<EMOJI><EMOJI>"`). Remove replaces each emoji with one space. A cluster must start with a
pictograph, an `Emoji_Presentation` char, a skin tone, a keycap base or a regional indicator; when a
skin tone is glued to something that cannot take one (`"\u{0985}\u{1F3FD}"` is a single cluster),
the part before it is judged on its own and the skin tone tail becomes its own emoji
(`"\u{0985}<EMOJI>"`), so the letter is never lost.

**Why.** Emoji carry sentiment but are noise for MT; a token keeps the position.

**Examples.**
- `"\u{09AD}\u{09BE}\u{09B2}\u{09CB} \u{1F44D}\u{1F3FD}"` → `"\u{09AD}\u{09BE}\u{09B2}\u{09CB} <EMOJI>"`
- `"\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"` → `"<EMOJI>"` (one token)
- `"\u{1F1E7}\u{1F1E9}"` (🇧🇩) → `"<EMOJI>"`
- `"123 # *"` → unchanged
- Bengali text with ZWJ (র‍্যাব) → unchanged

**Never touches.** Digits, `#`, `*` alone (they have Emoji=Yes but are not Extended_Pictographic).
Bengali, Latin and other letters.

**⚠ Plan issue (E1, text symbols counted as emoji).** The plan's predicate is "Extended_Pictographic
or Regional_Indicator". [ED] lists many ordinary text symbols as Extended_Pictographic:
U+00A9 ©, U+00AE ®, U+2122 ™, U+203C ‼, U+2049 ⁉, U+2194–U+2199 arrows, U+25B6 ▶, U+263A ☺, and
others. With `emoji = Remove`, `"© ২০২৬"` loses the copyright sign and `"Brand™"` loses ™.
**Fix:** a cluster is an emoji if it (i) starts with an `Emoji_Presentation` char, or (ii) contains
U+FE0F, or (iii) contains an Emoji_Modifier U+1F3FB–U+1F3FF, or (iv) contains ZWJ between
pictographs, or (v) is a regional-indicator pair, or (vi) is a keycap sequence (contains U+20E3).
A bare text-default pictograph (©, ™, ▶) is left alone. Generate the `Emoji_Presentation` ranges
with the same script as the Extended_Pictographic table.

**⚠ Plan issue (E2, keycaps).** `#️⃣` (`U+0023 U+FE0F U+20E3`) and `1️⃣` start with a non-pictographic
char, so the plan's `is_emoji_start` misses them. Rule (vi) above covers them.

**Ambiguous, left alone.**
- Text presentation request `U+2764 U+FE0E` (❤︎): the writer asked for a text glyph; we treat it
  as not emoji.
- `Remove` between two words with no space (`"\u{09AD}\u{09BE}\u{09B2}\u{09CB}\u{1F44D}\u{0996}\u{09C1}\u{09AC}"`):
  decided (plan amendment): every Remove (emoji, url, email) puts one space in place of the
  removed text, so the words are not glued; `whitespace` collapses extra spaces.

**Options / profiles.** `Config.emoji`; Keep in every profile.

**Sources.** [ED], [UTS51] sections on ZWJ, modifier, flag and keycap sequences, [UAX29].

---

## 10. `punctuation` — dari and punctuation style

**What it changes.**

`PunctStyle::Standard`:
- Space before dari removed: `"\u{0995}\u{09A5}\u{09BE} \u{0964}"` → `"\u{0995}\u{09A5}\u{09BE}\u{0964}"`.
  "Space" is any Unicode whitespace except line breaks (tab, NBSP U+00A0, thin space U+2009,
  ideographic space U+3000, ...), the same set `whitespace` turns into one ASCII space; a line
  break before a dari stays. Double dari `॥` gets exactly the same spacing as `।`.
- One space after dari (or double dari) when a letter follows directly: `"\u{0995}\u{09A5}\u{09BE}\u{0964}\u{098F}\u{09B0}\u{09AA}\u{09B0}"` → `"…\u{0964} \u{098F}…"`.
- ASCII pipe `|` used as a dari: replaced by U+0964 only when the previous char is Bengali and the
  next is a space or end of text: `"\u{0995}\u{09A5}\u{09BE}|"` → `"\u{0995}\u{09A5}\u{09BE}\u{0964}"`.
  `"a|b"` unchanged.
- Two dari in a row → double dari: `"\u{0964}\u{0964}"` → `"\u{0965}"`.

`PunctStyle::Ascii` (Mt profile) = Standard plus:
- `“ ”` (U+201C, U+201D) → `"`; `‘ ’` (U+2018, U+2019) → `'`;
- em dash U+2014 and en dash U+2013 → `-`;
- `…` U+2026 → `...`.

**Why.** Dari is the Bengali full stop (ch. 12.1: U+0964/U+0965 are common punctuation for the
scripts of India). Typists put a space before it, skip the space after it, or type `|` on keyboards
without it. Double danda marks the end of a verse in traditional text; typists write it as `।।`.

**Never touches.**
- Dari before a closing quote or bracket: `"\u{0995}\u{09A5}\u{09BE}\u{0964}\u{201D}"` stays (no space inserted).
- Dari followed by a digit or another dari.
- Full stop `.` in Bengali text (some writers use it; converting it would break numbers and URLs).
- `|` between Latin or digits (tables, shell commands).
- Dari is **never** converted to `.` (not even in Ascii style).
- `Standard` never changes quotes or dashes.

**Ambiguous, left alone.**
- `"\u{0995}\u{09A5}\u{09BE} |"` (pipe after a space): not converted; could be a table separator.
- Three or more dari `"।।।"`: unchanged (only exactly two become `॥`; rare, emphatic).
- Apostrophe-like U+2019 inside English words (`don’t`) becomes `'` in Ascii style: intended.

**Options / profiles.** `Config.punctuation`: Keep (Minimal), Standard (Standard), Ascii (Mt).

**Sources.** [U-ch12] 12.1 "Punctuation" (danda, double danda).

---

## 11. `whitespace` — spaces and line breaks

**What it changes** (only when `collapse_whitespace = true`):
- CRLF and lone CR → LF: `"a\r\nb"` → `"a\nb"`.
- Unicode spaces → ASCII space: U+00A0 NBSP, U+1680, U+2000–U+200A (incl. U+2009 THIN SPACE),
  U+202F, U+205F, U+3000 IDEOGRAPHIC SPACE; tab U+0009 too.
- Runs of spaces/tabs → one space: `"\u{098F}\u{0995}  \t \u{09A6}\u{09C1}\u{0987}"` → `"\u{098F}\u{0995} \u{09A6}\u{09C1}\u{0987}"`.
- 3 or more newlines → 2 (keep paragraph breaks).
- Each line trimmed; whole text trimmed. `"   "` → `""`.

**Why.** Web and PDF text carries NBSP, thin spaces and Windows line ends; tokenizers then split
differently on the same text.

**Never touches.** Zero-width characters (that is `zero_width`'s job; U+200B is not whitespace).
Single or double newlines.

**Recommendation.** Also map U+2028 LINE SEPARATOR, U+2029 PARAGRAPH SEPARATOR and U+0085 NEL to
`\n`, and U+000B/U+000C to a space; the plan does not list them.

**Ambiguous, left alone.** Indentation and poetry layout are lost because lines are trimmed. Users
who need them turn off `collapse_whitespace`.

**Options / profiles.** `Config.collapse_whitespace`: false (Minimal), true (Standard, Mt).

**Sources.** [UD] (General_Category Zs), UAX #14 / Unicode ch. 5 "Newline Guidelines" for CR, LF, NEL, LS, PS.

---

## Summary of ⚠ plan issues

| id | rule | problem | fix |
|---|---|---|---|
| F1 | form / sign_order | later rules leave `U+09C7 U+09BE` decomposed → not idempotent | `sign_order` composes ো/ৌ at the end |
| K1 | khanda_ta | repeated ZWJ or ZWSP inside ত্‍ fixed only on 2nd pass → not idempotent | match skips removable invisibles and repeated ZWJ |
| Z1 | zero_width | ZWJ after U+FE0F or skin tone deleted → ❤️‍🔥, 👩🏽‍💻 split | skip FE0F/modifiers/tags when looking back, or use grapheme clusters |
| Z2 | zero_width | ZWNJ after U+1CF5/U+1CF6 deleted | treat U+1CF5/U+1CF6 as Bengali |
| S1 | sign_order | অ+া, ঋ+ৃ, ঌ+ৢ not fixed (Table 12-11) | add mapping; keep উা, অৗ (Kokborok) |
| D2 | digits | Bengali mode breaks URLs, e-mails, `COVID-19` | skip URL/e-mail spans and Latin-adjacent digits; run after url |
| E1 | emoji | ©, ®, ™, ‼, ▶ treated as emoji | require Emoji_Presentation, FE0F, modifier, ZWJ, RI pair or keycap |
| E2 | emoji | keycaps `#️⃣` missed | count clusters with U+20E3 |
