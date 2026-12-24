# Lao (`lo`)

`src/lo.rs`, Vientiane. The spelling is phonetic but has no spaces: a run of letters is cut into the fewest words of
`data/lo_words.txt`, and each word is read by a syllable grammar (onset, vowel frame, final, tone).

`ຉ` (Pali cha) is given the high class of ສ by analogy; no source states its tone class.

Notation: Chao letters after the syllable: no mark `˩˧` (high and mid class) or `˧˥` (low class), `່` `˧`, `້` `˥˨` (`˧˩` in the
high class), stopped long `˧˩` / `˥˨`, stopped short `˧˥` / `˧`. ວ is `ʋ` before the vowel, ຍ `ɲ`, ຢ `j`, ຣ `l`.

Text: Lao digits, numbers, units, months and symbols after CLDR, `ໆ`, clock times, `₭`. Latin words go to the English engine, unit symbols after a number (`5 km`)
are the unit names of CLDR. A thousands sign may be the point (CLDR) or the comma (glibc `lo_LA`): `7.000` and `7,000`; `3,14` is a decimal. The words on both
sides of a hyphen are read.

## Data and licences

`data/lo_words.txt`: 666 KB, 30 440 words, from ICU's `laodict.txt` (Brian Eugene Wilson, Robert Martin Campbell; BSD, in NOTICE).

## Accuracy

WikiPron `lao_laoo_narrow` (`tools/eval_rules.py`, exact word with tones). The gold gives Vientiane and Luang Prabang readings side
by side; the closest one counts. Its readings are made by rule from the spelling, so the score says that the spelling is read
the way Wiktionary reads it, not that a speaker was heard.

| split | words | word acc | PER |
|---|---|---|---|
| dev | 1 858 | 99.1% | 0.2% |
| **test** (one run, 2026-12-22, commit 2b8b006) | 430 | **98.1%** | 0.7% |

`tools/collapse_lo.py` folds only `kʷʰ kʷ ʔʷ` to `kʰw kw ʔw`; without it 98.9% and 97.9%. The code that reads words has not changed
since that commit; numbers, unit names and abbreviations have.

espeak-ng has no Lao voice.

## Known gaps

* Segmentation is not measured: no segmented Lao text with a known licence was at hand.
* `໊` is ˧˥ here, as in the word list (two loans). The Lao Wikipedia (ອັກສອນລາວ, table of tones) gives it the tone of `ຂ້າ` ˧˩ in open and nasal
  syllables and ˧ in stopped ones; the mark is rare (16 words of the word list).
* Loans keep a stop where speakers may say `s` (`ອີສເຕີ`).
* `ຊມ` is both centimetre and hour in CLDR; it is read as centimetre.
* Ranges (`5-10`) have no word for the hyphen.
