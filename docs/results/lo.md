# Lao (`lo`)

`src/lo.rs`, Vientiane. The spelling is phonetic but has no spaces: a run of letters is cut into the fewest words of
`data/lo_words.txt`, and each word is read by a syllable grammar (onset, vowel frame, final, tone).

Notation: Chao letters after the syllable: no mark `˩˧` (high and mid class) or `˧˥` (low class), `່` `˧`, `້` `˥˨` (`˧˩` in the
high class), stopped long `˧˩` / `˥˨`, stopped short `˧˥` / `˧`. ວ is `ʋ` before the vowel, ຍ `ɲ`, ຢ `j`, ຣ `l`.

Text: Lao digits, numbers, units, months and symbols after CLDR, `ໆ`, clock times, `₭`. Latin words go to the English engine.

## Data and licences

`data/lo_words.txt`: 666 KB, 30 440 words, from ICU's `laodict.txt` (Brian Eugene Wilson, Robert Martin Campbell; BSD, in NOTICE).

## Accuracy

WikiPron `lao_laoo_narrow` (`tools/eval_rules.py`, exact word with tones). The gold gives Vientiane and Luang Prabang readings side
by side; the closest one counts. Its readings are made by rule from the spelling, so the score says that the spelling is read
the way Wiktionary reads it, not that a speaker was heard.

@TABLE@

espeak-ng has no Lao voice.

## Known gaps

* Segmentation is not measured: no segmented Lao text with a known licence was at hand.
* Loans keep a stop where speakers may say `s` (`ອີສເຕີ`).
* `ຊມ` is both centimetre and hour in CLDR; it is read as centimetre.
* Ranges (`5-10`) have no word for the hyphen.
