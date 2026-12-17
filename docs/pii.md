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
| `bd_landline` | bn-BD | trunk `0` + area code + subscriber, 8–10 digits after the `0`, first digit 2–9; or `+880` / `+88 0` / `00880` + the same | Medium with `+`/`00`, else Low |
| `bd_passport` | bn-BD | `AB1234567` (2 letters + 7 digits) or `A12345678` (1 letter + 8 digits) | Low |
| `in_phone` | bn-IN | `[6-9]` + 9 digits; optional `+91` / `0091` / `91` / trunk `0` | Medium with `+`/`00`, else Low |
| `in_landline` | bn-IN | trunk `0` + STD code + subscriber, 10 digits after the `0`, first digit 1–8 (not 13–19); or `+91` / `0091` + the same | Medium with `+`/`00`, else Low |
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
have at least 2 digits (`9 6 2 2 2 2 2 2 0 2` is not a phone).

Landlines (`bd_landline`, `in_landline`) have no fixed area-code length and no
checksum, so their shape is stricter than a mobile's:

- a trunk `0` or an explicit `+880` / `+91` (or `00…`) is required; a bare
  `29567890` or `880 2 9567890` is not a landline;
- groups are joined by one space or hyphen, or a closing parenthesis
  (`(02) 9567890`); dots are not allowed, so `05.12.2024` is never a landline;
- at most three groups after the country code: the area code (with trunk `0`) and
  one or two subscriber groups of **3 or more** digits each. Dates (`05-12-2024`),
  ranges (`০৫-১০`) and `033-24-123456` fail this;
- if the area code is its own group, its length must fit: BD 1–4 digits after the
  `0` (`02`, `031`, `0721`, `09612`), IN 2–4 digits, and an IN subscriber number
  must start with 2–7;
- a match is cut back to the longest prefix that ends at a digit group and passes,
  so `02-9567890 12` still finds `02-9567890`.

Formats covered: `02-9567890`, `029567890`, `02-55012345`, `02-223381234`
(BTCL 10-digit), `(02) 9567890`, `031-2345678`, `0721-772345`, `09612-345678`
(IP telephony), `+880 2 9567890`, `+88 02-9567890`, `+8802223381234`,
`00880 31 2345678`; `033-24123456`, `033 2412 3456`, `(033) 2412-3456`,
`0361-2345678`, `03192-234567`, `03324123456`, `+91 33 2412 3456`, `0091 361 2345678`.

Mobile vs landline. A BD landline never starts with `01`, so it cannot overlap
`bd_phone`. In India, STD codes starting 6–8 (`080` Bengaluru, `079` Ahmedabad)
give shapes that are also a mobile number with trunk `0` (`080 2345 6789`); both
detectors match and the overlap rule keeps the mobile (`in_phone` ranks above
`in_landline`), unless a landline-only keyword (`fax`, `landline`, `ফ্যাক্স`) is
nearer. `in_landline` rejects national numbers starting `13`–`19`: Indian STD codes
13x–19x (Punjab, Haryana, Himachal, J&K, Uttarakhand, parts of Rajasthan) give
`01[3-9]` + 8 digits, which in Bengali text is almost always a Bangladeshi mobile.
Delhi (`011`) and `012x` are detected. With both locales' kinds on, a number such
as `033-24123456` matches both landline detectors and is reported as `bd_landline`
(fixed priority, not locale-aware).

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
| `bd_landline`, `in_landline` | phone, tel, telephone, landline, fax, pabx, contact, call, ফোন, টেলিফোন, ফ্যাক্স, ল্যান্ডলাইন, যোগাযোগ, দূরালাপনী |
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
   (`email > aadhaar > pan > epic > bd_passport > in_passport > bd_phone > in_phone > bd_landline > in_landline > bd_nid > bd_birth_reg`),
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
- Landlines: closed plan with trunk `0`, country code +880. Area codes start with
  `0` + 2–9: `02` Dhaka, `031` Chattogram, `041` Khulna, `0721` Rajshahi, `0821` Sylhet,
  3- and 4-digit district codes; BTCL's newer numbers are `02` + zone digit
  (`022` Dhaka, `023` Chattogram, `024` Khulna, `025` Rajshahi, `029` Sylhet) + 8 digits,
  10 digits after the `0`; IP telephony (IPTSP) numbers are `096xx` + 6 digits.
  Secondary only: [Wikipedia: Telephone numbers in Bangladesh](https://en.wikipedia.org/wiki/Telephone_numbers_in_Bangladesh),
  which names BTRC's National Numbering Plan 2017 (not found online) as its basis.
  Subscriber lengths (6–8 digits, so 8–10 digits after the `0`) are **weakly sourced**:
  taken from the article's formats and from numbers observed on CC-100 Bengali
  (`০৩১-২৮৫২২০৪`, `০৮২১-৭২৬৫২৭`, `০৪৪১-৬২৮৭৫`, `+৮৮ ০২ ৫৮৯৫৬৩৭৯`, `০৯৬১১২০০০০৬`).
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
- Landlines: SDCA-linked plan, 10-digit national number = STD (SDCA) code of 2/3/4
  digits + subscriber number of 8/7/6 digits, trunk `0`, +91. Fixed-line numbers begin
  with 2, 3, 4, 5, 6 and some sub-levels of 7; STD codes begin with sub-levels of
  1 (Delhi `11`) to 8. TRAI, [Consultation Paper on a unified numbering plan for fixed
  line and mobile services, 20 Sep 2019 (PDF)](https://www.trai.gov.in/sites/default/files/2024-09/CP_20092019.pdf),
  sections 2.12–2.14 and 2.33 (regulator document, read in full); DoT,
  [National Numbering Plan 2003](https://dot.gov.in/national-numbering-plan-list) (not reached).
  Examples (`33` Kolkata, `11` Delhi, `22` Mumbai, `44` Chennai, `3192` Port Blair):
  [Wikipedia: Telephone numbers in India](https://en.wikipedia.org/wiki/Telephone_numbers_in_India).
  TRAI's 2025 recommendation to move fixed lines to a 10-digit LSA-based closed plan
  is not reflected; check before relying on the trunk-`0` rule.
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
- Landlines are found by shape, not by an area-code table: an unassigned code
  with a valid shape still matches. Measured on CC-100 Bengali (`data/bn-100mb.txt`,
  every 5th line, 135k lines / 20.8 MB, 2026-12-17): `bn-BD` found 373 `bd_landline`
  (341 Medium, 32 Low); all were real phone numbers (several are old 7-digit or
  odd-length numbers, still PII), no dates, ranges, amounts or IDs. `bn-IN` on the
  same (Bangladeshi) text found 7 `in_landline`, all Bangladeshi phone numbers
  written in an Indian-compatible shape. Not detected: local numbers without area
  code (`৯১৩২১৫৫`), bare `88-02-…` without `+`/`00`, Indian `+91 (0)33 …`.
- BTRC's 13-digit `01…` numbers (IoT/M2M) are not detected.
- Aadhaar Virtual ID (16 digits), BD TIN, IN GSTIN, bank accounts and cards are not covered.

## Future: `banglakit[ner]`

Person names, addresses and organisations need a statistical model, not regexes. They
will come as an optional extra (`pip install banglakit[ner]`, or a Hugging Face model
loaded on demand), never in the core wheel. It would add `PiiKind`s such as `person`
and `address`, produce the same `Detection` objects, and run through the same overlap
resolution and `redact`, so one call covers both rule-based and model-based PII.
