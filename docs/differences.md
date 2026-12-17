# Differences from csebuetnlp/normalizer

Every case in `tests/parity/cases.tsv` where banglakit `Mt` output differs from csebuetnlp `normalize` (defaults). Generated against the outputs in `bench/results/parity.json`; `tests/parity/test_parity.py` requires each such id to appear here as a `### <id>` heading. Reference = csebuetnlp output; ours = banglakit Mt. Invisible characters are written `\u{...}`.

Categories: intentional-design, their-bug, our-bug, out-of-scope.

## ⚠ Our bugs (to fix)

None found on this snapshot.

## Cases

### clean-001

- input: `আমি বাংলায\u{09BC} কথা বলি।`
- reference: `আমি বাংলায\u{09BC} কথা বলি।`
- ours: `আমি বাংলা\u{09DF} কথা বলি।`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### clean-014

- input: `স্কুলে যাওয\u{09BC}ার পথে বৃষ্টি নামল।`
- reference: `স্কুলে যাওয\u{09BC}ার পথে বৃষ্টি নামল।`
- ours: `স্কুলে যাও\u{09DF}ার পথে বৃষ্টি নামল।`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### clean-015

- input: `অক্টোবর মাসে পূজা হয\u{09BC}।`
- reference: `অক্টোবর মাসে পূজা হয\u{09BC}।`
- ours: `অক্টোবর মাসে পূজা হ\u{09DF}।`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### form-013

- input: `ঋৃ`
- reference: `ঋৃ`
- ours: `ৠ`
- category: intentional-design
- reason: sign_order S1 (rules.md §4, Unicode Table 12-11): ঋ+ৃ is a 'do not use' sequence, mapped to ৠ; csebuetnlp leaves it.

### khanda_ta-001

- input: `উত্\u{200D}সব`
- reference: `উত্\u{200D}সব`
- ours: `উ\u{09CE}সব`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-002

- input: `হঠাত্\u{200D}`
- reference: `হঠাত্\u{200D}`
- ours: `হঠা\u{09CE}`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-003

- input: `ভবিষ্যত্\u{200D} ভাবনা`
- reference: `ভবিষ্যত্\u{200D} ভাবনা`
- ours: `ভবিষ্য\u{09CE} ভাবনা`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-004

- input: `সত্\u{200D} মানুষ`
- reference: `সত্\u{200D} মানুষ`
- ours: `স\u{09CE} মানুষ`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-005

- input: `বিদ্যুত্\u{200D} চলে গেছে।`
- reference: `বিদ্যুত্\u{200D} চলে গেছে।`
- ours: `বিদ্যু\u{09CE} চলে গেছে।`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-010

- input: `উত্\u{200D}\u{200D}সব`
- reference: `উত্\u{200D}\u{200D}সব`
- ours: `উ\u{09CE}সব`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-011

- input: `উত্\u{200B}\u{200D}সব`
- reference: `উত্\u{200D}সব`
- ours: `উ\u{09CE}সব`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-012

- input: `মহত্\u{200D} ব্যক্তি`
- reference: `মহত্\u{200D} ব্যক্তি`
- ours: `মহ\u{09CE} ব্যক্তি`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### khanda_ta-014

- input: `জগত্\u{200D}বাসী`
- reference: `জগত্\u{200D}বাসী`
- ours: `জগ\u{09CE}বাসী`
- category: their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted.

### zero_width-009

- input: `ক্\u{200C}\u{200C}ষ`
- reference: `ক্\u{200C}\u{200C}ষ`
- ours: `ক্\u{200C}ষ`
- category: intentional-design
- reason: zero_width (rules.md §3): doubled joiner collapses to one; csebuetnlp keeps both.

### zero_width-010

- input: `র\u{200D}\u{200D}্যাব`
- reference: `র\u{200D}\u{200D}্যাব`
- ours: `র\u{200D}্যাব`
- category: intentional-design
- reason: zero_width (rules.md §3): doubled joiner collapses to one; csebuetnlp keeps both.

### zero_width-011

- input: ` \u{200D}ক`
- reference: ` \u{200D}ক`
- ours: `ক`
- category: intentional-design
- reason: zero_width (rules.md §3): ZWJ not attached to Bengali text is stray and removed; csebuetnlp keeps it.

### zero_width-012

- input: `কথা\u{200D} `
- reference: `কথা\u{200D} `
- ours: `কথা`
- category: intentional-design
- reason: zero_width (rules.md §3): ZWJ not attached to Bengali text is stray and removed; csebuetnlp keeps it.

### sign_order-001

- input: `কঁা`
- reference: `কঁা`
- ours: `কাঁ`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### sign_order-002

- input: `চঁাদ`
- reference: `চঁাদ`
- ours: `চাঁদ`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### sign_order-003

- input: `গঁায\u{09BC}ে`
- reference: `গঁায\u{09BC}ে`
- ours: `গাঁ\u{09DF}ে`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### sign_order-004

- input: `বঁাশি`
- reference: `বঁাশি`
- ours: `বাঁশি`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### sign_order-005

- input: `কঁো`
- reference: `কঁো`
- ours: `কোঁ`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### sign_order-007

- input: `যা\u{09BC}`
- reference: `যা\u{09BC}`
- ours: `\u{09DF}া`
- category: intentional-design
- reason: sign_order (rules.md §4): nukta moved directly after its base (then composed per §5); csebuetnlp leaves the order.

### sign_order-008

- input: `ডি\u{09BC}`
- reference: `ডি\u{09BC}`
- ours: `\u{09DC}ি`
- category: intentional-design
- reason: sign_order (rules.md §4): nukta moved directly after its base (then composed per §5); csebuetnlp leaves the order.

### sign_order-009

- input: `কাা`
- reference: `কাা`
- ours: `কা`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-010

- input: `দেে`
- reference: `দেে`
- ours: `দে`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-011

- input: `ক্্`
- reference: `ক্্`
- ours: `ক্`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-012

- input: `কঁঁ`
- reference: `কঁঁ`
- ours: `কঁ`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-013

- input: `রংং`
- reference: `রংং`
- ours: `রং`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-014

- input: `দুঃঃখ`
- reference: `দুঃঃখ`
- ours: `দুঃখ`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-015

- input: `য\u{09BC}\u{09BC}`
- reference: `য\u{09BC}\u{09BC}`
- ours: `\u{09DF}`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-022

- input: `আমাার বাাড\u{09BC}ি`
- reference: `আমাার বাাড\u{09BC}ি`
- ours: `আমার বা\u{09DC}ি`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate.

### sign_order-023

- input: `হঁাস`
- reference: `হঁাস`
- ours: `হাঁস`
- category: their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it.

### nukta-001

- input: `য\u{09BC}`
- reference: `য\u{09BC}`
- ours: `\u{09DF}`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-002

- input: `ড\u{09BC}`
- reference: `ড\u{09BC}`
- ours: `\u{09DC}`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-003

- input: `ঢ\u{09BC}`
- reference: `ঢ\u{09BC}`
- ours: `\u{09DD}`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-004

- input: `পায\u{09BC}ে`
- reference: `পায\u{09BC}ে`
- ours: `পা\u{09DF}ে`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-005

- input: `বাড\u{09BC}িতে`
- reference: `বাড\u{09BC}িতে`
- ours: `বা\u{09DC}িতে`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-006

- input: `আষাঢ\u{09BC} মাস`
- reference: `আষাঢ\u{09BC} মাস`
- ours: `আষা\u{09DD} মাস`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-007

- input: `\u{09DF}া\u{09DC}`
- reference: `য\u{09BC}াড\u{09BC}`
- ours: `\u{09DF}া\u{09DC}`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### nukta-010

- input: `হয\u{09BC}নি`
- reference: `হয\u{09BC}নি`
- ours: `হ\u{09DF}নি`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### emoji-004

- input: `🇮🇳 জয\u{09BC} হিন্দ`
- reference: `🇮🇳 জয\u{09BC} হিন্দ`
- ours: `🇮🇳 জ\u{09DF} হিন্দ`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### punctuation-001

- input: `কথা ।`
- reference: `কথা ।`
- ours: `কথা।`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-002

- input: `কথা।এরপর`
- reference: `কথা।এরপর`
- ours: `কথা। এরপর`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-003

- input: `কথা|`
- reference: `কথা|`
- ours: `কথা।`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-004

- input: `আমি যাব| তুমি থাকো।`
- reference: `আমি যাব| তুমি থাকো।`
- ours: `আমি যাব। তুমি থাকো।`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-005

- input: `।।`
- reference: `।।`
- ours: `॥`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-010

- input: `ঢাকা—কলকাতা`
- reference: `ঢাকা - কলকাতা`
- ours: `ঢাকা-কলকাতা`
- category: intentional-design
- reason: punctuation Ascii style (rules.md §10, Mt): em dash maps to '-' with no added spaces; csebuetnlp pads it as ' - '.

### punctuation-013

- input: `আমি যাব । তুমি যাবে ।`
- reference: `আমি যাব । তুমি যাবে ।`
- ours: `আমি যাব। তুমি যাবে।`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### punctuation-014

- input: `ছড\u{09BC}া শেষ ॥`
- reference: `ছড\u{09BC}া শেষ ॥`
- ours: `ছ\u{09DC}া শেষ॥`
- category: intentional-design
- reason: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### whitespace-006

- input: `a\r\nb`
- reference: `a b`
- ours: `a\nb`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-007

- input: `a\rb`
- reference: `a b`
- ours: `a\nb`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-008

- input: `প্রথম\n\n\n\nদ্বিতীয\u{09BC}`
- reference: `প্রথম দ্বিতীয\u{09BC}`
- ours: `প্রথম\n\nদ্বিতী\u{09DF}`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-009

- input: `   `
- reference: ` `
- ours: ``
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-010

- input: `  শুরু ও শেষে ফাঁকা  `
- reference: ` শুরু ও শেষে ফাঁকা `
- ours: `শুরু ও শেষে ফাঁকা`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-011

- input: `লাইন এক   \n   লাইন দুই`
- reference: `লাইন এক লাইন দুই`
- ours: `লাইন এক\nলাইন দুই`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-012

- input: `অনুচ্ছেদ এক\r\n\r\nঅনুচ্ছেদ দুই`
- reference: `অনুচ্ছেদ এক অনুচ্ছেদ দুই`
- ours: `অনুচ্ছেদ এক\n\nঅনুচ্ছেদ দুই`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-013

- input: `এক\u{2028}দুই`
- reference: `এক দুই`
- ours: `এক\nদুই`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### whitespace-014

- input: `\t\tকবিতার লাইন`
- reference: ` কবিতার লাইন`
- ours: `কবিতার লাইন`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### mixed-001

- input: `\u{FEFF}আমি কঁাদি ।এখন https://example.com দেখো 😢`
- reference: `আমি কঁাদি ।এখন https://example.com দেখো 😢`
- ours: `আমি কাঁদি। এখন https://example.com দেখো 😢`
- category: intentional-design, their-bug
- reason: sign_order (rules.md §4): candrabindu typed before a vowel sign is mis-ordered (ঁ must follow the sign); csebuetnlp leaves it. Also: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### mixed-002

- input: `উত্\u{200D}সবে আমরা বাড\u{09BC}ি যাব|`
- reference: `উত্\u{200D}সবে আমরা বাড\u{09BC}ি যাব|`
- ours: `উ\u{09CE}সবে আমরা বা\u{09DC}ি যাব।`
- category: intentional-design, their-bug
- reason: khanda_ta (rules.md §2): ত+্+ZWJ is the legacy encoding of ৎ (Unicode ch.12); csebuetnlp leaves it unconverted. Also: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed. Also: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### mixed-005

- input: `আমি\u{00A0}ভালো\u{200B}আছি  😊\r\n`
- reference: `আমি ভালোআছি 😊 `
- ours: `আমি ভালোআছি 😊`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### mixed-006

- input: `দাাম  বেোশি ।`
- reference: `দাাম বেোশি ।`
- ours: `দাম বেোশি।`
- category: intentional-design
- reason: sign_order (rules.md §4): duplicated sign collapsed to one; csebuetnlp keeps the duplicate. Also: punctuation (rules.md §10): dari spacing/pipe/double-dari normalized; csebuetnlp leaves as typed.

### mixed-007

- input: `র\u{200D}্যাবের অভিযান—২০২৬ সালে…`
- reference: `র\u{200D}্যাবের অভিযান - ২০২৬ সালে...`
- ours: `র\u{200D}্যাবের অভিযান-২০২৬ সালে...`
- category: intentional-design
- reason: punctuation Ascii style (rules.md §10, Mt): em dash maps to '-' with no added spaces; csebuetnlp pads it as ' - '. Also: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).

### mixed-010

- input: `নতুন\tলাইন\nআর\tট্যাব`
- reference: `নতুন লাইন আর ট্যাব`
- ours: `নতুন লাইন\nআর ট্যাব`
- category: intentional-design
- reason: whitespace (rules.md §11): line breaks kept (CRLF/CR/LS to LF, 3+ newlines to 2), lines trimmed; csebuetnlp flattens everything to single spaces and may keep an edge space.

### mixed-014

- input: `প্রধানমন্ত্রী বলেন, "উন্নয\u{09BC}ন চলবে" | সূত্র: https://news.example.com.bd`
- reference: `প্রধানমন্ত্রী বলেন, "উন্নয\u{09BC}ন চলবে" | সূত্র: https://news.example.com.bd`
- ours: `প্রধানমন্ত্রী বলেন, "উন্ন\u{09DF}ন চলবে" | সূত্র: https://news.example.com.bd`
- category: intentional-design
- reason: nukta (rules.md §5, D1): we emit precomposed U+09DC/09DD/09DF as keyboards type them; csebuetnlp returns NFKC output (decomposed nukta).
