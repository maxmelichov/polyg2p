# Min Nan (`nan`)

Rule file `data/rules/nan.rules`: Taiwanese Hokkien in Pe̍h-ōe-jī (letters of Tâi-lô are accepted). Tones with the Taipei values; inside a hyphenated word every
syllable but the last takes its sandhi tone, with the special rules before `-á` and the neutral tone after `--`. Nasal vowels, unreleased finals, ʔ, syllabic m and ŋ.
Numbers to 100 million in the colloquial series.

Sources: Wikipedia "Pe̍h-ōe-jī", "Taiwanese Hokkien", "Hokkien numerals"; Wiktionary for number words and for the vowel of ian and iat.

**Score.** Not measured: the only word list is written in Chinese characters, which this file does not read. Checked by eye on running text.

## Known gaps

* Chinese characters are not read. Sandhi between words written apart is not modelled; every separate word has its citation tone.
* Letters of foreign names outside the orthography (d f r v w y z) are dropped.
* One accent only: northern Taiwan ([o], tone 5 to a low tone in sandhi).
