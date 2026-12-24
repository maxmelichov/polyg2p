# Northern Tiwa, Taos (`twf`)

Rules in `data/rules/twf.rules`, Trager's spelling of 1948 as on Wikipedia. The marks give stress and tone together (á ˈ mid, a̋ ˈ high, â ˈ low, à ǎ ȁ with ˌ). Ejectives, aspirated
stops, ogonek vowels nasal; a ʔ is added before a vowel at the start of a word.

**Score.** Reference: WikiPron `twf_latn_broad` (evaluation only). Development part: **90.9%** of 110 words, 1.2% phone errors; without the folds of `tools/collapse_twf.py`
(ʼ/ʔ, ʰ/h, ʷ/w, one or two tone marks on a vowel group) 47.3%. Most of the ten errors look like slips of the list (kʔ written k, a missing nasal).

Sources: Wikipedia "Taos language", "Taos phonology".

## Known gaps

* Numbers: J. Borchard's Taos list in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), in its own sounds with stress but no tones, to 299, 1000 and 2000; above digit by digit, 0 with the
  English word. Picuris is not covered.
* The list does not mark stress, so ˈ and ˌ are not measured.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **84.0%** of 25 words, 2.0% phone errors (without the folds of `tools/collapse_twf.py`: 56.0%).
