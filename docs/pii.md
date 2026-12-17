# PII detection (`banglakit.pii`)

What each detector finds, how sure it is, how false positives are kept down, and
where each format comes from. Checked 2026-12-17. Where only a secondary source was
found, this page says so; treat those formats as best effort and report corrections.

All examples here are constructed values, not real people's numbers.

## Detectors

| id | default in | shape (after Bengali digits → ASCII) | base confidence |
|---|---|---|---|
| `bd_nid` | bn-BD | 10, 13 or 17 digits; 17 = birth year (1900–2099) + 13 | Low |
| `bd_birth_reg` | bn-BD | 17 digits starting with the birth year (1900–2099) | Low |
| `bd_phone` | bn-BD | `01[3-9]` + 8 digits; or `880` / `+880` / `00880` / `+88 0` + `1[3-9]` + 8 digits | Medium with `+`/`00`, else Low |
| `bd_passport` | bn-BD | `AB1234567` (2 letters + 7 digits) or `A12345678` (1 letter + 8 digits) | Low |
| `in_phone` | bn-IN | `[6-9]` + 9 digits; optional `+91` / `0091` / `91` / trunk `0` | Medium with `+`/`00`, else Low |
| `aadhaar` | bn-IN | 12 digits, first 2–9, Verhoeff check digit; plain or `dddd dddd dddd` / `dddd-dddd-dddd` | Verified (no match if the checksum fails) |
| `pan` | bn-IN | `AAA` + holder type `[ABCFGHJLPT]` + letter + 4 digits + letter | Medium |
| `in_passport` | bn-IN | 1 letter + 7 digits | Low |
| `epic` | bn-IN | 3 letters + 7 digits | Low |
| `email` | both | ASCII `local@domain.tld`, alphabetic TLD | Medium |

Letters must be upper case (`abcpd1234e` is not a PAN): lower-case shapes are far
more often ordinary words and codes. Any kind can be enabled for any locale with
`kinds=[...]`.

Phones: one space, hyphen or dot may sit between any two digits
(`017-1234-5678`, `+880 1712 345678`, `98765 43210`), but every digit group must
have at least 2 digits (`9 6 2 2 2 2 2 2 0 2` is not a phone). Landlines are not
detected (see Open questions).

## Confidence

- **Verified**: the shape matches and a checksum passes. Only Aadhaar has a public checksum.
- **Medium**: the shape matches and a context keyword is within 30 chars
  (`Config::context_window`) before or after it; or the shape identifies the kind by
  itself: e-mail, PAN, a phone written with `+`/`00` and its country code.
- **Low**: the shape only. Bare 10/13/17-digit runs, bare phones, passport and EPIC shapes
  are also common for order numbers, account numbers and codes.

Deviation from the original brief ("Low = format only"): e-mail, PAN and
international-format phones get Medium without a keyword, because nothing else
in normal text has those shapes. Bare shapes stay Low.

`scan` returns every confidence by default (`min_confidence="low"`); `redact`
uses `"medium"`. A `Scanner` uses its own `min_confidence` for both.

### Context keywords

Matched case-insensitively. English keywords must sit at word boundaries (`pan` does not
match in `panel` or `bd_pan`); Bengali keywords are substrings. য় ড় ঢ় match whether
written as one code point (U+09DF etc., what keyboards type) or as letter + nukta (NFC).
Our own redaction labels (`<PAN>`, `<BD_PHONE>`) are not context.

| kind | keywords |
|---|---|
| `bd_nid` | nid, national id, id card, id no, voter id, smart card, এনআইডি, জাতীয় পরিচয়, পরিচয়পত্র, আইডি কার্ড, আইডি নম্বর, আইডি নং, ভোটার আইডি, স্মার্ট কার্ড |
| `bd_birth_reg` | birth registration, birth reg, birth certificate, brn, bdris, জন্ম নিবন্ধন, জন্মনিবন্ধন, জন্ম সনদ, জন্মসনদ |
| `bd_phone` | phone, mobile, mob, cell, tel, contact, call, whatsapp, imo, bkash, nagad, মোবাইল, ফোন, যোগাযোগ, হোয়াটসঅ্যাপ, বিকাশ, নগদ |
| `in_phone` | phone, mobile, mob, cell, tel, contact, call, whatsapp, upi, paytm, মোবাইল, ফোন, যোগাযোগ, হোয়াটসঅ্যাপ |
| `aadhaar` | aadhaar, aadhar, uidai, uid, আধার |
| `pan` | pan, permanent account, income tax, প্যান |
| `bd_passport`, `in_passport` | passport, pp no, পাসপোর্ট |
| `epic` | epic, voter, elector, ভোটার, সচিত্র পরিচয়পত্র |
| `email` | email, e-mail, mail, ইমেইল, ই-মেইল |

## Bengali digits and offsets

The scanner folds ০-৯ (U+09E6–U+09EF) to 0-9 one char for one char, runs the
detectors on the folded text, and maps every span back through a byte-offset
table. So `Detection.text` is exactly what was written (`০১৭১২-৩৪৫৬৭৮`), and:

- Rust: `start`/`end` are byte offsets (`&text[d.start..d.end] == d.text`),
  `char_start`/`char_end` are char (Unicode scalar) offsets.
- Python: `start`/`end` are code-point offsets (`text[d.start:d.end] == d.text`),
  `byte_start`/`byte_end` index the UTF-8 encoding.

Text without a Bengali digit is not copied. Other digit scripts (Devanagari,
full-width) are not folded.

## False positives

1. **Boundaries.** The `regex` crate has no look-around, so every match is checked
   afterwards and retried one char later if rejected. A match is rejected if
   - an ASCII letter, digit or `_` touches it, or a `+` it did not take sits before it;
   - it starts/ends with a digit and `.`, `,`, `/` or `-` plus another digit continues it
     (`12.5`, `1,234`, `12-34`);
   - it is grouped with spaces and a group of 1–4 digits continues it across one space
     (a card number `1234 5678 9012 3456` holds no Aadhaar).
   Every rule is checked on both sides, so two glued numbers reject each other.
   E-mails use their own rule: no address char (`A-Z a-z 0-9 . _ % + - @`) may touch
   them, except a sentence-ending `.`.
2. **Overlaps.** All candidates of all enabled detectors are ranked by confidence, then
   nearest context keyword, then specificity
   (`email > aadhaar > pan > epic > bd_passport > in_passport > bd_phone > in_phone > bd_nid > bd_birth_reg`),
   then length; the best is kept and everything overlapping it dropped. `min_confidence`
   is applied after this, so raising it only removes detections, never changes them.
3. **17 digits: NID or birth registration?** Both start with the birth year and have no
   checksum; they cannot be told apart by shape. The nearest keyword decides
   (`জন্ম নিবন্ধন 1990…` → `bd_birth_reg`, Medium; `NID 1990…` → `bd_nid`, Medium). With no
   keyword the result is one `bd_nid` detection at Low. With only `bd_birth_reg`
   enabled, it is reported as `bd_birth_reg`.
4. **Redaction re-scans.** Removing one detection can let a neighbour that was glued to it
   stand alone. `redact` therefore scans its own output again (at most 4 passes) until
   nothing is found. Property test: re-scanning any redacted text finds nothing.

## Sources

Bangladesh
- Mobile prefixes 013–019 (011 closed, 010/012 unallocated) under BTRC's National
  Numbering Plan; country code +880. The BTRC plan itself was not found online;
  secondary: The Daily Star, [GP and Banglalink get new number series](https://www.thedailystar.net/node/1624651),
  [Banglalink brings 014](https://www.thedailystar.net/node/1666927),
  [BTRC to introduce separate SIM series for IoT/M2M](https://www.thedailystar.net/business/news/btrc-introduce-separate-sim-series-iot-m2m-devices-4050931)
  (mentions 13-digit `01…` numbers under NNP 2017);
  [Wikipedia: Telephone numbers in Bangladesh](https://en.wikipedia.org/wiki/Telephone_numbers_in_Bangladesh).
- NID lengths 10, 13, 17: UK Home Office,
  [Country information note: Documentation, Bangladesh (Nov 2024)](https://www.gov.uk/government/publications/bangladesh-country-policy-and-information-notes/country-information-note-documentation-bangladesh-november-2024-accessible),
  section 1.3 ("can be 10, 13 or 17 digits long"); 10 digits on the smart card (2.1.4).
  The 17-digit form = birth year + 13 digits is widely documented but not in that source.
- Birth registration number (BRN), 17 digits starting with the birth year, issued through
  BDRIS ([bdris.gov.bd](https://bdris.gov.bd)). Not verified from a primary document.
- Passport: the same UK note confirms MRPs (since 2010) and e-passports (since 2020) but not
  the number format. `AB1234567` / `A12345678` follow the ICAO
  [Doc 9303](https://www.icao.int/publications/pages/publication.aspx?docnum=9303) limit
  of 9 characters and observed documents; **unverified**, Low confidence only.

India
- Mobile: 10 digits starting 6–9, country code +91, trunk 0, under DoT's National Numbering
  Plan 2003. TRAI, [recommendations on the numbering plan, 29 May 2020 (PDF)](https://www.trai.gov.in/sites/default/files/2024-09/Recommendations_29052020.pdf) (regulator document; read via search summary, not in full).
- Aadhaar: 12 digits, first digit not 0 or 1, last digit a Verhoeff check digit. UIDAI's
  numbering document was not reached; secondary:
  [Microsoft Purview: India Aadhaar number](https://learn.microsoft.com/en-us/purview/sit-defn-india-unique-identification-number).
  Verhoeff algorithm: J. Verhoeff, *Error Detecting Decimal Codes*, Mathematical Centre
  Tracts 29, Amsterdam 1969; tables as in
  [Wikipedia: Verhoeff algorithm](https://en.wikipedia.org/wiki/Verhoeff_algorithm).
  Our implementation is written from the tables and tested with the published examples
  (`236` → 3, `12345` → 1, `123456789012` → 0).
- PAN: Income Tax Department, [About PAN](https://incometaxindia.gov.in/Documents/about-pan.htm)
  and [FAQs on PAN](https://www.incometaxindia.gov.in/documents/d/guest/faqs-on-permanent-account-number):
  10 characters, 4th = holder status (P, C, H, F, A, T, …; B, L, J, G complete the list),
  5th = first letter of surname / name, last = a check character whose algorithm is not
  published (so PAN is not Verified).
- EPIC: 3 letters (constituency-wise code) + 7 digits. ECI's manual was not reached;
  secondary: [Microsoft Purview: India voter ID card](https://learn.microsoft.com/en-us/purview/sit-defn-india-voter-id-card).
  Older state-specific formats with slashes are not detected.
- Passport: 1 letter + 7 digits. Secondary only (passport data pages; ICAO Doc 9303);
  Low confidence only.

No code, regex tables or test data were taken from other PII libraries
(python-stdnum is LGPL; Microsoft Purview definitions are documentation only).

## Open questions

- Bare phones and NIDs are Low, so the default `redact` (`min_confidence="medium"`)
  leaves `01712345678` with no keyword nearby. Over-redaction is the safer failure for
  PII; consider `redact(..., min_confidence="low")` for datasets.
- BD/IN landlines (`02-…`, `031-…`, `033 …`) are not detected: too ambiguous without
  an area-code table. On CC-100 Bengali, 10-digit landlines show up as `bd_nid` Low.
- BTRC's 13-digit `01…` numbers (IoT/M2M) are not detected.
- Aadhaar Virtual ID (16 digits), BD TIN, IN GSTIN, bank accounts and cards are not covered.

## Future: `banglakit[ner]`

Person names, addresses and organisations need a statistical model, not regexes. They
will come as an optional extra (`pip install banglakit[ner]`, or a Hugging Face model
loaded on demand), never in the core wheel. It would add `PiiKind`s such as `person`
and `address`, produce the same `Detection` objects, and run through the same overlap
resolution and `redact`, so one call covers both rule-based and model-based PII.
